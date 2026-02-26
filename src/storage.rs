use crate::model::{ArknightsRecord, EndfieldCharRecord, EndfieldWeaponRecord, Storage};
use anyhow::{Context, Result};
use chrono::Utc;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const STORAGE_FILE: &str = "data/storage.json";
pub const BACKUP_DIR: &str = "data/backup";

pub fn load_storage() -> Result<Storage> {
    let path = Path::new(STORAGE_FILE);
    if !path.exists() {
        return Ok(Storage::new());
    }
    let content = fs::read_to_string(path).context("读取 storage.json 失败")?;
    let mut storage: Storage = serde_json::from_str(&content).context("解析 storage.json 失败")?;
    if storage.version.is_empty() {
        storage.version = "1.0".to_string();
    }
    Ok(storage)
}

pub fn save_storage(storage: &Storage) -> Result<()> {
    ensure_storage_dirs()?;
    let content = serde_json::to_string_pretty(storage).context("序列化 storage.json 失败")?;
    fs::write(STORAGE_FILE, content).context("写入 storage.json 失败")?;
    backup_storage(storage)?;
    Ok(())
}

fn ensure_storage_dirs() -> Result<()> {
    let parent = Path::new(STORAGE_FILE)
        .parent()
        .ok_or_else(|| anyhow::anyhow!("无效的存储路径"))?;
    if !parent.exists() {
        fs::create_dir_all(parent).context("创建存储目录失败")?;
    }
    let backup_dir = Path::new(BACKUP_DIR);
    if !backup_dir.exists() {
        fs::create_dir_all(backup_dir).context("创建备份目录失败")?;
    }
    Ok(())
}

fn backup_storage(storage: &Storage) -> Result<PathBuf> {
    let timestamp = Utc::now().format("%Y%m%d%H%M%S").to_string();
    let filename = format!("storage-{}.json", timestamp);
    let path = Path::new(BACKUP_DIR).join(filename);
    let content = serde_json::to_string_pretty(storage).context("序列化备份失败")?;
    fs::write(&path, content).context("写入备份失败")?;
    Ok(path)
}

pub fn merge_arknights_records(
    storage: &mut Storage,
    uid: &str,
    nick_name: Option<String>,
    new_records: Vec<ArknightsRecord>,
) -> usize {
    let user = storage
        .gacha
        .arknights
        .entry(uid.to_string())
        .or_default();
    let mut existing_keys: HashSet<String> = user.char.iter().map(|record| record.key()).collect();

    let mut added = 0usize;
    for record in new_records {
        let key = record.key();
        if existing_keys.insert(key) {
            user.char.push(record);
            added += 1;
        }
    }
    user.last_updated = Some(Utc::now().to_rfc3339());
    if let Some(name) = nick_name
        && !name.trim().is_empty()
    {
        user.nick_name = Some(name);
    }
    added
}

pub fn merge_endfield_char_records(
    storage: &mut Storage,
    uid: &str,
    nick_name: Option<String>,
    new_records: Vec<EndfieldCharRecord>,
) -> usize {
    let user = storage
        .gacha
        .endfield
        .entry(uid.to_string())
        .or_default();
    let mut existing_keys: HashSet<String> = user.char.iter().map(|record| record.key()).collect();

    let mut added = 0usize;
    for record in new_records {
        let key = record.key();
        if existing_keys.insert(key) {
            user.char.push(record);
            added += 1;
        }
    }
    user.last_updated = Some(Utc::now().to_rfc3339());
    if let Some(name) = nick_name
        && !name.trim().is_empty()
    {
        user.nick_name = Some(name);
    }
    added
}

pub fn merge_endfield_weapon_records(
    storage: &mut Storage,
    uid: &str,
    nick_name: Option<String>,
    new_records: Vec<EndfieldWeaponRecord>,
) -> usize {
    let user = storage
        .gacha
        .endfield
        .entry(uid.to_string())
        .or_default();
    let mut existing_keys: HashSet<String> =
        user.weapon.iter().map(|record| record.key()).collect();

    let mut added = 0usize;
    for record in new_records {
        let key = record.key();
        if existing_keys.insert(key) {
            user.weapon.push(record);
            added += 1;
        }
    }
    user.last_updated = Some(Utc::now().to_rfc3339());
    if let Some(name) = nick_name
        && !name.trim().is_empty()
    {
        user.nick_name = Some(name);
    }
    added
}

pub fn storage_summary(storage: &Storage, uid: &str, game: &str) -> Value {
    match game {
        "arknights" => {
            let total = storage
                .gacha
                .arknights
                .get(uid)
                .map(|user| user.char.len())
                .unwrap_or(0);
            serde_json::json!({"uid": uid, "total": total})
        }
        "endfield" => {
            let (char_total, weapon_total) = storage
                .gacha
                .endfield
                .get(uid)
                .map(|user| (user.char.len(), user.weapon.len()))
                .unwrap_or((0, 0));
            serde_json::json!({"uid": uid, "char_total": char_total, "weapon_total": weapon_total})
        }
        _ => serde_json::json!({"uid": uid, "total": 0}),
    }
}

pub fn list_arknights_users(storage: &Storage) -> Vec<(String, Option<String>)> {
    storage
        .gacha
        .arknights
        .iter()
        .map(|(uid, user)| (uid.clone(), user.nick_name.clone()))
        .collect()
}

pub fn list_endfield_users(storage: &Storage) -> Vec<(String, Option<String>)> {
    storage
        .gacha
        .endfield
        .iter()
        .map(|(uid, user)| (uid.clone(), user.nick_name.clone()))
        .collect()
}
