//! A single export: project subset → verified MP4.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::{AssetResolver, Canvas, Project, Scene, Timeline};
use wordpop_graphics::{RenderOptions, Renderer};
use wordpop_media::{EncodeSettings, FfmpegTools, FrameSink, VerifyReport, render_mix, verify_output};

use crate::audio_plan::{ProbeCache, plan_audio};
use crate::preflight::preflight;
use crate::{RenderError, Result};

/// Creates a fully configured renderer (fonts loaded). Called once per worker.
pub type RendererFactory = Arc<dyn Fn() -> Renderer + Send + Sync>;

/// Environment an export runs in.
#[derive(Clone)]
pub struct ExportContext {
    pub tools: FfmpegTools,
    pub resolver: Arc<dyn AssetResolver>,
    pub renderer_factory: RendererFactory,
    /// Scratch directory for intermediate files (deleted afterwards).
    pub work_dir: PathBuf,
    /// Number of frame-rendering threads.
    pub threads: usize,
    pub verify: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ExportStage {
    Preflight,
    Audio,
    Rendering,
    Finalizing,
    Verifying,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportProgress {
    pub stage: ExportStage,
    pub frames_done: u32,
    pub frames_total: u32,
    /// Frames rendered + encoded per second.
    pub render_fps: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub eta_seconds: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportOutcome {
    pub output_path: String,
    pub frames: u32,
    pub duration_ms: f64,
    pub elapsed_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verification: Option<VerifyReport>,
    pub warnings: Vec<String>,
}

/// Default worker count: about a third of the cores, so exporting never
/// saturates the machine (the encoder and the UI need headroom too).
#[must_use]
pub fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get() / 3).clamp(1, 4)
}

type FrameResult = std::result::Result<(Vec<u8>, BTreeSet<String>), String>;

fn render_one(r: &mut Renderer, canvas: &Canvas, scenes: &[Scene], timeline: &Timeline, frame: u32) -> FrameResult {
    let span = timeline.locate(frame).ok_or_else(|| format!("frame {frame} is outside the timeline"))?;
    let idx = span.scene_index as usize;
    let ms = timeline.fps.frame_to_ms(frame - span.start_frame);
    let prev = idx.checked_sub(1).map(|i| &scenes[i]);
    let out = r.render_frame(canvas, prev, &scenes[idx], ms, RenderOptions::export()).map_err(|e| e.to_string())?;
    let warnings = out.diagnostics.missing_fonts.iter().map(|f| format!("Font “{f}” not found; a fallback was used")).collect();
    Ok((out.pixmap.take(), warnings))
}

/// Renders `scene_indices` of `project` to `output`.
pub fn run_export(
    ctx: &ExportContext,
    project: &Project,
    scene_indices: &[usize],
    output: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(ExportProgress),
) -> Result<ExportOutcome> {
    let started = Instant::now();
    let check_cancel = || if cancel.load(Ordering::Relaxed) { Err(RenderError::Cancelled) } else { Ok(()) };
    let progress = |stage, done, total| ExportProgress { stage, frames_done: done, frames_total: total, render_fps: 0.0, eta_seconds: None };

    // 1. Preflight.
    on_progress(progress(ExportStage::Preflight, 0, 0));
    let report = preflight(project, scene_indices, ctx.resolver.as_ref());
    if !report.ok() {
        return Err(RenderError::Preflight(report.errors.join("\n")));
    }
    let scenes: Vec<Scene> = scene_indices.iter().map(|&i| project.scenes[i].clone()).collect();
    let canvas = project.canvas;
    let timeline = Timeline::build(&scenes, canvas.fps);
    let total = timeline.total_frames;
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::create_dir_all(&ctx.work_dir)?;

    // 2. Audio.
    check_cancel()?;
    on_progress(progress(ExportStage::Audio, 0, total));
    let mut durations = ProbeCache::new(ctx.tools.ffprobe.clone());
    let scene_refs: Vec<&Scene> = scenes.iter().collect();
    let clips = plan_audio(&scene_refs, &timeline, &project.music, ctx.resolver.as_ref(), &mut durations);
    let mix_path = ctx.work_dir.join("mix.wav");
    render_mix(&ctx.tools.ffmpeg, &clips, timeline.duration_ms(), &mix_path)?;

    // 3. Frames → encoder.
    check_cancel()?;
    let settings = EncodeSettings {
        width: canvas.width,
        height: canvas.height,
        fps: canvas.fps,
        frame_count: total,
        encoder: project.export.encoder,
        video_bitrate_kbps: project.export.video_bitrate_kbps,
        audio_bitrate_kbps: project.export.audio_bitrate_kbps,
        audio: Some(mix_path),
    };
    let mut sink = FrameSink::start(&ctx.tools.ffmpeg, &settings, output)?;
    let mut warnings: BTreeSet<String> = report.warnings.into_iter().collect();
    let encode_started = Instant::now();
    let threads = ctx.threads.max(1);
    let in_flight_limit = (threads * 2) as u32;

    let pipeline: Result<()> = std::thread::scope(|scope| {
        let (job_tx, job_rx) = mpsc::channel::<u32>();
        let job_rx = Arc::new(Mutex::new(job_rx));
        let (res_tx, res_rx) = mpsc::channel::<(u32, FrameResult)>();
        for _ in 0..threads {
            let (job_rx, res_tx) = (Arc::clone(&job_rx), res_tx.clone());
            let (scenes, timeline, factory) = (&scenes, &timeline, &ctx.renderer_factory);
            scope.spawn(move || {
                let mut renderer = factory();
                loop {
                    let next = job_rx.lock().map_err(|_| ()).and_then(|rx| rx.recv().map_err(|_| ()));
                    let Ok(frame) = next else { break };
                    if res_tx.send((frame, render_one(&mut renderer, &canvas, scenes, timeline, frame))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(res_tx);

        let mut dispatched = 0u32;
        while dispatched < total.min(in_flight_limit) {
            let _ = job_tx.send(dispatched);
            dispatched += 1;
        }
        let mut pending: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
        let mut written = 0u32;
        let mut last_report = Instant::now();
        while written < total {
            if cancel.load(Ordering::Relaxed) {
                return Err(RenderError::Cancelled);
            }
            let (frame, result) = res_rx.recv().map_err(|_| RenderError::Worker("render workers stopped".into()))?;
            let (rgba, frame_warnings) = result.map_err(RenderError::Worker)?;
            warnings.extend(frame_warnings);
            pending.insert(frame, rgba);
            while let Some(rgba) = pending.remove(&written) {
                sink.write_frame(&rgba)?;
                written += 1;
                if dispatched < total {
                    let _ = job_tx.send(dispatched);
                    dispatched += 1;
                }
            }
            if last_report.elapsed().as_millis() >= 150 || written == total {
                last_report = Instant::now();
                let secs = encode_started.elapsed().as_secs_f32().max(1e-3);
                let fps = written as f32 / secs;
                on_progress(ExportProgress {
                    stage: ExportStage::Rendering,
                    frames_done: written,
                    frames_total: total,
                    render_fps: fps,
                    eta_seconds: (fps > 0.0).then(|| (total - written) as f32 / fps),
                });
            }
        }
        drop(job_tx);
        Ok(())
    });
    if let Err(err) = pipeline {
        sink.abort();
        let _ = std::fs::remove_dir_all(&ctx.work_dir);
        return Err(err);
    }

    // 4. Finalize + verify.
    on_progress(progress(ExportStage::Finalizing, total, total));
    let path = sink.finish()?;
    let _ = std::fs::remove_dir_all(&ctx.work_dir);
    let verification = if ctx.verify {
        on_progress(progress(ExportStage::Verifying, total, total));
        let report = verify_output(&ctx.tools.ffprobe, &path, canvas.width, canvas.height, canvas.fps, total)?;
        if !report.passed {
            let failed: Vec<String> = report.checks.iter().filter(|c| !c.passed).map(|c| format!("{}: expected {}, got {}", c.name, c.expected, c.actual)).collect();
            let _ = std::fs::remove_file(&path);
            return Err(RenderError::Verification(failed.join("; ")));
        }
        Some(report)
    } else {
        None
    };
    Ok(ExportOutcome {
        output_path: path.to_string_lossy().into_owned(),
        frames: total,
        duration_ms: timeline.duration_ms(),
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
        verification,
        warnings: warnings.into_iter().collect(),
    })
}
