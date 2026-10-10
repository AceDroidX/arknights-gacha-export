# 详细实现计划

目标：实现《明日方舟》(Arknights)与《明日方舟：终末地》(Arknights: Endfield)抽卡记录导出 CLI，支持本地存储、增量更新与去重。

## 1. 目录与模块划分
- `src/main.rs`: 命令行交互与流程调度。
- `src/api/arknights.rs`: 明日方舟接口调用与分页逻辑。
- `src/api/endfield.rs`: 终末地接口调用与分页逻辑。
- `src/model.rs`: 统一的记录结构与存储结构定义。
- `src/storage.rs`: 本地存储读写、去重、合并与备份逻辑。

## 2. UX 与运行流程
1. 启动程序，提示选择操作：
   - 1. 更新本地抽卡记录
   - 2. 导出本地抽卡记录
2. 更新本地抽卡记录：
   - 选择游戏（明日方舟/明日方舟：终末地）。
   - 选择导出方式（增量/全量）。
   - 输入 `<ACCOUNT_TOKEN>`。
   - 根据选择调用对应接口拉取记录。
   - 合并去重并写入 `data/storage.json`，同时备份到 `data/backup/storage-时间戳.json`。
3. 导出本地抽卡记录：
   - 选择游戏。
   - 选择 UID（带 nickName 显示）。
   - 选择导出格式（xlsx/csv，默认 xlsx）。
   - 导出文件（文件名：`游戏名称_UID_时间戳.csv` 或 `游戏名称_UID_时间戳.xlsx`）。
4. 非交互式模式：
   - `update --game <arknights|endfield> --mode <incremental|full> --token <TOKEN>`
   - `export --game <arknights|endfield> --uid <UID> --format <xlsx|csv> --output-dir <DIR>`
   - `--lang <zh|en>` 可覆盖系统语言自动检测
5. 自动构建与发布：
   - GitHub Actions 构建 Windows/Linux/Android（x64/arm64）。
   - 打 tag 后自动发布 Release 并上传构建产物。

## 3. 明日方舟接口链路
1. `GET /user/info/v1/basic?token=<ACCOUNT_TOKEN>`：校验 token。
2. `POST /user/oauth2/v2/grant`：换取 `OAUTH_TOKEN`。
3. `GET /account/binding/v1/binding_list?token=<OAUTH_TOKEN>&appCode=arknights`：获取 UID。
4. `POST /account/binding/v1/u8_token_by_uid`：换取 `U8_TOKEN`。
5. `POST /user/api/role/login`：角色登录（可选，用于模拟网页流程）。
6. `GET /user/api/inquiry/gacha/cate?uid=<UID>`：获取抽卡类别。
7. `GET /user/api/inquiry/gacha/history`：按类别分页拉取。

## 4. 明日方舟分页与游标
- 首次请求只传 `uid`、`category`、`size`。
- 若 `hasMore=true`，取当前页最后一条记录的 `pos` 与 `gachaTs` 作为下一页参数。
- `pos` 表示同批次抽取内索引，需与 `gachaTs` 组合使用。

## 5. 终末地接口链路
- 使用账号 token 走与明日方舟相同的授权链路：
  - `POST /user/oauth2/v2/grant`：换取 `OAUTH_TOKEN`。
  - `GET /account/binding/v1/binding_list?token=<OAUTH_TOKEN>`：获取终末地 UID。
  - `POST /account/binding/v1/u8_token_by_uid`：换取 `U8_TOKEN`。
- 日志里的 WebView `u8_token` 作为备用来源。
- 角色池：
  - `GET /api/record/char/pool?lang=zh-cn&token=<U8_TOKEN>&server_id=1` 仅用于发现当前开放的特殊角色池；当前未开放时成功响应为 `data: []`，不能将其视为没有角色记录。
  - `GET /api/record/char/meta?lang=zh-cn&token=<U8_TOKEN>&server_id=1` 获取 `tabs`，直接使用 `tabs[].poolType` 发现角色池类型，不能由界面 `key` 推断（`normal` 对应 `Standard`）。
  - 将元数据中的池型、特殊池列表由 `poolId` 推断的额外类型（如 `joint_1_2_2` → `E_CharacterGachaPoolType_Joint`）与始终查询的 `Special`、`Rerun`、`Standard`、`Beginner` 合并去重；元数据未展示的新手池和复刻池仍可查询历史记录。
  - 复刻池记录已确认包含数字字段 `poolVersion`，透明 JSON 结构直接保留该字段；导出中缺少版本的旧记录留空。
  - `/api/record/char/rerun-counts` 返回 `poolId`、`poolName`、`imageUrl`、数字 `totalPullCount` 与布尔 `online`，仅为池级摘要；`/api/content` 返回池配置（`version_num` 为字符串），二者目前仅在 API 文档整理，不写入抽取明细。
  - `GET /api/record/char?lang=zh-cn&pool_type=<POOL_TYPE>&token=<U8_TOKEN>&server_id=1` 的 `list` 为混合条目：`kind=draw` 含完整角色字段，`kind=gift_*` 是没有 `charId` 等字段的附加奖励。应按 `kind` 使用对应的数据模型，并完整保存每条原始记录及其字段。
  - `hasMore=true` 时必须在过滤前的原始列表中取最后一条 `seqId` 作为 `seq_id`。
