//! Frame-accurate layout of scenes on the video timeline.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::scene::Scene;
use crate::time::FrameRate;

/// Where one scene sits on the video timeline, in frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SceneSpan {
    pub scene_index: u32,
    pub start_frame: u32,
    pub frame_count: u32,
}

impl SceneSpan {
    #[must_use]
    pub const fn end_frame(&self) -> u32 {
        self.start_frame + self.frame_count
    }
}

/// Sequential, gap-free arrangement of scenes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Timeline {
    pub fps: FrameRate,
    pub spans: Vec<SceneSpan>,
    pub total_frames: u32,
}

impl Timeline {
    /// Lays out `scenes` back to back. Every scene occupies at least one frame.
    #[must_use]
    pub fn build<'a>(scenes: impl IntoIterator<Item = &'a Scene>, fps: FrameRate) -> Self {
        let mut spans = Vec::new();
        let mut cursor = 0u32;
        for (index, scene) in scenes.into_iter().enumerate() {
            let frame_count = fps.frames_for(scene.duration_ms).max(1);
            spans.push(SceneSpan {
                scene_index: u32::try_from(index).unwrap_or(u32::MAX),
                start_frame: cursor,
                frame_count,
            });
            cursor = cursor.saturating_add(frame_count);
        }
        Self { fps, spans, total_frames: cursor }
    }

    /// Finds the span containing `frame`.
    #[must_use]
    pub fn locate(&self, frame: u32) -> Option<&SceneSpan> {
        let idx = self.spans.partition_point(|s| s.end_frame() <= frame);
        self.spans.get(idx).filter(|s| frame >= s.start_frame)
    }

    /// Video duration in milliseconds (exact, derived from the frame count).
    #[must_use]
    pub fn duration_ms(&self) -> f64 {
        self.fps.frame_to_ms(self.total_frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::scene::Background;

    fn scene(ms: u32) -> Scene {
        Scene::new("s", ms, Background::solid(Color::WHITE))
    }

    #[test]
    fn lays_out_scenes_back_to_back() {
        let scenes = [scene(3000), scene(2500), scene(1)];
        let tl = Timeline::build(&scenes, FrameRate::FPS_30);
        let starts: Vec<_> = tl.spans.iter().map(|s| (s.start_frame, s.frame_count)).collect();
        assert_eq!(starts, vec![(0, 90), (90, 75), (165, 1)]);
        assert_eq!(tl.total_frames, 166);
    }

    #[test]
    fn locates_frames() {
        let scenes = [scene(1000), scene(1000)];
        let tl = Timeline::build(&scenes, FrameRate::FPS_30);
        assert_eq!(tl.locate(0).unwrap().scene_index, 0);
        assert_eq!(tl.locate(29).unwrap().scene_index, 0);
        assert_eq!(tl.locate(30).unwrap().scene_index, 1);
        assert!(tl.locate(60).is_none());
    }
}
