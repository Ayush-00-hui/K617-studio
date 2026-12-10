//! The live scene outlives Prizma and the USB cable: what the user left running is kept in
//! `live.json` (app config folder) and started again when Prizma starts (for example at sign-in)
//! and when the keyboard is plugged back in. The keyboard itself forgets host mode when it loses
//! power and falls back to its own stored effect.

use crate::engine::layers::Scene;
use crate::k617::effects::HwEffect;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
pub struct LiveState {
    /// the user left a live scene running; only Stop or applying a keyboard effect clears it
    pub on: bool,
    pub scene: Option<Scene>,
    /// firmware effect to give the keyboard back when the scene stops
    pub restore: Option<HwEffect>,
}

impl LiveState {
    /// Something to resume: switched on and a scene with at least one layer.
    pub fn resumable(&self) -> bool {
        self.on && self.scene.as_ref().is_some_and(|s| !s.layers.is_empty())
    }
}

/// A missing or unreadable file means nothing to resume.
pub fn load(path: &Path) -> LiveState {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Write through a temporary file so a crash or power cut never leaves a half-written file.
pub fn store(path: &Path, state: &LiveState) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string(state)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::effects::SwEffect;

    fn scene() -> Scene {
        Scene::single(SwEffect {
            kind: "wave".into(),
            colours: vec![[255, 0, 0]],
            ..Default::default()
        })
    }

    #[test]
    fn round_trip_and_missing_file() {
        let dir = std::env::temp_dir().join(format!("prizma-live-{}", std::process::id()));
        let path = dir.join("live.json");
        let hw = HwEffect {
            id: 0x03,
            colour: Some([1, 2, 3]),
            speed: 2,
            brightness: 4,
            reverse: true,
        };
        let st = LiveState {
            on: true,
            scene: Some(scene()),
            restore: Some(hw),
        };
        store(&path, &st).unwrap();
        assert_eq!(load(&path), st);
        assert!(load(&path).resumable());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load(&path), LiveState::default());
    }

    #[test]
    fn corrupt_file_or_empty_scene_resumes_nothing() {
        let dir = std::env::temp_dir().join(format!("prizma-live-bad-{}", std::process::id()));
        let path = dir.join("live.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "{ not json").unwrap();
        assert!(!load(&path).resumable());
        let empty = LiveState {
            on: true,
            scene: Some(Scene { layers: vec![] }),
            restore: None,
        };
        assert!(!empty.resumable());
        let off = LiveState {
            on: false,
            scene: Some(scene()),
            restore: None,
        };
        assert!(!off.resumable());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
