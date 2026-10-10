**简体中文** | [English](README.en.md) 

# 明日方舟抽卡记录导出

Rust 编写的命令行工具，用于导出《明日方舟》与《明日方舟：终末地》的抽卡记录(寻访记录)

80% 的文档和 100% 的代码由 AI 生成

## 使用方式

启动后按提示输入并用回车键确认：

1. 更新本地抽卡记录
   - 选择游戏（明日方舟/明日方舟：终末地）
   - 选择导出方式（增量/全量）
   - 输入 `<ACCOUNT_TOKEN>`
   - 数据写入 `data/storage.json`，同时备份到 `data/backup/storage-时间戳.json`
   - 终末地通过角色池元数据发现池型，并始终查询限定、复刻、常驻和新手池；武器按池列表逐池查询，包含复刻池及已下线池；完整保存不同 `kind` 的原始记录及 `poolVersion` 等字段

2. 导出本地抽卡记录
   - 选择游戏
   - 选择 UID（显示昵称）
   - 选择导出格式（xlsx/csv，默认 xlsx）
   - 导出到 data 目录，文件名格式：`游戏名称_UID_时间戳.csv` 或 `游戏名称_UID_时间戳.xlsx`
   - 终末地导出包含 `kind`、`poolVersion` 和 `rawJson` 列；旧记录缺少池版本时留空，`rawJson` 保留完整原始 JSON

## 非交互式模式

更新本地抽卡记录：

```bash
arknights-gacha-export update --game arknights --mode incremental --token <ACCOUNT_TOKEN>
arknights-gacha-export update --game endfield --mode full --token <ACCOUNT_TOKEN>
```

导出本地抽卡记录：

```bash
arknights-gacha-export export --game arknights --uid <UID> --format xlsx --output-dir data
arknights-gacha-export export --game endfield --uid <UID> --format csv --output-dir data
```

参数说明：

- `update`：更新本地抽卡记录
- `export`：导出本地抽卡记录
- `--game`：`arknights` 或 `endfield`
- `--mode`：`incremental` 或 `full`（默认 `incremental`）
- `--token`：账号 token
- `--format`：`xlsx` 或 `csv`（默认 `xlsx`）
- `--output-dir`：导出目录（默认 `data`）
- `--lang`：`zh` 或 `en`（默认自动检测）

## 账号 token 获取方法

首先在浏览器登录鹰角网络账号：  
<https://user.hypergryph.com/userInfo>  
然后打开以下链接复制 content 里的内容（不含引号）并粘贴进程序中：  
<https://web-api.hypergryph.com/account/info/hg>

## API 文档

附赠整理好了的抽卡记录接口 API 文档，可供其他开发者参考使用：[API.md](API.md)

## GitHub Actions

推送到 `main` 或提交 PR 会自动构建；打 tag（如 `v0.1.0`）会自动发布 Release，并上传以下目标的二进制：

- Windows: `x86_64-pc-windows-msvc`、`aarch64-pc-windows-msvc`
- Linux: `x86_64-unknown-linux-gnu`、`aarch64-unknown-linux-gnu`
- Android: `x86_64-linux-android`、`aarch64-linux-android`

## 开发指引

### 常用命令

```bash
cargo fmt
cargo check
cargo clippy
cargo test
```

### 运行

交互式模式：

```bash
cargo run
```

非交互式示例：

```bash
cargo run -- update --game arknights --token <ACCOUNT_TOKEN>
cargo run -- export --game arknights --uid <UID> --format xlsx --output-dir data
```
