//! Splitting one project into several output videos.

use wordpop_core::{Scene, SplitRule};

/// Indices of the scenes that make up each output video.
///
/// Leading and trailing scenes without an item key (intro / outro) are
/// repeated in every part; items are never split across parts.
#[must_use]
pub fn plan_parts(scenes: &[Scene], rule: SplitRule) -> Vec<Vec<usize>> {
    let all: Vec<usize> = (0..scenes.len()).collect();
    let SplitRule::ItemsPerVideo { count } = rule else { return vec![all] };
    let count = count.max(1) as usize;

    let intro_end = scenes.iter().position(|s| s.item_key.is_some()).unwrap_or(scenes.len());
    let outro_start = scenes.iter().rposition(|s| s.item_key.is_some()).map_or(scenes.len(), |i| i + 1).max(intro_end);

    // Group consecutive scenes by item key; keyless scenes in the middle
    // stay with the preceding item.
    let mut items: Vec<Vec<usize>> = Vec::new();
    let mut current_key: Option<&str> = None;
    for (i, scene) in scenes.iter().enumerate().take(outro_start).skip(intro_end) {
        let key = scene.item_key.as_deref();
        match (key, items.last_mut()) {
            (Some(k), Some(group)) if current_key == Some(k) => group.push(i),
            (None, Some(group)) => group.push(i),
            _ => {
                items.push(vec![i]);
                current_key = key;
            }
        }
    }
    if items.is_empty() {
        return vec![all];
    }
    items
        .chunks(count)
        .map(|chunk| {
            let mut part: Vec<usize> = (0..intro_end).collect();
            part.extend(chunk.iter().flatten());
            part.extend(outro_start..scenes.len());
            part
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordpop_core::{Background, Color};

    fn scene(key: Option<&str>) -> Scene {
        let mut s = Scene::new("s", 1000, Background::solid(Color::WHITE));
        s.item_key = key.map(str::to_owned);
        s
    }

    #[test]
    fn splits_by_item_and_repeats_intro_outro() {
        let scenes = vec![
            scene(None),
            scene(Some("a")),
            scene(Some("a")),
            scene(Some("b")),
            scene(Some("b")),
            scene(Some("c")),
            scene(Some("c")),
            scene(None),
        ];
        let parts = plan_parts(&scenes, SplitRule::ItemsPerVideo { count: 2 });
        assert_eq!(parts, vec![vec![0, 1, 2, 3, 4, 7], vec![0, 5, 6, 7]]);
        assert_eq!(plan_parts(&scenes, SplitRule::Single), vec![(0..8).collect::<Vec<_>>()]);
    }

    #[test]
    fn keyless_projects_are_not_split() {
        let scenes = vec![scene(None), scene(None)];
        assert_eq!(plan_parts(&scenes, SplitRule::ItemsPerVideo { count: 1 }), vec![vec![0, 1]]);
    }
}
