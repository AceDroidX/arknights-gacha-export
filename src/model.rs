use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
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

/// 终末地接口的单条原始记录。
///
/// 角色与武器接口都会随 `kind` 返回不同字段集合，例如角色寻访中的
/// `gift_intel_book` 没有 `charId`。使用透明 JSON 对象可完整保留当前及未来
/// 字段，避免因新增奖励类型或字段而无法读取记录。
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(transparent)]
pub struct EndfieldRecord {
    pub fields: Map<String, Value>,
}

/// 角色池记录与武器池记录都使用相同的原始数据载体，数组位置保留其来源接口。
pub type EndfieldCharRecord = EndfieldRecord;
pub type EndfieldWeaponRecord = EndfieldRecord;

impl EndfieldRecord {
    /// 兼容旧版本地数据：旧记录没有 `kind` 时均视为普通抽取记录。
    pub fn kind(&self) -> &str {
        self.get_str("kind").unwrap_or("draw")
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.fields.get(key).and_then(Value::as_str)
    }

    pub fn text(&self, key: &str) -> String {
        match self.fields.get(key) {
            Some(Value::String(value)) => value.clone(),
            Some(Value::Number(value)) => value.to_string(),
            Some(Value::Bool(value)) => value.to_string(),
            Some(Value::Null) | None => String::new(),
            Some(value) => value.to_string(),
        }
    }

    pub fn bool(&self, key: &str) -> Option<bool> {
        self.fields.get(key).and_then(Value::as_bool)
    }

    pub fn integer(&self, key: &str) -> Option<i64> {
        self.fields.get(key).and_then(Value::as_i64)
    }

    pub fn raw_json(&self) -> String {
        serde_json::to_string(&self.fields).unwrap_or_default()
    }

    pub fn key(&self) -> String {
        let item_id = ["charId", "weaponId", "nameText"]
            .into_iter()
            .map(|key| self.text(key))
            .find(|value| !value.is_empty())
            .unwrap_or_default();
        format!(
            "{}:{}:{}:{}:{}",
            self.text("poolId"),
            self.kind(),
            item_id,
            self.text("gachaTs"),
            self.text("seqId")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::EndfieldRecord;
    use serde_json::json;

    #[test]
    fn 保留附加奖励的所有原始字段() {
        let raw = json!({
            "kind": "gift_intel_book",
            "nameText": "寻访情报书",
            "poolId": "special_1_4_2",
            "poolName": "晨星于此闪耀",
            "gachaTs": "1786410000000",
            "seqId": "793",
            "futureField": {"nested": true}
        });
        let record: EndfieldRecord = serde_json::from_value(raw.clone()).unwrap();

        assert_eq!(record.kind(), "gift_intel_book");
        assert_eq!(record.text("charId"), "");
        assert_eq!(serde_json::to_value(record).unwrap(), raw);
    }

    #[test]
    fn 兼容缺少_kind_的旧版角色记录() {
        let record: EndfieldRecord = serde_json::from_value(json!({
            "poolId": "special_1_0_3",
            "charId": "chr_0018_dapan",
            "gachaTs": "1770439342803",
            "seqId": "212"
        }))
        .unwrap();

        assert_eq!(record.kind(), "draw");
        assert_eq!(
            record.key(),
            "special_1_0_3:draw:chr_0018_dapan:1770439342803:212"
        );
    }
}
