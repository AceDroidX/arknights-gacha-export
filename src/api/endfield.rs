use crate::model::{EndfieldCharRecord, EndfieldWeaponRecord};
use anyhow::{anyhow, Context, Result};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use reqwest::header::CONTENT_TYPE;

const ACCOUNT_API: &str = "https://as.hypergryph.com";
const BINDING_API: &str = "https://binding-api-account-prod.hypergryph.com";
const EF_API: &str = "https://ef-webview.hypergryph.com";

#[derive(Debug, Clone)]
pub struct EndfieldAuth {
    pub u8_token: String,
    pub uid: String,
    pub nick_name: Option<String>,
}

#[derive(Deserialize)]
struct GrantData {
    token: String,
}

#[derive(Deserialize)]
struct BindingResponse {
    list: Vec<BindingEntry>,
}

#[derive(Deserialize)]
struct BindingEntry {
    #[serde(rename = "appCode")]
    app_code: String,
    #[serde(rename = "bindingList")]
    binding_list: Vec<BindingItem>,
}

#[derive(Deserialize)]
struct BindingItem {
    uid: String,
    #[serde(rename = "nickName")]
    nick_name: Option<String>,
    #[serde(default)]
    roles: Vec<BindingRole>,
}

#[derive(Deserialize)]
struct BindingRole {
    #[serde(rename = "nickName")]
    nick_name: Option<String>,
}

#[derive(Deserialize)]
struct U8TokenData {
    token: String,
}

#[derive(Deserialize)]
struct RecordResponse<T> {
    code: i32,
    msg: String,
    data: RecordData<T>,
}

#[derive(Deserialize)]
struct RecordData<T> {
    list: Vec<T>,
    #[serde(rename = "hasMore")]
    has_more: bool,
}

#[derive(Deserialize)]
struct PoolItem {
    #[serde(rename = "poolId")]
    pool_id: String,
    #[serde(rename = "poolName")]
    pool_name: String,
}

#[derive(Deserialize)]
struct PoolListResponse {
    code: i32,
    msg: String,
    data: Vec<PoolItem>,
}

pub async fn authenticate(client: &reqwest::Client, account_token: &str, debug: bool) -> Result<EndfieldAuth> {
    let grant_body = serde_json::json!({
        "token": account_token,
        "appCode": "be36d44aa36bfb5b",
        "type": 1
    });
    let grant_resp = request_json(
        client
            .post(format!("{}/user/oauth2/v2/grant", ACCOUNT_API))
            .json(&grant_body),
        "OAuth token",
    )
    .await?;
    if parse_status(&grant_resp)? != 0 {
        return Err(anyhow!("OAuth 授权失败: {}", parse_msg(&grant_resp)));
    }
    let grant_data: GrantData = parse_data(&grant_resp, "OAuth token")?;
    let oauth_token = grant_data.token;
    if debug {
        eprintln!("[DEBUG] OAUTH_TOKEN: {}", oauth_token);
    }

    let binding_resp = request_json(
        client
            .get(format!("{}/account/binding/v1/binding_list", BINDING_API))
            .query(&[("token", oauth_token.as_str())]),
        "绑定列表",
    )
    .await?;
    if parse_status(&binding_resp)? != 0 {
        return Err(anyhow!("获取绑定列表失败: {}", parse_msg(&binding_resp)));
    }
    let binding_data: BindingResponse = parse_data(&binding_resp, "绑定列表")?;
    let binding_item = binding_data
        .list
        .into_iter()
        .find(|entry| entry.app_code == "endfield")
        .and_then(|entry| entry.binding_list.into_iter().next())
        .ok_or_else(|| anyhow!("未找到终末地绑定 UID"))?;
    let uid = binding_item.uid;
    let nick_name = binding_item
        .nick_name
        .or_else(|| binding_item.roles.into_iter().find_map(|role| role.nick_name));

    let u8_body = serde_json::json!({
        "token": oauth_token,
        "uid": uid,
    });
    let u8_resp = request_json(
        client
            .post(format!("{}/account/binding/v1/u8_token_by_uid", BINDING_API))
            .json(&u8_body),
        "U8 token",
    )
    .await?;
    if parse_status(&u8_resp)? != 0 {
        return Err(anyhow!("获取 U8 token 失败: {}", parse_msg(&u8_resp)));
    }
    let u8_data: U8TokenData = parse_data(&u8_resp, "U8 token")?;
    let u8_token = u8_data.token;
    if debug {
        eprintln!("[DEBUG] U8_TOKEN: {}", u8_token);
    }

    let nick_name = match nick_name {
        Some(name) if !name.trim().is_empty() => Some(name),
        _ => None,
    };

    Ok(EndfieldAuth {
        u8_token,
        uid,
        nick_name,
    })
}

