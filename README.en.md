[简体中文](README.md) | **English**

# Arknights Gacha Export

CLI tool written in Rust for exporting gacha records for **Arknights** and **Arknights: Endfield**.

80% of the docs and 100% of the code are AI-generated.

## Usage

Start the program and follow the prompts:

1. Update local gacha records
   - Select game (Arknights / Arknights: Endfield)
   - Select export mode (incremental / full)
   - Enter `<ACCOUNT_TOKEN>`
   - Data is written to `data/storage.json` and backed up to `data/backup/storage-<timestamp>.json`
   - Endfield discovers character pool types from metadata and always queries special, rerun, standard, and beginner pools; weapon queries include rerun and offline pools from the pool list. Raw records retain every field, including `kind` and `poolVersion`

2. Export local gacha records
   - Select game
   - Select UID (nickname shown)
   - Select export format (xlsx/csv, default xlsx)
   - Export to the `data` directory, file name format: `Game_UID_<timestamp>.csv` or `Game_UID_<timestamp>.xlsx`
   - Endfield exports include `kind`, `poolVersion`, and `rawJson`; absent pool versions are blank, and `rawJson` contains the complete original record

## Non-interactive Mode

Update local gacha records:

```bash
arknights-gacha-export update --game arknights --mode incremental --token <ACCOUNT_TOKEN>
arknights-gacha-export update --game endfield --mode full --token <ACCOUNT_TOKEN>
```

Export local gacha records:

```bash
arknights-gacha-export export --game arknights --uid <UID> --format xlsx --output-dir data
arknights-gacha-export export --game endfield --uid <UID> --format csv --output-dir data
```

Parameters:

- `update`: update local gacha records
- `export`: export local gacha records
- `--game`: `arknights` or `endfield`
- `--mode`: `incremental` or `full` (default `incremental`)
- `--token`: account token
- `--format`: `xlsx` or `csv` (default `xlsx`)
- `--output-dir`: export directory (default `data`)
- `--lang`: `zh` or `en` (auto-detected by default)

## How to Get the Account Token

First, sign in to your Hypergryph account in the browser:  
<https://user.hypergryph.com/userInfo>  
Then open the link below, copy the value inside `content` (without quotes), and paste it into the program:  
<https://web-api.hypergryph.com/account/info/hg>

## API Docs

The API docs for gacha records are included here for reference: [API.md](API.md)

## GitHub Actions

Push to `main` or open a PR to trigger builds. Pushing a tag (e.g. `v0.1.0`) will create a Release and upload the following targets:

- Windows: `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`
- Linux: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`
- Android: `x86_64-linux-android`, `aarch64-linux-android`

### Cross-compilation Notes

This project uses `reqwest` with `rustls-tls`, enabling Linux/Android builds without OpenSSL.

## Development Guide

### Common Commands

```bash
cargo fmt
cargo check
cargo clippy
cargo test
```

### Running

Interactive mode:

```bash
cargo run
```

Non-interactive examples:

```bash
cargo run -- update --game arknights --token <ACCOUNT_TOKEN>
cargo run -- export --game arknights --uid <UID> --format xlsx --output-dir data
```
