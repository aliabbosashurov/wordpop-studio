//! Tests that exercise the real FFmpeg installation (skipped when absent).

use wordpop_core::{FrameRate, VideoEncoder};
use wordpop_media::{EncodeSettings, FrameSink, MixClip, locate_tools, probe, render_mix, verify_output};

#[test]
fn encodes_frames_with_mixed_audio_and_verifies() {
    let Ok(tools) = locate_tools(None) else {
        eprintln!("ffmpeg not installed; skipping");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let tone = dir.path().join("tone.wav");
    let ok = std::process::Command::new(&tools.ffmpeg)
        .args(["-v", "error", "-f", "lavfi", "-i", "sine=f=440:d=0.4"])
        .arg(&tone)
        .status()
        .unwrap();
    assert!(ok.success());

    let fps = FrameRate::FPS_30;
    let frames = 45; // 1.5 s
    let total = fps.frame_to_ms(frames);
    let mix = dir.path().join("mix.wav");
    let clip = |start| MixClip { path: tone.clone(), start_ms: start, duration_ms: 400.0, trim_start_ms: 0.0, volume: 0.5, fade_in_ms: 10.0, fade_out_ms: 50.0, looped: false };
    render_mix(&tools.ffmpeg, &[clip(0.0), clip(1000.0)], total, &mix).unwrap();
    let mixed = probe(&tools.ffprobe, &mix).unwrap();
    assert!((f64::from(mixed.duration_ms.unwrap()) - total).abs() < 5.0, "mix length {mixed:?}");

    let (w, h) = (320, 568);
    let settings = EncodeSettings {
        width: w,
        height: h,
        fps,
        frame_count: frames,
        encoder: if tools.has_libx264 { VideoEncoder::Libx264 } else { VideoEncoder::VideoToolbox },
        video_bitrate_kbps: 1500,
        audio_bitrate_kbps: 128,
        audio: Some(mix),
    };
    let out = dir.path().join("out.mp4");
    let mut sink = FrameSink::start(&tools.ffmpeg, &settings, &out).unwrap();
    for i in 0..frames {
        let v = (i * 5) as u8;
        let frame: Vec<u8> = (0..w * h).flat_map(|_| [v, 128, 255 - v, 255]).collect();
        sink.write_frame(&frame).unwrap();
    }
    let path = sink.finish().unwrap();
    assert!(!dir.path().join(".out.partial.mp4").exists());
    let report = verify_output(&tools.ffprobe, &path, w, h, fps, frames).unwrap();
    assert!(report.passed, "{report:#?}");
}

#[test]
fn aborted_encodes_leave_no_files() {
    let Ok(tools) = locate_tools(None) else { return };
    let dir = tempfile::tempdir().unwrap();
    let settings = EncodeSettings {
        width: 64, height: 64, fps: FrameRate::FPS_30, frame_count: 30,
        encoder: VideoEncoder::Libx264, video_bitrate_kbps: 500, audio_bitrate_kbps: 128, audio: None,
    };
    let out = dir.path().join("x.mp4");
    let mut sink = FrameSink::start(&tools.ffmpeg, &settings, &out).unwrap();
    sink.write_frame(&vec![0u8; 64 * 64 * 4]).unwrap();
    sink.abort();
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}
