use crate::model::{EndfieldCharRecord, EndfieldWeaponRecord};
use anyhow::{Context, Result, anyhow};
use reqwest::header::CONTENT_TYPE;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::HashSet;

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

#[derive(Deserialize)]
struct CharMetaData {
    tabs: Vec<CharMetaTab>,
}

#[derive(Deserialize)]
struct CharMetaTab {
    #[serde(rename = "poolType")]
    pool_type: String,
}

/// 合并元数据、特殊池列表与基础池型，避免遗漏复刻池和历史新手池。
pub async fn fetch_char_pool_types(
    client: &reqwest::Client,
    u8_token: &str,
) -> Result<Vec<String>> {
    let value = request_json(
        client
            .get(format!("{}/api/record/char/meta", EF_API))
            .query(&[("lang", "zh-cn"), ("token", u8_token), ("server_id", "1")]),
        "终末地角色池元数据",
    )
    .await?;
    if parse_status(&value)? != 0 {
        return Err(anyhow!("获取终末地角色池元数据失败: {}", parse_msg(&value)));
    }
    let meta: CharMetaData = parse_data(&value, "终末地角色池元数据")?;
    let pools = fetch_char_pools(client, u8_token).await?;
    Ok(collect_char_pool_types(meta, pools))
}

fn collect_char_pool_types(meta: CharMetaData, pools: Vec<(String, String)>) -> Vec<String> {
    let mut types = default_char_pool_types();
    types.extend(
        meta.tabs
            .into_iter()
            .map(|tab| tab.pool_type)
            .filter(|t| !t.is_empty()),
    );
    types.extend(
        pools
            .into_iter()
            .filter(|(id, _)| !id.is_empty())
            .map(|(id, _)| pool_id_to_pool_type(&id)),
    );
    types.sort();
    types.dedup();
    types
}