async fn request_json(
    request: reqwest::RequestBuilder,
    context: &str,
) -> Result<Value> {
    let response = request.send().await.context("请求失败")?;
    let status = response.status();
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let text = response.text().await.context("读取响应失败")?;
    let snippet = truncate_text(&text, 512);
    let value: Value = serde_json::from_str(&text).with_context(|| {
        format!(
            "解析 {} 响应失败: HTTP {}, Content-Type: {}, 响应片段: {}",
            context, status, content_type, snippet
        )
    })?;
    Ok(value)
}

fn parse_status(value: &Value) -> Result<i32> {
    if let Some(status) = value.get("status").and_then(|item| item.as_i64()) {
        return Ok(status as i32);
    }
    if let Some(status) = value.get("code").and_then(|item| item.as_i64()) {
        return Ok(status as i32);
    }
    Err(anyhow!(
        "响应缺少 status/code 字段，响应键: {}",
        summarize_json(value)
    ))
}

fn parse_msg(value: &Value) -> String {
    value
        .get("msg")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string()
}

fn parse_data<T: DeserializeOwned>(value: &Value, context: &str) -> Result<T> {
    let data = value
        .get("data")
        .cloned()
        .ok_or_else(|| anyhow!("{} 响应缺少 data", context))?;
    serde_json::from_value(data).with_context(|| format!("解析 {} 数据失败", context))
}

fn truncate_text(text: &str, max_chars: usize) -> String {
    let total = text.chars().count();
    let mut snippet: String = text.chars().take(max_chars).collect();
    if total > max_chars {
        snippet.push_str("...");
    }
    snippet
}

fn summarize_json(value: &Value) -> String {
    if let Some(object) = value.as_object() {
        let mut keys: Vec<&String> = object.keys().collect();
        keys.sort();
        return keys
            .into_iter()
            .map(|key| key.as_str())
            .collect::<Vec<&str>>()
            .join(",");
    }
    truncate_text(&value.to_string(), 256)
}

pub async fn fetch_char_records(
    client: &reqwest::Client,
    u8_token: &str,
    pool_type: &str,
    existing_keys: Option<&HashSet<String>>,
    stop_on_existing: bool,
) -> Result<Vec<EndfieldCharRecord>> {
    let mut all_records = Vec::new();
    let mut last_seq: Option<String> = None;
    loop {
        let mut params: Vec<(&str, String)> = vec![
            ("lang", "zh-cn".to_string()),
            ("pool_type", pool_type.to_string()),
            ("token", u8_token.to_string()),
            ("server_id", "1".to_string()),
        ];
        if let Some(seq_id) = last_seq.as_ref() {
            params.push(("seq_id", seq_id.to_string()));
        }

        let resp: RecordResponse<EndfieldCharRecord> = client
            .get(format!("{}/api/record/char", EF_API))
            .query(&params)
            .send()
            .await
            .context("请求终末地角色记录失败")?
            .json()
            .await
            .context("解析终末地角色记录失败")?;
        if resp.code != 0 {
            return Err(anyhow!("获取终末地角色记录失败: {}", resp.msg));
        }

        if resp.data.list.is_empty() {
            break;
        }
        let last = resp.data.list.last().cloned();
        let mut stop = false;
        for record in resp.data.list {
            if let Some(keys) = existing_keys
                && keys.contains(&record.key())
            {
                if stop_on_existing {
                    stop = true;
                    break;
                }
                continue;
            }
            all_records.push(record);
        }
        if stop {
            break;
        }
        if !resp.data.has_more {
            break;
        }
        if let Some(last_record) = last {
            let seq_id = last_record.text("seqId");
            if seq_id.is_empty() {
                break;
            }
            last_seq = Some(seq_id);
        } else {
            break;
        }
    }

    Ok(all_records)
}

