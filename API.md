# 抽卡记录接口整理

本文档说明《明日方舟》与《明日方舟：终末地》抽卡记录接口的认证流程、请求参数、响应结构和分页规则。示例中的 token、uid、cookie 等敏感信息使用占位符。

占位符约定：

- `<ACCOUNT_TOKEN>`：明日方舟网页端账号 token（来自网页参数或已有会话）
- `<OAUTH_TOKEN>`：账号 OAuth token（通过 grant 接口获取）
- `<UID>`：游戏内 UID（官服角色 uid）
- `<U8_TOKEN>`：U8 token（通过绑定接口获取，终末地也用于 gacha 接口）
- `<ROLE_TOKEN>`：角色 token（角色认证使用的 U8 token）

时间戳说明：抽卡记录的时间字段一般为字符串形式的毫秒时间戳（如 `"1770697079082"`），不要直接当作秒。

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
- 响应：`{"code":0,"msg":"","data":{}}`，同时会设置 `ak-user-center` cookie。

### 1.6 获取角色信息（用于初始化会话）
- 方法：GET
- URL：`https://ak.hypergryph.com/user/api/role/info?source_from=&share_type=&share_by=`
- 说明：该请求会设置 `ak-user-center` Cookie（`Set-Cookie`），后续 `https://ak.hypergryph.com/*` 接口需携带该 Cookie 以维持会话。
- 关键请求头：
  - `x-role-token: <ROLE_TOKEN>`（角色认证使用的 U8 token）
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

#### 分页规则
1. 首次请求仅传 `uid`、`category`、`size`。
2. 若 `hasMore=true`，取上一页 `list` 的最后一条记录，使用其 `pos` 和 `gachaTs` 作为下一页的 `pos` 和 `gachaTs` 参数。
3. 继续翻页直到 `hasMore=false`。

#### pos 字段说明
- `pos` 表示同一批次抽取（通常是十连）内的顺序索引，范围为 `0..9`。
- 对单抽而言，该批次只有一条记录，`pos` 固定为 `0`。
- `pos` 不是全局递增序号，必须与 `gachaTs` 组合使用才有顺序意义。

---

# 明日方舟：终末地 (Arknights: Endfield)

## 1. U8 token 来源

游戏 WebView 页面的 URL 可携带 `u8_token`：

```
https://ef-webview.hypergryph.com/page/gacha_char?pool_id=<POOL_ID>&platform=Android&channel=1&subChannel=1&lang=zh-cn&server=1&u8_token=<U8_TOKEN>
```

抽卡记录接口通过 Query 参数 `token=<U8_TOKEN>` 使用该 token。

### 1.1 通过账号 token 获取 U8 token（推荐）
- 说明：终末地也可使用账号 token 走与明日方舟相同的授权链路。
- 流程：
  1. 使用 `grant` 接口获取 `<OAUTH_TOKEN>`。
  2. 使用 `binding_list`（不传 `appCode`）获取终末地 `<ENDFIELD_UID>`。
  3. 使用 `u8_token_by_uid` 接口传入 `<ENDFIELD_UID>` 换取 `<U8_TOKEN>`。

## 2. 抽卡池信息（角色/武器通用）

- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/content?lang=zh-cn&pool_id=<POOL_ID>&server_id=1`
- 此接口不需要 `token`，返回池配置，不用于用户记录分页。

响应的 `data` 字段包含：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `pool.pool_gacha_type` | 字符串 | `char` 或 `weapon` |
| `pool.pool_name` | 字符串 | 卡池名称 |
| `pool.pool_type` | 字符串 | 池类型，例如复刻池为 `rerun` |
| `pool.version_num` | 字符串 | 池配置版本，例如 `"1"`；与角色记录中的数字 `poolVersion` 类型不同 |
| `pool.all` | 数组 | 池内可获得的物品，元素包含 `id`、`name` 和数字 `rarity`；武器元素还包含数字 `type` |
| `timezone` | 数字 | 时区偏移，例如 `8` |

角色池可包含 `up6_name`、`up6_image`、`up6_avatar`、`up6_item_name` 和 `rotate_list` 等展示字段。

武器池可包含关联角色池名 `link_char_pool_name`、`up6_name`、`up6_image`、`up6_banner`、`gift_weapon_name`、`gift_weapon_box_name`、`gift_weapon_reward_name` 和 `gift_content`。`gift_content[]` 元素包含 `name` 和数字 `type`。


## 3. 角色抽卡记录

### 3.1 发现角色池类型

#### 角色池元数据
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/char/meta?lang=zh-cn&token=<U8_TOKEN>&server_id=1`
- 响应：
```json
{
  "code": 0,
  "data": {
    "tabs": [
      {"key": "special", "label": "", "poolType": "E_CharacterGachaPoolType_Special"},
      {"key": "rerun", "label": "", "poolType": "E_CharacterGachaPoolType_Rerun"},
      {"key": "normal", "label": "", "poolType": "E_CharacterGachaPoolType_Standard"}
    ],
    "beginnerPullCount": 40
  },
  "msg": ""
}
```

`tabs[].poolType` 直接作为记录接口的 `pool_type` 使用；不要从 `key` 推断枚举，例如 `normal` 对应 `Standard`。`label` 可以为空。`beginnerPullCount` 是数字形式的新手池抽取计数，不是分页游标。`tabs` 不保证包含新手池；查询完整历史记录时，应主动查询 `Beginner`。

#### 特殊角色池列表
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
  - `E_CharacterGachaPoolType_Rerun`（复刻池）
  - `E_CharacterGachaPoolType_Standard`
  - `E_CharacterGachaPoolType_Beginner`
  - `E_CharacterGachaPoolType_Joint`（对应 `poolId` 以 `joint_` 开头的卡池）
- 说明：合并元数据 `tabs[].poolType`、特殊池列表推断的类型，以及始终查询的 `Special`、`Rerun`、`Standard`、`Beginner`，去重后逐类拉取。新池型优先采用元数据提供的枚举。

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
        "nameText": "安塔尔",
        "poolId": "rerun_chr_yvonne",
        "poolName": "绚丽异彩",
        "poolVersion": 1,
        "charId": "chr_0023_antal",
        "charName": "安塔尔",
        "rarity": 4,
        "isFree": false,
        "isNew": false,
        "gachaTs": "1790523643436",
        "seqId": "1025"
      }
    ],
    "hasMore": true
  }
}
```

角色抽取记录包含 `poolId`、`poolName`、`charId`、`charName`、`rarity`、`isFree`、`isNew`、`gachaTs` 与 `seqId`。复刻角色记录还可包含数字字段 `poolVersion`，例如 `1`。旧记录或其他类型未必包含该字段，客户端应允许缺省，并保留原始 JSON 的数字类型。

#### 附加奖励记录（`kind: "gift_*"`）
角色记录中可能夹带附加奖励，例如寻访情报书条目：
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

### 3.5 复刻池抽取计数
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/char/rerun-counts?lang=zh-cn&token=<U8_TOKEN>&server_id=1`
- 响应：
```json
{
  "code": 0,
  "data": [
    {
      "poolId": "rerun_chr_yvonne",
      "poolName": "绚丽异彩",
      "imageUrl": "https://web.hycdn.cn/upload/image/20260312/fa4853e8107217b54bce31d16c7d0064.png",
      "totalPullCount": 70,
      "online": true
    }
  ],
  "msg": ""
}
```

`totalPullCount` 为数字，`online` 为布尔值。该接口返回池级摘要，不含抽取明细、`seqId` 或 `hasMore`。复刻抽取明细通过 `/api/record/char?pool_type=E_CharacterGachaPoolType_Rerun` 查询；历史记录查询不应受池级计数或在线状态限制。

## 4. 武器抽卡记录

