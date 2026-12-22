//! Direct UTF-8 JSON loader reading canonical Jianghu content from `godot/labs/**/data/**`.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillDef {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub school: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub action_type: String,
    #[serde(default)]
    pub cooldown: i32,
    #[serde(default)]
    pub qi_cost: i32,
    #[serde(default)]
    pub range: i32,
    #[serde(default)]
    pub power: i32,
    #[serde(default)]
    pub damage_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TileDef {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub coords: [i32; 2],
    #[serde(default)]
    pub terrain: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub danger_tier: i32,
    #[serde(default)]
    pub law_heat: i32,
    #[serde(default)]
    pub bandit_activity: i32,
    #[serde(default)]
    pub market_access: i32,
    #[serde(default)]
    pub known_pois: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub slot: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ContentRegistry {
    pub skills: BTreeMap<String, SkillDef>,
    pub tiles: BTreeMap<String, TileDef>,
    pub items: BTreeMap<String, ItemDef>,
    pub loaded_from_repo: bool,
}

impl ContentRegistry {
    /// Loads canonical JSON specs, preferring `rust/data/` (promoted v2.0 layout) with fallback
    /// to the archived `godot/labs/**/data/**` trees.
    pub fn load_from_repo(repo_root: &Path) -> Result<Self, String> {
        let mut reg = Self::default();
        let promoted = repo_root.join("rust/data");
        let (skills_dir, tiles_dir, items_dir) = if promoted.join("skills").is_dir() {
            (
                promoted.join("skills"),
                promoted.join("tiles"),
                promoted.join("items"),
            )
        } else {
            (
                repo_root.join("godot/labs/combat_lab/data/skills"),
                repo_root.join("godot/labs/world_tile_lab/data/tiles"),
                repo_root.join("godot/labs/loot_lab/data/items"),
            )
        };

        if !skills_dir.is_dir() {
            return Err(format!(
                "skills directory not found: {}",
                skills_dir.display()
            ));
        }
        for skill in load_json_dir::<SkillDef>(&skills_dir)? {
            reg.skills.insert(skill.id.clone(), skill);
        }
        if tiles_dir.is_dir() {
            for tile in load_json_dir::<TileDef>(&tiles_dir)? {
                reg.tiles.insert(tile.id.clone(), tile);
            }
        }
        if items_dir.is_dir() {
            for item in load_json_dir::<ItemDef>(&items_dir)? {
                reg.items.insert(item.id.clone(), item);
            }
        }
        reg.loaded_from_repo = true;
        Ok(reg)
    }

    pub fn load_or_empty(repo_root: &Path) -> Self {
        Self::load_from_repo(repo_root).unwrap_or_default()
    }
}

fn load_json_dir<T: for<'de> Deserialize<'de>>(dir: &Path) -> Result<Vec<T>, String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    entries.sort();

    let mut out = Vec::with_capacity(entries.len());
    for path in entries {
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let parsed: T = serde_json::from_str(&text)
            .map_err(|e| format!("failed parsing {}: {e}", path.display()))?;
        out.push(parsed);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn loads_canonical_jianghu_json_assets() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let reg = ContentRegistry::load_from_repo(&repo).expect("repo json assets load");
        assert!(
            reg.skills.len() >= 20,
            "expected >=20 skills, got {}",
            reg.skills.len()
        );
        assert_eq!(reg.skills["skill.blade.pofeng_dao"].display_name, "破风刀");
        assert_eq!(reg.skills["skill.fist.leishen_yin"].display_name, "雷神印");
        assert_eq!(reg.skills["skill.dianxue.pozhao"].display_name, "洞门指");
        assert!(reg.tiles.contains_key("tile.qinghe.town"));
        assert_eq!(reg.tiles["tile.qinghe.town"].display_name, "清河镇");
        assert!(
            reg.items.len() >= 30,
            "expected >=30 items, got {}",
            reg.items.len()
        );
    }

    #[test]
    fn content_registry_iterates_in_canonical_sorted_key_order() {
        let mut reg = ContentRegistry::default();
        for id in ["skill.z", "skill.a", "skill.m"] {
            reg.skills.insert(
                id.to_owned(),
                SkillDef {
                    id: id.to_owned(),
                    display_name: id.to_owned(),
                    school: String::new(),
                    tags: Vec::new(),
                    action_type: String::new(),
                    cooldown: 0,
                    qi_cost: 0,
                    range: 0,
                    power: 0,
                    damage_type: String::new(),
                },
            );
        }
        for id in ["tile.z", "tile.a", "tile.m"] {
            reg.tiles.insert(
                id.to_owned(),
                TileDef {
                    id: id.to_owned(),
                    display_name: id.to_owned(),
                    coords: [0, 0],
                    terrain: String::new(),
                    tags: Vec::new(),
                    danger_tier: 0,
                    law_heat: 0,
                    bandit_activity: 0,
                    market_access: 0,
                    known_pois: Vec::new(),
                },
            );
        }
        for id in ["item.z", "item.a", "item.m"] {
            reg.items.insert(
                id.to_owned(),
                ItemDef {
                    id: id.to_owned(),
                    display_name: id.to_owned(),
                    slot: String::new(),
                    kind: String::new(),
                    tags: Vec::new(),
                },
            );
        }

        let skill_keys: Vec<&str> = reg.skills.keys().map(String::as_str).collect();
        let tile_keys: Vec<&str> = reg.tiles.keys().map(String::as_str).collect();
        let item_keys: Vec<&str> = reg.items.keys().map(String::as_str).collect();
        assert_eq!(skill_keys, ["skill.a", "skill.m", "skill.z"]);
        assert_eq!(tile_keys, ["tile.a", "tile.m", "tile.z"]);
        assert_eq!(item_keys, ["item.a", "item.m", "item.z"]);
    }
}
