use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Storage {
    pub version: String,
    pub gacha: GachaStorage,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            version: "1.0".to_string(),
            gacha: GachaStorage::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GachaStorage {
    pub arknights: HashMap<String, ArknightsUser>,
    pub endfield: HashMap<String, EndfieldUser>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ArknightsUser {
    #[serde(rename = "lastUpdated")]
    pub last_updated: Option<String>,
    #[serde(rename = "nickName")]
    pub nick_name: Option<String>,
    pub char: Vec<ArknightsRecord>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EndfieldUser {
    #[serde(rename = "lastUpdated")]
    pub last_updated: Option<String>,
    #[serde(rename = "nickName")]
    pub nick_name: Option<String>,
    pub char: Vec<EndfieldCharRecord>,
    pub weapon: Vec<EndfieldWeaponRecord>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ArknightsRecord {
    pub pool_id: String,
    pub pool_name: String,
    pub char_id: String,
    pub char_name: String,
    pub rarity: i32,
    #[serde(default)]
    pub is_new: bool,
    pub gacha_ts: String,
    pub pos: i32,
}

impl ArknightsRecord {
    pub fn key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.pool_id, self.char_id, self.gacha_ts, self.pos
        )
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EndfieldCharRecord {
    pub pool_id: String,
    pub pool_name: String,
    pub char_id: String,
    pub char_name: String,
    pub rarity: i32,
    #[serde(default)]
    pub is_free: bool,
    #[serde(default)]
    pub is_new: bool,
    pub gacha_ts: String,
    pub seq_id: String,
}

impl EndfieldCharRecord {
    pub fn key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.pool_id, self.char_id, self.gacha_ts, self.seq_id
        )
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EndfieldWeaponRecord {
    pub pool_id: String,
    pub pool_name: String,
    pub weapon_id: String,
    pub weapon_name: String,
    pub weapon_type: String,
    pub rarity: i32,
    #[serde(default)]
    pub is_new: bool,
    pub gacha_ts: String,
    pub seq_id: String,
}

impl EndfieldWeaponRecord {
    pub fn key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.pool_id, self.weapon_id, self.gacha_ts, self.seq_id
        )
    }
}