### 4.1 获取武器池列表
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/weapon/pool?lang=zh-cn&token=<U8_TOKEN>&server_id=1`
- 响应示例：
```json
{
  "code": 0,
  "data": [
    {
      "poolId": "weponbox_1_5_1",
      "poolName": "幽寒申领",
      "poolType": "normal",
      "online": true
    },
    {
      "poolId": "weponbox_1_4_2",
      "poolName": "明曜申领",
      "poolType": "normal",
      "online": true
    },
    {
      "poolId": "rerun_wpn_yvonne",
      "poolName": "点绘申领",
      "poolType": "rerun",
      "online": true
    },
    {
      "poolId": "weponbox_1_4_1",
      "poolName": "军列申领",
      "poolType": "normal",
      "online": false
    }
  ],
  "msg": ""
}
```

池元素包含 `poolId`、`poolName`、字符串 `poolType` 和布尔 `online`。`poolType` 的已知取值包括 `normal` 与 `rerun`；列表可包含 `online=false` 的历史池。查询完整历史记录时，应按每个 `poolId` 拉取，保留复刻池和已下线池。

### 4.2 拉取武器记录
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/weapon`
- 必填 Query：
  - `lang=zh-cn`
  - `pool_id=<POOL_ID>`（单池查询，支持普通池和复刻池）
  - `token=<U8_TOKEN>`
  - `server_id=1`
- 可选 Query（分页）：`seq_id=<LAST_SEQ_ID>`。

逐池查询使用 `pool_id`。复刻池还支持 `pool_ids` 传入单个复刻池 ID，但普通池使用该参数会返回 `code=40000`、`msg="Invalid pool_ids"`。多个 ID 的编码方式尚未确认。池配置接口 `/api/content` 也使用 `pool_id`。

### 4.3 响应字段
无记录时的响应示例：
```json
{
  "code": 0,
  "data": {
    "list": [],
    "hasMore": false
  },
  "msg": ""
}
```

`list=[]`、`hasMore=false` 表示没有可继续拉取的记录，应正常结束分页。

普通武器抽取条目示例：
```json
{
  "kind": "draw",
  "nameText": "寻路者道标",
  "poolId": "weponbox_1_0_1",
  "poolName": "熔铸申领",
  "poolType": "normal",
  "poolVersion": null,
  "weaponId": "wpn_lance_0003",
  "weaponName": "寻路者道标",
  "weaponType": "E_WeaponType_Lance",
  "rarity": 4,
  "isNew": false,
  "gachaTs": "1769565182199",
  "seqId": "60"
}
```

客户端应完整保留武器条目的未知字段，并兼容异构奖励。普通武器记录可包含字符串 `poolType`（例如 `normal`）与 `poolVersion: null`。`poolVersion` 为 `null` 或缺省时表示未提供版本值，应保留其原始状态，不应使用池配置的 `version_num` 填充记录字段。复刻武器非空条目的字段集合尚未确认。

### 4.4 分页规则
首次不传 `seq_id`；若 `hasMore=true`，在过滤前的原始 `list` 中使用最后一条的 `seqId` 作为下一页游标。空列表或 `hasMore=false` 时结束。

### 4.5 复刻武器池计数
- 方法：GET
- URL：`https://ef-webview.hypergryph.com/api/record/weapon/rerun-counts?lang=zh-cn&token=<U8_TOKEN>&server_id=1`
- 空列表响应示例：
```json
{
  "code": 0,
  "data": [],
  "msg": ""
}
```

`data` 可为空数组，非空元素的字段结构尚未确认，不应直接套用角色复刻计数的字段。武器池发现应使用 `/api/record/weapon/pool`；计数接口返回空数组不代表没有复刻池或历史记录。

---

# 额外说明

- 文档中的 `token`、`uid`、`cookie` 均为占位符，调用接口时需要替换为真实值。
- 携带 `If-None-Match` 的条件请求可能返回 HTTP `304`，客户端需使用已有缓存。需要直接读取完整响应体时，可省略该请求头；不要依赖 `304` 附带 JSON 响应体。
- 请求头中只保留了必要字段（`x-account-token`、`x-role-token`），其他如 `User-Agent`、`Origin` 等通常不是必须的。
