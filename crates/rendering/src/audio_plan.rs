//! Resolution of every sound in a video to absolute, concrete placements.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use wordpop_core::{AssetResolver, AudioClip, ElementKind, FrameRate, Scene, Timeline};
use wordpop_media::MixClip;

/// Supplies source durations (FFprobe in production, fixed values in tests).
pub trait DurationSource {
    fn duration_ms(&mut self, path: &Path) -> Option<f64>;
}

/// Caches FFprobe results per file.
pub struct ProbeCache {
    ffprobe: PathBuf,
    cache: HashMap<PathBuf, Option<f64>>,
}

impl ProbeCache {
    #[must_use]
    pub fn new(ffprobe: PathBuf) -> Self {
        Self { ffprobe, cache: HashMap::new() }
    }
}

impl DurationSource for ProbeCache {
    fn duration_ms(&mut self, path: &Path) -> Option<f64> {
        *self.cache.entry(path.to_path_buf()).or_insert_with(|| {
            wordpop_media::probe(&self.ffprobe, path).ok().and_then(|i| i.audio_duration_ms.or(i.duration_ms)).map(f64::from)
        })
    }
}

struct Ctx<'a> {
    resolver: &'a dyn AssetResolver,
    durations: &'a mut dyn DurationSource,
    total_ms: f64,
    out: Vec<MixClip>,
}

impl Ctx<'_> {
    /// Places `clip` at `abs_start`; `container_end` bounds looped clips
    /// without an explicit duration.
    fn place(&mut self, clip: &AudioClip, abs_start: f64, container_end: f64) {
        if clip.muted || clip.volume <= 0.0 || abs_start >= self.total_ms {
            return;
        }
        let Some(path) = self.resolver.resolve(&clip.source).filter(|p| p.is_file()) else { return };
        let available = self.durations.duration_ms(&path).map(|d| (d - f64::from(clip.trim_start_ms)).max(0.0));
        let duration = match (clip.duration_ms, clip.looped) {
            (Some(d), _) => f64::from(d),
            (None, true) => container_end - abs_start,
            (None, false) => available.unwrap_or(container_end - abs_start),
        };
        let duration = if clip.looped { duration } else { available.map_or(duration, |a| duration.min(a)) };
        let duration = duration.min(self.total_ms - abs_start);
        if duration <= 0.5 {
            return;
        }
        self.out.push(MixClip {
            path,
            start_ms: abs_start,
            duration_ms: duration,
            trim_start_ms: f64::from(clip.trim_start_ms),
            volume: clip.volume,
            fade_in_ms: f64::from(clip.fade_in_ms),
            fade_out_ms: f64::from(clip.fade_out_ms),
            looped: clip.looped,
        });
    }

    fn timer_sounds(&mut self, scene: &Scene, scene_start: f64) {
        for el in scene.elements.iter().filter(|e| e.visible) {
            let ElementKind::Timer(timer) = &el.content else { continue };
            let (start, end) = el.timing.window(scene.duration_ms);
            let (start, end) = (f64::from(start), f64::from(end));
            let countdown = f64::from(timer.countdown_ms);
            let clip = |asset: &wordpop_core::AssetRef, name: &str| {
                let mut c = AudioClip::new(name, asset.clone(), 0);
                c.volume = timer.sounds.volume;
                c
            };
            if let Some(tick) = &timer.sounds.tick {
                let c = clip(tick, "tick");
                let mut t = start;
                while t < (start + countdown).min(end) - 0.5 {
                    self.place(&c, scene_start + t, f64::INFINITY);
                    t += 1000.0;
                }
            }
            if let Some(finish) = &timer.sounds.finish
                && start + countdown <= end
            {
                self.place(&clip(finish, "finish"), scene_start + start + countdown, f64::INFINITY);
            }
        }
    }
}

/// Resolves the audio of a video made of `scenes` laid out by `timeline`.
pub fn plan_audio(
    scenes: &[&Scene],
    timeline: &Timeline,
    music: &[AudioClip],
    resolver: &dyn AssetResolver,
    durations: &mut dyn DurationSource,
) -> Vec<MixClip> {
    let fps: FrameRate = timeline.fps;
    let total_ms = timeline.duration_ms();
    let mut ctx = Ctx { resolver, durations, total_ms, out: Vec::new() };
    for (scene, span) in scenes.iter().zip(&timeline.spans) {
        let scene_start = fps.frame_to_ms(span.start_frame);
        let scene_end = fps.frame_to_ms(span.end_frame());
        for clip in &scene.audio {
            ctx.place(clip, scene_start + f64::from(clip.start_ms), scene_end);
        }
        ctx.timer_sounds(scene, scene_start);
    }
    for clip in music {
        ctx.place(clip, f64::from(clip.start_ms), total_ms);
    }
    ctx.out
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordpop_core::{AssetRef, AssetRoots, Background, Color};

    struct Fixed(f64);
    impl DurationSource for Fixed {
        fn duration_ms(&mut self, _: &Path) -> Option<f64> {
            Some(self.0)
        }
    }

    #[test]
    fn places_scene_clips_timer_ticks_and_music() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("s.wav"), b"x").unwrap();
        let roots = AssetRoots { project: Some(dir.path().into()), ..AssetRoots::default() };
        let mut a = Scene::new("a", 4000, Background::solid(Color::WHITE));
        let mut timer = wordpop_project::builtin::components::all().into_iter().find(|c| c.id == "builtin.timer.progress-ring").unwrap().elements.remove(0);
        if let ElementKind::Timer(t) = &mut timer.content {
            t.sounds.tick = Some(AssetRef::project("s.wav"));
            t.sounds.finish = Some(AssetRef::project("s.wav"));
        }
        a.elements.push(timer.with_timing(500, None));
        let mut b = Scene::new("b", 2000, Background::solid(Color::WHITE));
        b.audio.push(AudioClip::new("reveal", AssetRef::project("s.wav"), 100));
        let mut music = AudioClip::new("bgm", AssetRef::project("s.wav"), 0);
        music.looped = true;

        let scenes = [&a, &b];
        let tl = Timeline::build(scenes.iter().copied(), FrameRate::FPS_30);
        let clips = plan_audio(&scenes, &tl, &[music], &roots, &mut Fixed(300.0));
        let starts: Vec<f64> = clips.iter().map(|c| c.start_ms.round()).collect();
        // 3 ticks (500, 1500, 2500), finish at 3500, reveal at 4100, music at 0.
        assert_eq!(starts, vec![500.0, 1500.0, 2500.0, 3500.0, 4100.0, 0.0]);
        assert!((clips[4].duration_ms - 300.0).abs() < 1e-6, "clamped to source length");
        assert!((clips[5].duration_ms - 6000.0).abs() < 1.0, "looped music fills the video");
    }
}
