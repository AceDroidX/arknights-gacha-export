# 抽卡记录接口整理

本文档基于浏览器导出的网络记录（`Arknights.json`、`Endfield-char.json`、`Endfield-weapon.json`）及 2026-09-01 的实际接口响应整理，仅保留实现导出所需的关键信息。涉及隐私或敏感信息（token、uid、cookie 等）已替换为占位符。

占位符约定：
- `<ACCOUNT_TOKEN>`：明日方舟网页端账号 token（来自网页参数或已有会话）
- `<OAUTH_TOKEN>`：账号 OAuth token（通过 grant 接口获取）
- `<UID>`：游戏内 UID（官服角色 uid）
- `<U8_TOKEN>`：U8 token（通过绑定接口获取，终末地也用于 gacha 接口）
- `<ROLE_TOKEN>`：角色 token（在日志中与 `<U8_TOKEN>` 相同）

时间戳说明：日志中时间字段一般为字符串形式的毫秒时间戳（如 `"1770697079082"`），不要直接当作秒。

---

# 明日方舟 (Arknights)

## 1. 账号与角色认证链路

### 1.1 获取账号基础信息
- 方法：GET
- URL：`https://as.hypergryph.com/user/info/v1/basic?token=<ACCOUNT_TOKEN>`
- 说明：验证账号 token 是否可用，返回 `hgId` 等信息。
- 响应字段（示例结构）：
```json
{
  "status": 0,
  "msg": "OK",
  "data": {
    "hgId": "<HG_ID>",
    "phone": "<MASKED>",
    "email": null,
    "identityNum": "<MASKED>",
    "identityName": "<MASKED>",
    "nickName": null,
    "isMinor": false,
    "isLatestUserAgreement": true
  }
}
```

### 1.2 OAuth 授权换取账号 token
- 方法：POST
- URL：`https://as.hypergryph.com/user/oauth2/v2/grant`
- Content-Type：`application/json;charset=utf-8`
- Body：
```json
{
  "token": "<ACCOUNT_TOKEN>",
  "appCode": "be36d44aa36bfb5b",
  "type": 1
}
```
- 响应字段（核心）：
```json
{
  "status": 0,
  "msg": "OK",
  "data": {
    "token": "<OAUTH_TOKEN>",
    "hgId": "<HG_ID>"
  }
}
```

### 1.3 获取绑定的游戏角色列表
- 方法：GET
- URL：`https://binding-api-account-prod.hypergryph.com/account/binding/v1/binding_list?token=<OAUTH_TOKEN>&appCode=arknights`
- 响应字段（核心）：
```json
{
  "status": 0,
  "msg": "OK",
  "data": {
    "list": [
      {
        "appCode": "arknights",
        "appName": "明日方舟",
        "bindingList": [
          {
            "uid": "<UID>",
            "isOfficial": true,
            "channelName": "官服",
            "nickName": "<NICKNAME>",
            "registerTs": 1762206654
          }
        ]
      }
    ]
  }
}
```

#### 1.3.1 获取所有游戏的绑定列表（含明日方舟与终末地）
- 方法：GET
- URL：`https://binding-api-account-prod.hypergryph.com/account/binding/v1/binding_list?token=<OAUTH_TOKEN>`
- 说明：不传 `appCode` 时，会返回账号下所有游戏的绑定信息，可一次性拿到明日方舟与终末地的 UID。
- 响应字段（示例结构）：
```json
{
  "status": 0,
  "msg": "OK",
  "data": {
    "list": [
      {
        "appCode": "arknights",
        "appName": "明日方舟",
        "bindingList": [
          {
            "uid": "<ARKNIGHTS_UID>",
            "channelName": "官服",
            "nickName": "<NICKNAME>",
            "registerTs": 1762206654
          }
        ]
      },
      {
        "appCode": "endfield",
        "appName": "明日方舟：终末地",
        "bindingList": [
          {
            "uid": "<ENDFIELD_UID>",
            "channelName": "官服",
            "registerTs": 1768906338,
            "roles": [
              {
                "serverId": "1",
                "serverName": "China",
                "roleId": "<ROLE_ID>",
                "nickName": "<NICKNAME>",
                "level": 53
              }
            ]
          }
        ]
      }
    ]
  }
}
```

### 1.4 使用 UID 换取 U8 token
- 方法：POST
- URL：`https://binding-api-account-prod.hypergryph.com/account/binding/v1/u8_token_by_uid`
- Content-Type：`application/json;charset=utf-8`
- Body：
```json
{
  "token": "<OAUTH_TOKEN>",
  "uid": "<UID>"
}
```
- 响应字段（核心）：
```json
{
  "status": 0,
  "msg": "OK",
  "data": {
    "token": "<U8_TOKEN>"
  }
}
```

### 1.5 角色登录
- 方法：POST
- URL：`https://ak.hypergryph.com/user/api/role/login`
- Content-Type：`application/json`
- Body：
```json
{
  "token": "<U8_TOKEN>",
  "source_from": "",
  "share_type": "",
  "share_by": ""
}
```
- 响应：`{"code":0,"msg":"","data":{}}`，同时会设置 `ak-user-center` cookie（导出程序通常不依赖该 cookie）。