pub async fn fetch_char_pools(
    client: &reqwest::Client,
    u8_token: &str,
) -> Result<Vec<(String, String)>> {
    let resp: PoolListResponse = client
        .get(format!("{}/api/record/char/pool", EF_API))
        .query(&[
            ("lang", "zh-cn"),
            ("token", u8_token),
            ("server_id", "1"),
        ])
        .send()
        .await
        .context("请求终末地角色池列表失败")?
        .json()
        .await
        .context("解析终末地角色池列表失败")?;
    if resp.code != 0 {
        return Err(anyhow!("获取终末地角色池列表失败: {}", resp.msg));
    }
    Ok(resp
        .data
        .into_iter()
        .map(|item| (item.pool_id, item.pool_name))
        .collect())
}

/// 将 poolId 转换为 pool_type 枚举字符串
/// 例如 `joint_1_2_2` → `E_CharacterGachaPoolType_Joint`
pub fn pool_id_to_pool_type(pool_id: &str) -> String {
    let prefix = pool_id.split('_').next().unwrap_or("");
    if prefix.is_empty() {
        return "E_CharacterGachaPoolType_Unknown".to_string();
    }
    let mut capitalized = String::new();
    let mut chars = prefix.chars();
    if let Some(first) = chars.next() {
        capitalized.push(first.to_ascii_uppercase());
        capitalized.push_str(chars.as_str());
    }
    format!("E_CharacterGachaPoolType_{}", capitalized)
}

pub async fn fetch_weapon_pools(
    client: &reqwest::Client,
    u8_token: &str,
) -> Result<Vec<(String, String)>> {
    let resp: PoolListResponse = client
        .get(format!("{}/api/record/weapon/pool", EF_API))
        .query(&[
            ("lang", "zh-cn"),
            ("token", u8_token),
            ("server_id", "1"),
        ])
        .send()
        .await
        .context("请求终末地武器池失败")?
        .json()
        .await
        .context("解析终末地武器池失败")?;
    if resp.code != 0 {
        return Err(anyhow!("获取终末地武器池失败: {}", resp.msg));
    }
    Ok(resp
        .data
        .into_iter()
        .map(|item| (item.pool_id, item.pool_name))
        .collect())
}

pub async fn fetch_weapon_records(
    client: &reqwest::Client,
    u8_token: &str,
    pool_id: &str,
    existing_keys: Option<&HashSet<String>>,
    stop_on_existing: bool,
) -> Result<Vec<EndfieldWeaponRecord>> {
    let mut all_records = Vec::new();
    let mut last_seq: Option<String> = None;
    loop {
        let mut params: Vec<(&str, String)> = vec![
            ("lang", "zh-cn".to_string()),
            ("pool_id", pool_id.to_string()),
            ("token", u8_token.to_string()),
            ("server_id", "1".to_string()),
        ];
        if let Some(seq_id) = last_seq.as_ref() {
            params.push(("seq_id", seq_id.to_string()));
        }

        let resp: RecordResponse<EndfieldWeaponRecord> = client
            .get(format!("{}/api/record/weapon", EF_API))
            .query(&params)
            .send()
            .await
            .context("请求终末地武器记录失败")?
            .json()
            .await
            .context("解析终末地武器记录失败")?;
        if resp.code != 0 {
            return Err(anyhow!("获取终末地武器记录失败: {}", resp.msg));
        }

        if resp.data.list.is_empty() {
            break;
        }
        let last = resp.data.list.last().cloned();
        let mut stop = false;
        for record in resp.data.list {
            if let Some(keys) = existing_keys
                && keys.contains(&record.key())
            {
                if stop_on_existing {
                    stop = true;
                    break;
                }
                continue;
            }
            all_records.push(record);
        }
        if stop {
            break;
        }
        if !resp.data.has_more {
            break;
        }
        if let Some(last_record) = last {
            let seq_id = last_record.text("seqId");
            if seq_id.is_empty() {
                break;
            }
            last_seq = Some(seq_id);
        } else {
            break;
        }
    }

    Ok(all_records)
}

pub fn default_char_pool_types() -> Vec<String> {
    vec![
        "E_CharacterGachaPoolType_Special".to_string(),
        "E_CharacterGachaPoolType_Standard".to_string(),
        "E_CharacterGachaPoolType_Beginner".to_string(),
    ]
}

 
