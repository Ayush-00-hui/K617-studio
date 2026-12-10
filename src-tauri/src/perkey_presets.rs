//! Saved per-key RGB presets and user-defined key zones, stored in `perkey_presets.json`
//! inside the application's config directory.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CustomZone {
    pub id: String,
    pub name: String,
    pub keys: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PerKeyPreset {
    pub name: String,
    pub layout_id: String,
    pub key_colors: BTreeMap<String, [u8; 4]>,
    #[serde(default)]
    pub zones: Vec<CustomZone>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct PerKeyStore {
    #[serde(default)]
    pub presets: Vec<PerKeyPreset>,
    #[serde(default)]
    pub zones: Vec<CustomZone>,
}

pub fn load(path: &Path) -> PerKeyStore {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Atomic write through a temporary file.
pub fn store(path: &Path, data: &PerKeyStore) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(data)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn upsert_preset(data: &mut PerKeyStore, preset: PerKeyPreset) -> Result<()> {
    let name = preset.name.trim();
    if name.is_empty() {
        return Err(anyhow!("preset name is empty"));
    }
    if name.chars().count() > 48 {
        return Err(anyhow!("preset name is longer than 48 characters"));
    }
    let clean = PerKeyPreset {
        name: name.to_string(),
        ..preset
    };
    match data
        .presets
        .iter_mut()
        .find(|p| p.name.to_lowercase() == name.to_lowercase())
    {
        Some(existing) => *existing = clean,
        None => data.presets.push(clean),
    }
    data.presets.sort_by_key(|p| p.name.to_lowercase());
    Ok(())
}

pub fn remove_preset(data: &mut PerKeyStore, name: &str) {
    data.presets.retain(|p| p.name != name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_roundtrip_and_upsert() {
        let dir = std::env::temp_dir().join(format!("prizma-perkey-{}", std::process::id()));
        let path = dir.join("perkey_presets.json");
        let mut s = PerKeyStore::default();
        let mut cols = BTreeMap::new();
        cols.insert("W".to_string(), [255, 0, 128, 255]);
        cols.insert("A".to_string(), [0, 255, 255, 128]);
        upsert_preset(
            &mut s,
            PerKeyPreset {
                name: "FPS Neon".into(),
                layout_id: "ansi".into(),
                key_colors: cols,
                zones: vec![],
            },
        )
        .unwrap();
        store(&path, &s).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.presets.len(), 1);
        assert_eq!(
            loaded.presets[0].key_colors.get("W"),
            Some(&[255, 0, 128, 255])
        );
        remove_preset(&mut s, "FPS Neon");
        assert!(s.presets.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