### 1.6 获取角色信息（用于初始化会话）
- 方法：GET
- URL：`https://ak.hypergryph.com/user/api/role/info?source_from=&share_type=&share_by=`
- 说明：该请求会设置 `ak-user-center` Cookie（`Set-Cookie`），后续 `https://ak.hypergryph.com/*` 接口需携带该 Cookie 以维持会话。
- 关键请求头：
  - `x-role-token: <ROLE_TOKEN>`（日志中与 `<U8_TOKEN>` 相同）
- 响应字段（核心）：
```json
{
  "code": 0,
  "msg": "",
  "data": {
    "channelId": 1,
    "uid": "<UID>",
    "name": "<NICKNAME>"
  }
}
```

## 2. 抽卡类别与记录

> 注意：以下接口请求均需携带 `ak-user-center` Cookie。

### 2.1 获取抽卡类别
- 方法：GET
- URL：`https://ak.hypergryph.com/user/api/inquiry/gacha/cate?uid=<UID>`
- 关键请求头：
  - `x-account-token: <ACCOUNT_TOKEN>`
  - `x-role-token: <ROLE_TOKEN>`
- 响应字段（示例）：
```json
{
  "code": 0,
  "data": [
    {"id": "spring_fest", "name": "限定寻访\n春节"},
    {"id": "anniver_fest", "name": "限定寻访\n庆典"},
    {"id": "normal", "name": "标准寻访"}
  ],
  "msg": ""
}
```

### 2.2 获取抽卡记录（按类别）
- 方法：GET
- URL：`https://ak.hypergryph.com/user/api/inquiry/gacha/history`
- 必填 Query：
  - `uid=<UID>`
  - `category=<CATEGORY_ID>`
  - `size=<PAGE_SIZE>`（示例为 `10`）
- 可选 Query（分页）：
  - `pos=<LAST_POS>`
  - `gachaTs=<LAST_GACHA_TS>`
- 关键请求头：
  - `x-account-token: <ACCOUNT_TOKEN>`
  - `x-role-token: <ROLE_TOKEN>`
- 响应字段：
```json
{
  "code": 0,
  "msg": "",
  "data": {
    "list": [
      {
        "poolId": "<POOL_ID>",
        "poolName": "<POOL_NAME>",
        "charId": "<CHAR_ID>",
        "charName": "<CHAR_NAME>",
        "rarity": 2,
        "isNew": false,
        "gachaTs": "1770697079082",
        "pos": 0
      }
    ],
    "hasMore": true
  }
}
```

#### 分页规则（从日志推断）
1. 首次请求仅传 `uid`、`category`、`size`。
2. 若 `hasMore=true`，取上一页 `list` 的最后一条记录，使用其 `pos` 和 `gachaTs` 作为下一页的 `pos` 和 `gachaTs` 参数。
3. 继续翻页直到 `hasMore=false`。

#### pos 字段说明（补充）
- `pos` 表示同一批次抽取（通常是十连）内的顺序索引，范围为 `0..9`。
- 对单抽而言，该批次只有一条记录，`pos` 固定为 `0`。
- `pos` 不是全局递增序号，必须与 `gachaTs` 组合使用才有顺序意义。

---

# 明日方舟：终末地 (Arknights: Endfield)

## 1. U8 token 来源

日志中 WebView 页面 URL 携带 `u8_token`：

```
https://ef-webview.hypergryph.com/page/gacha_char?pool_id=<POOL_ID>&platform=Android&channel=1&subChannel=1&lang=zh-cn&server=1&u8_token=<U8_TOKEN>
```

抽卡接口直接使用该 token：`
token=<U8_TOKEN>
`。

### 1.1 通过账号 token 获取 U8 token（推荐）
- 说明：终末地也可使用账号 token 走与明日方舟相同的授权链路。
- 流程：
  1. 使用 `grant` 接口获取 `<OAUTH_TOKEN>`。
  2. 使用 `binding_list`（不传 `appCode`）获取终末地 `<ENDFIELD_UID>`。
  3. 使用 `u8_token_by_uid` 接口传入 `<ENDFIELD_UID>` 换取 `<U8_TOKEN>`。

## 2. 抽卡池信息（角色/武器通用）

- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/content?lang=zh-cn&pool_id=<POOL_ID>&server_id=1`
- 响应字段：
  - `pool.pool_gacha_type`: `char` 或 `weapon`
  - `pool.pool_name`: 卡池名称
  - `pool.all`: 卡池内所有可出物品
  - 角色池常见字段：`up6_name`、`up6_item_name`、`rotate_list` 等
  - 武器池常见字段：`gift_content`、`gift_weapon_name` 等

## 3. 角色抽卡记录

### 3.1 获取角色池列表
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/char/pool?lang=zh-cn&token=<U8_TOKEN>&server_id=1`
- 用途：返回当前开放的特殊角色池（例如联合池），用于发现额外的 `pool_type`；它不是全部历史角色池的列表。
- 当前没有这类特殊池开放时，接口成功响应的 `data` 为一个空数组：
```json
{
  "code": 0,
  "data": [],
  "msg": ""
}
```
- 有特殊池开放时，数组元素结构如下：
```json
{
  "poolId": "joint_1_2_2",
  "poolName": "辉光庆典"
}
```