pub async fn authenticate(
    client: &reqwest::Client,
    account_token: &str,
    debug: bool,
) -> Result<EndfieldAuth> {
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
    let nick_name = binding_item.nick_name.or_else(|| {
        binding_item
            .roles
            .into_iter()
            .find_map(|role| role.nick_name)
    });

    let u8_body = serde_json::json!({
        "token": oauth_token,
        "uid": uid,
    });
    let u8_resp = request_json(
        client
            .post(format!(
                "{}/account/binding/v1/u8_token_by_uid",
                BINDING_API
            ))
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

async fn request_json(request: reqwest::RequestBuilder, context: &str) -> Result<Value> {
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
        .query(&[("lang", "zh-cn"), ("token", u8_token), ("server_id", "1")])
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
        .query(&[("lang", "zh-cn"), ("token", u8_token), ("server_id", "1")])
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
        let value = request_json(
            weapon_records_request(client, u8_token, pool_id, last_seq.as_deref()),
            "终末地武器记录",
        )
        .await?;
        let code = parse_status(&value)?;
        if code != 0 {
            return Err(anyhow!(
                "获取终末地武器记录失败（{}）: {}",
                code,
                parse_msg(&value)
            ));
        }
        let data: RecordData<EndfieldWeaponRecord> = parse_data(&value, "终末地武器记录")?;

        if data.list.is_empty() {
            break;
        }
        let last = data.list.last().cloned();
        let mut stop = false;
        for record in data.list {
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
        if !data.has_more {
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

/// 单池查询使用 `pool_id`，兼容普通池和复刻池。
fn weapon_records_request(
    client: &reqwest::Client,
    u8_token: &str,
    pool_id: &str,
    last_seq: Option<&str>,
) -> reqwest::RequestBuilder {
    let mut params = vec![
        ("lang", "zh-cn"),
        ("pool_id", pool_id),
        ("token", u8_token),
        ("server_id", "1"),
    ];
    if let Some(seq_id) = last_seq {
        params.push(("seq_id", seq_id));
    }
    client
        .get(format!("{}/api/record/weapon", EF_API))
        .query(&params)
}

pub fn default_char_pool_types() -> Vec<String> {
    vec![
        "E_CharacterGachaPoolType_Special".to_string(),
        "E_CharacterGachaPoolType_Rerun".to_string(),
        "E_CharacterGachaPoolType_Standard".to_string(),
        "E_CharacterGachaPoolType_Beginner".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 武器单池请求兼容普通池和复刻池并保留分页参数() {
        let client = reqwest::Client::new();
        for pool_id in ["weponbox_1_5_1", "rerun_wpn_yvonne"] {
            for seq in [None, Some("60")] {
                let request = weapon_records_request(&client, "test-token", pool_id, seq)
                    .build()
                    .unwrap();
                assert_eq!(request.url().path(), "/api/record/weapon");
                let params: std::collections::HashMap<_, _> = request.url().query_pairs().collect();
                assert_eq!(params.get("pool_id").map(|v| v.as_ref()), Some(pool_id));
                assert!(!params.contains_key("pool_ids"));
                assert_eq!(params.get("seq_id").map(|v| v.as_ref()), seq);
                assert_eq!(params.get("server_id").map(|v| v.as_ref()), Some("1"));
            }
        }
    }

    #[test]
    fn 武器池列表兼容新增字段且包含复刻和下线池() {
        let response: PoolListResponse = serde_json::from_str(include_str!(
            "../../tests/fixtures/endfield/weapon-pool.json"
        ))
        .unwrap();
        assert_eq!(response.code, 0);
        assert_eq!(response.data.len(), 4);
        assert!(
            response
                .data
                .iter()
                .any(|p| p.pool_id == "rerun_wpn_yvonne")
        );
        // 样本中该池 online=false，仍保留以便查询历史记录。
        assert!(response.data.iter().any(|p| p.pool_id == "weponbox_1_4_1"));
    }

    #[test]
    fn 武器复刻记录允许空列表并正确结束分页() {
        let response: RecordResponse<EndfieldWeaponRecord> = serde_json::from_str(include_str!(
            "../../tests/fixtures/endfield/weapon-rerun.json"
        ))
        .unwrap();
        assert_eq!(response.code, 0);
        assert!(response.data.list.is_empty());
        assert!(!response.data.has_more);
    }

    #[test]
    fn 元数据发现复刻池并保留新手池和特殊池() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/endfield/char-meta.json"))
                .unwrap();
        let meta: CharMetaData = parse_data(&value, "角色池元数据").unwrap();
        let types = collect_char_pool_types(
            meta,
            vec![
                ("joint_1_2_2".to_string(), "辉光庆典".to_string()),
                ("rerun_chr_yvonne".to_string(), "绚丽异彩".to_string()),
            ],
        );
        assert_eq!(
            types,
            vec![
                "E_CharacterGachaPoolType_Beginner",
                "E_CharacterGachaPoolType_Joint",
                "E_CharacterGachaPoolType_Rerun",
                "E_CharacterGachaPoolType_Special",
                "E_CharacterGachaPoolType_Standard",
            ]
        );
    }

    #[test]
    fn 空池列表和空元数据仍查询历史基础池型() {
        let meta = CharMetaData { tabs: vec![] };
        let types = collect_char_pool_types(meta, vec![]);
        assert_eq!(types.len(), 4);
        assert!(types.iter().any(|t| t == "E_CharacterGachaPoolType_Rerun"));
        assert!(
            types
                .iter()
                .any(|t| t == "E_CharacterGachaPoolType_Beginner")
        );
    }

    #[test]
    fn 元数据直接使用服务端池型而非界面键名() {
        let value = serde_json::json!({"data": {"tabs": [
            {"key": "normal", "label": "", "poolType": "E_CharacterGachaPoolType_Standard"},
            {"key": "future", "label": "", "poolType": "E_CharacterGachaPoolType_Future"}
        ]}});
        let types = collect_char_pool_types(parse_data(&value, "元数据").unwrap(), vec![]);
        assert!(types.iter().any(|t| t == "E_CharacterGachaPoolType_Future"));
        assert!(!types.iter().any(|t| t == "E_CharacterGachaPoolType_Normal"));
    }

    #[test]
    fn 复刻记录保留版本字段和原始分页游标() {
        let raw: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/endfield/char-rerun.json"
        ))
        .unwrap();
        let response: RecordResponse<EndfieldCharRecord> =
            serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(response.code, 0);
        assert!(response.data.has_more);
        assert_eq!(response.data.list.len(), 5);
        assert_eq!(
            response.data.list.last().unwrap().text("seqId"),
            raw["data"]["list"][4]["seqId"].as_str().unwrap()
        );
        for (record, original) in response
            .data
            .list
            .into_iter()
            .zip(raw["data"]["list"].as_array().unwrap())
        {
            assert_eq!(record.integer("poolVersion"), Some(1));
            assert_eq!(serde_json::to_value(record).unwrap(), *original);
        }
    }
}