- 武器池：
  - `GET /api/record/weapon/pool?lang=zh-cn&token=<U8_TOKEN>&server_id=1` 获取池列表；最新池元素包含 `poolType`（`normal`/`rerun`）及布尔 `online`，按 `poolId` 查询所有返回的池，包括复刻池和 `online=false` 的历史池。
  - 对每个池调用 `GET /api/record/weapon?lang=zh-cn&pool_id=<POOL_ID>&token=<U8_TOKEN>&server_id=1`；单数参数 `pool_id` 兼容普通池和复刻池。`pool_ids` 支持单个复刻池 ID，但普通池使用该参数会返回 `40000: Invalid pool_ids`。最新复刻记录样本为 `list=[]`、`hasMore=false`，应正常结束；普通武器非空记录含 `kind=draw`、`nameText`、字符串 `poolType` 和可为 null 的 `poolVersion`，所有记录继续完整保存原始字段。
  - `/api/record/weapon/rerun-counts` 本次仅返回 `data=[]`，非空元素结构尚未确认，不用于池发现或明细存储。
  - 翻页时在原始列表中使用最后一条 `seqId` 作为 `seq_id`。

## 6. 数据模型设计
### 6.1 存储文件结构（data/storage.json）
```json
{
  "version": "1.0",
  "gacha": {
    "arknights": {
      "<UID>": {
        "lastUpdated": "2024-06-01T12:00:00Z",
        "nickName": "<NICKNAME>",
        "char": [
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
        ]
      }
    },
    "endfield": {
      "<UID>": {
        "lastUpdated": "2024-06-01T12:00:00Z",
        "nickName": "<NICKNAME>",
        "char": [
          {
            "poolId": "special_1_0_3",
            "poolName": "轻飘飘的信使",
            "kind": "draw",
            "nameText": "大潘",
            "charId": "chr_0018_dapan",
            "charName": "大潘",
            "rarity": 5,
            "isFree": false,
            "isNew": false,
            "gachaTs": "1770439342803",
            "seqId": "212"
          },
          {
            "poolId": "special_1_4_2",
            "poolName": "晨星于此闪耀",
            "kind": "gift_intel_book",
            "nameText": "寻访情报书",
            "gachaTs": "<GACHA_TS>",
            "seqId": "<SEQ_ID>"
          }
        ],
        "weapon": [
          {
            "poolId": "weponbox_1_0_1",
            "poolName": "熔铸申领",
            "kind": "draw",
            "nameText": "寻路者道标",
            "weaponId": "wpn_lance_0003",
            "weaponName": "寻路者道标",
            "weaponType": "E_WeaponType_Lance",
            "rarity": 4,
            "isNew": false,
            "gachaTs": "1769565182199",
            "seqId": "60"
          }
        ]
      }
    }
  }
}
```

### 6.2 记录字段说明
- `version`：结构版本号。
- `gacha.arknights.<UID>`：按 UID 分组的明日方舟数据。
- `gacha.arknights.<UID>.lastUpdated`：该 UID 的最后更新时间。
- `gacha.arknights.<UID>.nickName`：该 UID 对应的昵称。
- `gacha.arknights.<UID>.char[]`：该 UID 的明日方舟记录数组。
- `gacha.endfield.<UID>`：按 UID 分组的终末地数据。
- `gacha.endfield.<UID>.lastUpdated`：该 UID 的最后更新时间。
- `gacha.endfield.<UID>.nickName`：该 UID 对应的昵称。
- `gacha.endfield.<UID>.char[]`：该 UID 的终末地角色池原始记录数组，按 `kind` 包含角色抽取与附加奖励等异构条目。
- `gacha.endfield.<UID>.weapon[]`：该 UID 的终末地武器池原始记录数组。
- 终末地记录在 Rust 中使用透明 JSON 对象承载，序列化回 `storage.json` 时完整保留接口字段及其 JSON 值；不为 `draw`、`gift_*` 等类型强制定义相同字段集合。
- 读取旧版本地记录时，缺少 `kind` 的条目按历史语义视为 `draw`，无需迁移即可继续增量更新与导出。
- 终末地 CSV/XLSX 同时提供标准化展示列、可缺省的 `poolVersion` 列与 `rawJson` 列；后者保留该条记录的完整原始 JSON，包括版本字段的数字类型。

### 6.3 去重策略（不写入文件）
- 明日方舟：`poolId + charId + gachaTs + pos`
- 终末地角色/武器：`poolId + kind + (charId | weaponId | nameText) + gachaTs + seqId`。

## 7. 本地存储与增量策略
- 读取 `data/storage.json`（不存在则创建）。
- 增量流程：
  1. 从接口拉取最新页开始。
  2. 每页记录逐条检查是否已存在。
  3. 可在出现“连续已存在记录达到阈值”时提前停止，或翻页到 `hasMore=false` 确保无遗漏。
  4. 合并新记录并更新 `last_updated`。

## 8. 错误处理与提示
- 网络失败、token 无效、接口返回非 0 状态码：输出明确提示并退出。
- 输出统计信息：本次新增条数、累计条数、导出路径。

## 9. 预计依赖
- `reqwest`：HTTP 客户端。
- `serde`/`serde_json`：序列化。
- `tokio`：异步运行时。
- `clap`（可选）：命令行参数支持（如后续加入无交互模式）。

## 10. 可选增强
- 支持多 UID 选择（明日方舟账号绑定多角色时）。
- 支持输出为 CSV。
- 支持设置 `size` 与并发控制。