### 3.2 拉取记录
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/char`
- 必填 Query：
  - `lang=zh-cn`
  - `pool_type=<POOL_TYPE>`
  - `token=<U8_TOKEN>`
  - `server_id=1`
- 可选 Query（分页）：
  - `seq_id=<LAST_SEQ_ID>`
- `pool_type` 取值：
  - `E_CharacterGachaPoolType_Special`
  - `E_CharacterGachaPoolType_Standard`
  - `E_CharacterGachaPoolType_Beginner`
  - `E_CharacterGachaPoolType_Joint`（对应 `poolId` 以 `joint_` 开头的卡池）
- 说明：前三种基础池型应始终主动查询；当角色池列表非空时，再根据 `poolId` 前缀推断额外池型，例如 `joint_1_2_2` 对应 `E_CharacterGachaPoolType_Joint`。

### 3.3 响应字段与记录类型
`data.list` 是混合记录列表，必须使用 `kind` 区分条目类型。`nameText` 是接口提供的展示名称；对角色抽取，它通常与 `charName` 表达同一名称。

#### 角色抽取记录（`kind: "draw"`）
```json
{
  "code": 0,
  "msg": "",
  "data": {
    "list": [
      {
        "kind": "draw",
        "nameText": "大潘",
        "poolId": "special_1_0_3",
        "poolName": "轻飘飘的信使",
        "charId": "chr_0018_dapan",
        "charName": "大潘",
        "rarity": 5,
        "isFree": false,
        "isNew": false,
        "gachaTs": "1770439342803",
        "seqId": "212"
      }
    ],
    "hasMore": true
  }
}
```

角色抽取记录包含 `poolId`、`poolName`、`charId`、`charName`、`rarity`、`isFree`、`isNew`、`gachaTs` 与 `seqId`，可作为角色抽卡记录导出。

#### 附加奖励记录（`kind: "gift_*"`）
角色记录中可能夹带附加奖励。以下为实际观察到的寻访情报书条目：
```json
{
  "kind": "gift_intel_book",
  "nameText": "寻访情报书",
  "poolId": "special_1_4_2",
  "poolName": "晨星于此闪耀",
  "gachaTs": "<GACHA_TS>",
  "seqId": "<SEQ_ID>"
}
```

这类条目不含 `charId`、`charName`、`rarity`、`isFree` 或 `isNew`，因此不能套用角色抽取记录的数据模型。读取器应以 `kind` 区分异构条目，并完整保留每个条目的原始字段；`gift_*` 条目应作为附加奖励记录保存，在导出时保留其类型和可用字段。

### 3.4 分页规则
1. 首次请求不传 `seq_id`。
2. 若 `hasMore=true`，先在过滤前的原始 `list` 中取最后一条记录的 `seqId`，作为下一页的 `seq_id`；该条记录可能是附加奖励。
3. 继续翻页直到 `hasMore=false`。

## 4. 武器抽卡记录

### 4.1 获取武器池列表
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/weapon/pool?lang=zh-cn&token=<U8_TOKEN>&server_id=1`
- 响应字段（示例）：
```json
{
  "code": 0,
  "data": [
    {"poolId": "weponbox_1_0_1", "poolName": "熔铸申领"},
    {"poolId": "weaponbox_constant_2", "poolName": "星声申领"}
  ],
  "msg": ""
}
```

### 4.2 拉取武器记录
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/weapon`
- 必填 Query：
  - `lang=zh-cn`
  - `pool_id=<POOL_ID>`
  - `token=<U8_TOKEN>`
  - `server_id=1`
- 可选 Query（分页）：
  - `seq_id=<LAST_SEQ_ID>`

### 4.3 响应字段
当前观察到的武器记录均为 `kind: "draw"`；它们新增了 `kind` 和 `nameText` 两个展示/类型字段，原有武器字段保持不变。
```json
{
  "code": 0,
  "msg": "",
  "data": {
    "list": [
      {
        "kind": "draw",
        "nameText": "寻路者道标",
        "poolId": "weponbox_1_0_1",
        "poolName": "熔铸申领",
        "weaponId": "wpn_lance_0003",
        "weaponName": "寻路者道标",
        "weaponType": "E_WeaponType_Lance",
        "rarity": 4,
        "isNew": false,
        "gachaTs": "1769565182199",
        "seqId": "60"
      }
    ],
    "hasMore": true
  }
}
```

### 4.4 分页规则
同角色记录：在原始 `list` 中使用最后一条的 `seqId` 作为下一页的 `seq_id`。

---

# 额外说明

- 文档中的 `token`、`uid`、`cookie` 均为占位符，导出程序中需要替换为真实值。
- 日志中接口多带 `If-None-Match`，可能返回 `304`；导出程序可不带该头，直接获取 `200`。
- 请求头中只保留了必要字段（`x-account-token`、`x-role-token`），其他如 `User-Agent`、`Origin` 等通常不是必须的。
