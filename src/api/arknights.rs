use crate::model::ArknightsRecord;
use anyhow::{anyhow, Context, Result};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use reqwest::header::CONTENT_TYPE;

const ACCOUNT_API: &str = "https://as.hypergryph.com";
const BINDING_API: &str = "https://binding-api-account-prod.hypergryph.com";
const AK_API: &str = "https://ak.hypergryph.com";

#[derive(Debug, Clone)]
pub struct ArknightsAuth {
    pub u8_token: String,
    pub uid: String,
    pub nick_name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArknightsCategory {
    pub id: String,
    pub name: String,
}

pub struct HistoryParams<'a> {
    pub account_token: &'a str,
    pub role_token: &'a str,
    pub uid: &'a str,
    pub category: &'a str,
    pub page_size: usize,
    pub existing_keys: Option<&'a HashSet<String>>,
    pub stop_on_existing: bool,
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
}

#[derive(Deserialize)]
struct U8TokenData {
    token: String,
}

#[derive(Deserialize)]
struct RoleLoginResponse {
    code: i32,
    msg: String,
}

#[derive(Deserialize)]
struct GachaCateItem {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct GachaHistoryData {
    list: Vec<ArknightsRecord>,
    #[serde(rename = "hasMore")]
    has_more: bool,
}

pub async fn authenticate(client: &reqwest::Client, account_token: &str, debug: bool) -> Result<ArknightsAuth> {
    let basic_resp = request_json(
        client
            .get(format!("{}/user/info/v1/basic", ACCOUNT_API))
            .query(&[("token", account_token)]),
        "账号信息",
    )
    .await?;
    if parse_status(&basic_resp)? != 0 {
        return Err(anyhow!("账号 token 无效: {}", parse_msg(&basic_resp)));
    }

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
            .query(&[("token", oauth_token.as_str()), ("appCode", "arknights")]),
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
        .find(|entry| entry.app_code == "arknights")
        .and_then(|entry| entry.binding_list.into_iter().next())
        .ok_or_else(|| anyhow!("未找到明日方舟绑定 UID"))?;
    let uid = binding_item.uid;
    let nick_name = binding_item.nick_name;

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

    let login_body = serde_json::json!({
        "token": u8_token,
        "source_from": "",
        "share_type": "",
        "share_by": ""
    });
    let login_resp: RoleLoginResponse = client
        .post(format!("{}/user/api/role/login", AK_API))
        .json(&login_body)
        .send()
        .await
        .context("角色登录请求失败")?
        .json()
        .await
        .context("解析角色登录响应失败")?;
    if login_resp.code != 0 {
        return Err(anyhow!("角色登录失败: {}", login_resp.msg));
    }

    let mut role_headers = HeaderMap::new();
    role_headers.insert(
        "x-role-token",
        HeaderValue::from_str(&u8_token).context("角色 token 无效")?,
    );
    role_headers.insert(
        "x-account-token",
        HeaderValue::from_str(account_token).context("账号 token 无效")?,
    );

    let _role_info_resp = request_json(
        client
            .get(format!("{}/user/api/role/info", AK_API))
            .headers(role_headers)
            .query(&[
                ("source_from", ""),
                ("share_type", ""),
                ("share_by", ""),
            ]),
        "角色信息",
    )
    .await?;

    Ok(ArknightsAuth {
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
    if let (Some(message), Some(reason)) = (
        value.get("message").and_then(|item| item.as_str()),
        value.get("reason").and_then(|item| item.as_str()),
    ) {
        return Err(anyhow!("服务端拒绝: {} ({})", message, reason));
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

pub async fn fetch_categories(
    client: &reqwest::Client,
    account_token: &str,
    role_token: &str,
    uid: &str,
) -> Result<Vec<ArknightsCategory>> {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-account-token",
        HeaderValue::from_str(account_token).context("账号 token 无效")?,
    );
    headers.insert(
        "x-role-token",
        HeaderValue::from_str(role_token).context("角色 token 无效")?,
    );

    let resp = request_json(
        client
            .get(format!("{}/user/api/inquiry/gacha/cate", AK_API))
            .headers(headers)
            .query(&[("uid", uid)]),
        "抽卡类别",
    )
    .await?;
    if let Some(reason) = resp.get("reason").and_then(|item| item.as_str())
        && reason == "MissingCookie"
    {
        return Err(anyhow!("抽卡类别请求缺少 Cookie: ak-user-center"));
    }
    if parse_status(&resp)? != 0 {
        return Err(anyhow!("获取抽卡类别失败: {}", parse_msg(&resp)));
    }
    let data: Vec<GachaCateItem> = parse_data(&resp, "抽卡类别")?;
    Ok(data
        .into_iter()
        .map(|item| ArknightsCategory {
            id: item.id,
            name: item.name,
        })
        .collect())
}

pub async fn fetch_history(
    client: &reqwest::Client,
    params: HistoryParams<'_>,
) -> Result<Vec<ArknightsRecord>> {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-account-token",
        HeaderValue::from_str(params.account_token).context("账号 token 无效")?,
    );
    headers.insert(
        "x-role-token",
        HeaderValue::from_str(params.role_token).context("角色 token 无效")?,
    );

    let mut all_records = Vec::new();
    let mut last_pos: Option<i32> = None;
    let mut last_ts: Option<String> = None;

    loop {
        let mut query_params: Vec<(&str, String)> = vec![
            ("uid", params.uid.to_string()),
            ("category", params.category.to_string()),
            ("size", params.page_size.to_string()),
        ];
        if let (Some(pos), Some(ts)) = (last_pos, last_ts.as_ref()) {
            query_params.push(("pos", pos.to_string()));
            query_params.push(("gachaTs", ts.to_string()));
        }

        let resp = request_json(
            client
                .get(format!("{}/user/api/inquiry/gacha/history", AK_API))
                .headers(headers.clone())
                .query(&query_params),
            "抽卡记录",
        )
        .await?;
        if parse_status(&resp)? != 0 {
            return Err(anyhow!("获取抽卡记录失败: {}", parse_msg(&resp)));
        }
        let data: GachaHistoryData = parse_data(&resp, "抽卡记录")?;

        if data.list.is_empty() {
            break;
        }

        let last = data.list.last().cloned();
        let mut stop = false;
        for record in data.list {
            if let Some(keys) = params.existing_keys
                && keys.contains(&record.key())
            {
                if params.stop_on_existing {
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
            last_pos = Some(last_record.pos);
            last_ts = Some(last_record.gacha_ts);
        } else {
            break;
        }
    }

    Ok(all_records)
}
