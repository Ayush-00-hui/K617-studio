//! Custom Animation Creator project storage (`creator_projects.json` in app config dir).

use crate::engine::timeline::TimelineClip;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CreatorProject {
    pub name: String,
    pub clip: TimelineClip,
}

pub fn load(path: &Path) -> Vec<CreatorProject> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn store(path: &Path, list: &[CreatorProject]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(list)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn upsert(list: &mut Vec<CreatorProject>, project: CreatorProject) -> Result<()> {
    let name = project.name.trim();
    if name.is_empty() {
        return Err(anyhow!("project name is empty"));
    }
    if name.chars().count() > 48 {
        return Err(anyhow!("project name is longer than 48 characters"));
    }
    let clean = CreatorProject {
        name: name.to_string(),
        clip: project.clip,
    };
    match list
        .iter_mut()
        .find(|p| p.name.to_lowercase() == name.to_lowercase())
    {
        Some(existing) => *existing = clean,
        None => list.push(clean),
    }
    list.sort_by_key(|p| p.name.to_lowercase());
    Ok(())
}

pub fn remove(list: &mut Vec<CreatorProject>, name: &str) {
    list.retain(|p| p.name != name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_store_roundtrip() {
        let dir = std::env::temp_dir().join(format!("prizma-creator-{}", std::process::id()));
        let path = dir.join("creator_projects.json");
        let mut list = Vec::new();
        upsert(
            &mut list,
            CreatorProject {
                name: "Intro Pulse".into(),
                clip: TimelineClip::default(),
            },
        )
        .unwrap();
        store(&path, &list).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "Intro Pulse");
        remove(&mut list, "Intro Pulse");
        assert!(list.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
