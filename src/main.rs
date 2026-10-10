mod api;
mod i18n;
mod model;
mod storage;

use anyhow::{Context, Result, anyhow};
use api::{arknights, endfield};
use clap::{Parser, Subcommand, ValueEnum};
use i18n::{I18n, Lang};
use model::{ArknightsRecord, EndfieldCharRecord, EndfieldWeaponRecord};
use rust_xlsxwriter::{Format, Workbook};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameChoice {
    Arknights,
    Endfield,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportMode {
    Incremental,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActionChoice {
    Update,
    Export,
}

#[derive(Parser, Debug)]
#[command(
    name = "arknights-gacha-export",
    version,
    about = "明日方舟抽卡记录导出"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    #[arg(long, value_enum)]
    lang: Option<LangArg>,
    #[arg(long, default_value_t = false)]
    debug: bool,
    #[arg(long, default_value_t = false)]
    dry_run: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Update {
        #[arg(long, value_enum)]
        game: GameArg,
        #[arg(long, value_enum, default_value = "incremental")]
        mode: ModeArg,
        #[arg(long)]
        token: String,
    },
    Export {
        #[arg(long, value_enum)]
        game: GameArg,
        #[arg(long)]
        uid: String,
        #[arg(long, value_enum, default_value = "xlsx")]
        format: FormatArg,
        #[arg(long, default_value = "data")]
        output_dir: String,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum GameArg {
    Arknights,
    Endfield,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ModeArg {
    Incremental,
    Full,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum FormatArg {
    Xlsx,
    Csv,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LangArg {
    Zh,
    En,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let lang = cli.lang.map(|value| match value {
        LangArg::Zh => Lang::Zh,
        LangArg::En => Lang::En,
    });
    let i18n = I18n::new(lang);
    println!("{}", i18n.title());

    let client = reqwest::Client::builder()
        .user_agent("arknights-gacha-export/0.1")
        .cookie_store(true)
        .build()
        .context(i18n.err_init_http())?;

    let mut storage_data = storage::load_storage()?;

    match cli.command {
        Some(Commands::Update { game, mode, token }) => {
            let game = match game {
                GameArg::Arknights => GameChoice::Arknights,
                GameArg::Endfield => GameChoice::Endfield,
            };
            let mode = match mode {
                ModeArg::Incremental => ExportMode::Incremental,
                ModeArg::Full => ExportMode::Full,
            };
            run_update(
                &client,
                &mut storage_data,
                game,
                mode,
                &token,
                &i18n,
                cli.debug,
                cli.dry_run,
            )
            .await?;
        }
        Some(Commands::Export {
            game,
            uid,
            format,
            output_dir,
        }) => {
            let game = match game {
                GameArg::Arknights => GameChoice::Arknights,
                GameArg::Endfield => GameChoice::Endfield,
            };
            let format = match format {
                FormatArg::Xlsx => ExportFormat::Xlsx,
                FormatArg::Csv => ExportFormat::Csv,
            };
            run_export(
                &storage_data,
                game,
                &uid,
                format,
                &output_dir,
                &i18n,
                cli.dry_run,
            )?;
        }
        None => {
            let action = prompt_action_choice(&i18n)?;
            match action {
                ActionChoice::Update => {
                    let game = prompt_game_choice(&i18n)?;
                    let mode = prompt_export_mode(&i18n)?;
                    println!("{}", i18n.account_token_intro_1());
                    println!("https://user.hypergryph.com/userInfo");
                    println!("{}", i18n.account_token_intro_2());
                    println!("https://web-api.hypergryph.com/account/info/hg");
                    let account_token = prompt_input(i18n.account_token_prompt(), &i18n)?;
                    run_update(
                        &client,
                        &mut storage_data,
                        game,
                        mode,
                        &account_token,
                        &i18n,
                        cli.debug,
                        cli.dry_run,
                    )
                    .await?;
                }
                ActionChoice::Export => {
                    let game = prompt_game_choice(&i18n)?;
                    match game {
                        GameChoice::Arknights => {
                            let users = storage::list_arknights_users(&storage_data);
                            if users.is_empty() {
                                return Err(anyhow!(i18n.err_no_local_arknights()));
                            }
                            let (uid, nick_name) = prompt_user_choice(&users, &i18n)?;
                            let format = prompt_export_format(&i18n)?;
                            export_arknights(
                                &storage_data,
                                &uid,
                                nick_name.as_deref(),
                                format,
                                "data",
                                &i18n,
                                cli.dry_run,
                            )?;
                        }
                        GameChoice::Endfield => {
                            let users = storage::list_endfield_users(&storage_data);
                            if users.is_empty() {
                                return Err(anyhow!(i18n.err_no_local_endfield()));
                            }
                            let (uid, nick_name) = prompt_user_choice(&users, &i18n)?;
                            let format = prompt_export_format(&i18n)?;
                            export_endfield(
                                &storage_data,
                                &uid,
                                nick_name.as_deref(),
                                format,
                                "data",
                                &i18n,
                                cli.dry_run,
                            )?;
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn prompt_game_choice(i18n: &I18n) -> Result<GameChoice> {
    println!("{}", i18n.select_game());
    println!("{}", i18n.game_arknights());
    println!("{}", i18n.game_endfield());
    let input = prompt_input(i18n.prompt_index(), i18n)?;
    match input.trim() {
        "1" => Ok(GameChoice::Arknights),
        "2" => Ok(GameChoice::Endfield),
        _ => Err(anyhow!(i18n.err_invalid_choice())),
    }
}

fn prompt_export_mode(i18n: &I18n) -> Result<ExportMode> {
    println!("{}", i18n.select_export_mode());
    println!("{}", i18n.export_mode_incremental_default());
    println!("{}", i18n.export_mode_full());
    print!("{}", i18n.prompt_index_default());
    io::stdout().flush().context(i18n.err_flush_stdout())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .context(i18n.err_read_input())?;
    match input.trim() {
        "" | "1" => Ok(ExportMode::Incremental),
        "2" => Ok(ExportMode::Full),
        _ => Err(anyhow!(i18n.err_invalid_choice())),
    }
}

fn prompt_action_choice(i18n: &I18n) -> Result<ActionChoice> {
    println!("{}", i18n.select_action());
    println!("{}", i18n.action_update());
    println!("{}", i18n.action_export());
    let input = prompt_input(i18n.prompt_index(), i18n)?;
    match input.trim() {
        "1" => Ok(ActionChoice::Update),
        "2" => Ok(ActionChoice::Export),
        _ => Err(anyhow!(i18n.err_invalid_choice())),
    }
}

fn prompt_user_choice(
    users: &[(String, Option<String>)],
    i18n: &I18n,
) -> Result<(String, Option<String>)> {
    println!("{}", i18n.select_uid());
    for (index, (uid, nick)) in users.iter().enumerate() {
        match nick {
            Some(name) if !name.trim().is_empty() => {
                println!("{}. {} ({})", index + 1, uid, name)
            }
            _ => println!("{}. {}", index + 1, uid),
        }
    }
    let input = prompt_input(i18n.prompt_index(), i18n)?;
    let index: usize = input.trim().parse().context(i18n.err_read_number())?;
    if index == 0 || index > users.len() {
        return Err(anyhow!(i18n.err_invalid_index()));
    }
    Ok(users[index - 1].clone())
}

fn prompt_export_format(i18n: &I18n) -> Result<ExportFormat> {
    println!("{}", i18n.select_export_format());
    println!("{}", i18n.export_format_xlsx_default());
    println!("{}", i18n.export_format_csv());
    print!("{}", i18n.prompt_index_default());
    io::stdout().flush().context(i18n.err_flush_stdout())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .context(i18n.err_read_input())?;
    let trimmed = input.trim();
    match trimmed {
        "" | "1" => Ok(ExportFormat::Xlsx),
        "2" => Ok(ExportFormat::Csv),
        _ => Err(anyhow!(i18n.err_invalid_choice())),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportFormat {
    Xlsx,
    Csv,
}

fn export_arknights(
    storage_data: &model::Storage,
    uid: &str,
    nick_name: Option<&str>,
    format: ExportFormat,
    output_dir: &str,
    i18n: &I18n,
    dry_run: bool,
) -> Result<()> {
    let user = storage_data
        .gacha
        .arknights
        .get(uid)
        .ok_or_else(|| anyhow!("未找到对应 UID 数据"))?;
    let mut records = user.char.clone();
    records.sort_by(|a, b| compare_arknights_record(b, a));
    match format {
        ExportFormat::Csv => {
            let path = build_export_path("明日方舟", uid, "csv", output_dir, i18n, dry_run)?;
            if dry_run {
                println!("[DRY RUN] 将写入: {}", path);
            } else {
                let mut content = String::from(
                    "uid,nickName,poolId,poolName,charId,charName,rarity,isNew,gachaTs,pos\n",
                );
                for record in &records {
                    let row = format!(
                        "{},{},{},{},{},{},{},{},{},{}\n",
                        escape_csv(uid),
                        escape_csv(nick_name.unwrap_or("")),
                        escape_csv(&record.pool_id),
                        escape_csv(&record.pool_name),
                        escape_csv(&record.char_id),
                        escape_csv(&record.char_name),
                        record.rarity,
                        record.is_new,
                        escape_csv(&record.gacha_ts),
                        record.pos
                    );
                    content.push_str(&row);
                }
                fs::write(&path, content).context(i18n.err_write_csv())?;
                println!("{}", i18n.exported_csv(&path));
            }
        }
        ExportFormat::Xlsx => {
            let path = build_export_path("明日方舟", uid, "xlsx", output_dir, i18n, dry_run)?;
            if dry_run {
                println!("[DRY RUN] 将写入: {}", path);
            } else {
                export_arknights_xlsx(&path, uid, nick_name, &records, i18n)?;
                println!("{}", i18n.exported_xlsx(&path));
            }
        }
    }
    Ok(())
}

fn export_endfield(
    storage_data: &model::Storage,
    uid: &str,
    nick_name: Option<&str>,
    format: ExportFormat,
    output_dir: &str,
    i18n: &I18n,
    dry_run: bool,
) -> Result<()> {
    let user = storage_data
        .gacha
        .endfield
        .get(uid)
        .ok_or_else(|| anyhow!("未找到对应 UID 数据"))?;
    let mut rows = build_endfield_rows(user);
    rows.sort_by(|a, b| compare_endfield_row(b, a));
    match format {
        ExportFormat::Csv => {
            let path = build_export_path("终末地", uid, "csv", output_dir, i18n, dry_run)?;
            if dry_run {
                println!("[DRY RUN] 将写入: {}", path);
            } else {
                let mut content = String::from(
                    "uid,nickName,type,kind,poolId,poolName,itemId,itemName,itemType,rarity,isNew,isFree,gachaTs,seqId,poolVersion,rawJson\n",
                );
                for record in &rows {
                    let rarity = record
                        .rarity
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    let is_new = record
                        .is_new
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    let is_free = record
                        .is_free
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    let row = format!(
                        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                        escape_csv(uid),
                        escape_csv(nick_name.unwrap_or("")),
                        escape_csv(record.record_type),
                        escape_csv(&record.kind),
                        escape_csv(&record.pool_id),
                        escape_csv(&record.pool_name),
                        escape_csv(&record.item_id),
                        escape_csv(&record.item_name),
                        escape_csv(&record.item_type),
                        escape_csv(&rarity),
                        escape_csv(&is_new),
                        escape_csv(&is_free),
                        escape_csv(&record.gacha_ts),
                        escape_csv(&record.seq_id),
                        escape_csv(&record.pool_version),
                        escape_csv(&record.raw_json)
                    );
                    content.push_str(&row);
                }
                fs::write(&path, content).context(i18n.err_write_csv())?;
                println!("{}", i18n.exported_csv(&path));
            }
        }
        ExportFormat::Xlsx => {
            let path = build_export_path("终末地", uid, "xlsx", output_dir, i18n, dry_run)?;
            if dry_run {
                println!("[DRY RUN] 将写入: {}", path);
            } else {
                export_endfield_xlsx(&path, uid, nick_name, &rows, i18n)?;
                println!("{}", i18n.exported_xlsx(&path));
            }
        }
    }
    Ok(())
}

fn escape_csv(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        let escaped = value.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        value.to_string()
    }
}

fn build_export_path(
    game_name: &str,
    uid: &str,
    ext: &str,
    output_dir: &str,
    i18n: &I18n,
    dry_run: bool,
) -> Result<String> {
    let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S").to_string();
    let filename = format!("{}_{}_{}.{}", game_name, uid, timestamp, ext);
    if !dry_run {
        fs::create_dir_all(output_dir).context(i18n.err_create_export_dir())?;
    }
    Ok(format!("{}/{}", output_dir.trim_end_matches('/'), filename))
}

#[allow(clippy::too_many_arguments)]
async fn run_update(
    client: &reqwest::Client,
    storage_data: &mut model::Storage,
    game: GameChoice,
    mode: ExportMode,
    account_token: &str,
    i18n: &I18n,
    debug: bool,
    dry_run: bool,
) -> Result<()> {
    match game {
        GameChoice::Arknights => {
            println!("{}", i18n.start_arknights());
            let auth = arknights::authenticate(client, account_token, debug).await?;
            let categories =
                arknights::fetch_categories(client, account_token, &auth.u8_token, &auth.uid)
                    .await?;
            let mut all_records: Vec<ArknightsRecord> = Vec::new();

            let existing_keys: Option<HashSet<String>> = if mode == ExportMode::Incremental {
                storage_data
                    .gacha
                    .arknights
                    .get(&auth.uid)
                    .map(|user| user.char.iter().map(|record| record.key()).collect())
            } else {
                None
            };
            let stop_on_existing = mode == ExportMode::Incremental;

            for category in categories {
                println!("{}", i18n.pulling_pool(&category.name, &category.id));
                let records = arknights::fetch_history(
                    client,
                    arknights::HistoryParams {
                        account_token,
                        role_token: &auth.u8_token,
                        uid: &auth.uid,
                        category: &category.id,
                        page_size: 10,
                        existing_keys: existing_keys.as_ref(),
                        stop_on_existing,
                    },
                )
                .await?;
                all_records.extend(records);
            }

            if mode == ExportMode::Full {
                storage_data.gacha.arknights.remove(&auth.uid);
            }

            let added = storage::merge_arknights_records(
                storage_data,
                &auth.uid,
                auth.nick_name.clone(),
                all_records,
            );
            if dry_run {
                println!("[DRY RUN] 跳过写入 storage.json");
            } else {
                storage::save_storage(storage_data)?;
                println!("{}", i18n.saved_storage("data/storage.json"));
            }
            let summary = storage::storage_summary(storage_data, &auth.uid, "arknights");
            let total = summary
                .get("total")
                .and_then(|value| value.as_u64())
                .unwrap_or(0);
            println!("{}", i18n.update_done_arknights(added, total));
        }
        GameChoice::Endfield => {
            println!("{}", i18n.start_endfield());
            let auth = endfield::authenticate(client, account_token, debug).await?;
            let (existing_char_keys, existing_weapon_keys) = if mode == ExportMode::Incremental {
                let char_keys: Option<HashSet<String>> = storage_data
                    .gacha
                    .endfield
                    .get(&auth.uid)
                    .map(|user| user.char.iter().map(|record| record.key()).collect());
                let weapon_keys: Option<HashSet<String>> = storage_data
                    .gacha
                    .endfield
                    .get(&auth.uid)
                    .map(|user| user.weapon.iter().map(|record| record.key()).collect());
                (char_keys, weapon_keys)
            } else {
                (None, None)
            };
            let stop_on_existing = mode == ExportMode::Incremental;

            let pool_types = endfield::fetch_char_pool_types(client, &auth.u8_token).await?;
            let mut char_records: Vec<EndfieldCharRecord> = Vec::new();
            for pool_type in pool_types {
                println!("{}", i18n.pulling_char_pool_type(&pool_type));
                let records = endfield::fetch_char_records(
                    client,
                    &auth.u8_token,
                    &pool_type,
                    existing_char_keys.as_ref(),
                    stop_on_existing,
                )
                .await?;
                char_records.extend(records);
            }

            let pool_map = endfield::fetch_weapon_pools(client, &auth.u8_token).await?;
            let mut weapon_records: Vec<EndfieldWeaponRecord> = Vec::new();
            for (pool_id, pool_name) in pool_map {
                println!("{}", i18n.pulling_weapon_pool(&pool_name, &pool_id));
                let records = endfield::fetch_weapon_records(
                    client,
                    &auth.u8_token,
                    &pool_id,
                    existing_weapon_keys.as_ref(),
                    stop_on_existing,
                )
                .await?;
                weapon_records.extend(records);
            }

            if mode == ExportMode::Full {
                storage_data.gacha.endfield.remove(&auth.uid);
            }

            let added_char = storage::merge_endfield_char_records(
                storage_data,
                &auth.uid,
                auth.nick_name.clone(),
                char_records,
            );
            let added_weapon = storage::merge_endfield_weapon_records(
                storage_data,
                &auth.uid,
                auth.nick_name.clone(),
                weapon_records,
            );
            if dry_run {
                println!("[DRY RUN] 跳过写入 storage.json");
            } else {
                storage::save_storage(storage_data)?;
                println!("{}", i18n.saved_storage("data/storage.json"));
            }
            let summary = storage::storage_summary(storage_data, &auth.uid, "endfield");
            let total_char = summary
                .get("char_total")
                .and_then(|value| value.as_u64())
                .unwrap_or(0);
            let total_weapon = summary
                .get("weapon_total")
                .and_then(|value| value.as_u64())
                .unwrap_or(0);
            println!(
                "{}",
                i18n.update_done_endfield(added_char, added_weapon, total_char, total_weapon)
            );
        }
    }
    Ok(())
}

fn run_export(
    storage_data: &model::Storage,
    game: GameChoice,
    uid: &str,
    format: ExportFormat,
    output_dir: &str,
    i18n: &I18n,
    dry_run: bool,
) -> Result<()> {
    match game {
        GameChoice::Arknights => {
            let users = storage::list_arknights_users(storage_data);
            let nick_name = users
                .iter()
                .find(|(stored_uid, _)| stored_uid == uid)
                .and_then(|(_, name)| name.as_deref());
            export_arknights(
                storage_data,
                uid,
                nick_name,
                format,
                output_dir,
                i18n,
                dry_run,
            )?;
        }
        GameChoice::Endfield => {
            let users = storage::list_endfield_users(storage_data);
            let nick_name = users
                .iter()
                .find(|(stored_uid, _)| stored_uid == uid)
                .and_then(|(_, name)| name.as_deref());
            export_endfield(
                storage_data,
                uid,
                nick_name,
                format,
                output_dir,
                i18n,
                dry_run,
            )?;
        }
    }
    Ok(())
}

fn compare_arknights_record(a: &ArknightsRecord, b: &ArknightsRecord) -> Ordering {
    let ts_cmp = compare_ts(&a.gacha_ts, &b.gacha_ts);
    if ts_cmp != Ordering::Equal {
        return ts_cmp;
    }
    a.pos.cmp(&b.pos)
}

fn compare_endfield_row(a: &EndfieldExportRow, b: &EndfieldExportRow) -> Ordering {
    let ts_cmp = compare_ts(&a.gacha_ts, &b.gacha_ts);
    if ts_cmp != Ordering::Equal {
        return ts_cmp;
    }
    compare_seq_id(&a.seq_id, &b.seq_id)
}

fn compare_ts(a: &str, b: &str) -> Ordering {
    match (a.parse::<i64>(), b.parse::<i64>()) {
        (Ok(a_ts), Ok(b_ts)) => a_ts.cmp(&b_ts),
        _ => a.cmp(b),
    }
}

fn compare_seq_id(a: &str, b: &str) -> Ordering {
    match (a.parse::<i64>(), b.parse::<i64>()) {
        (Ok(a_id), Ok(b_id)) => a_id.cmp(&b_id),
        _ => a.cmp(b),
    }
}

fn export_arknights_xlsx(
    path: &str,
    uid: &str,
    nick_name: Option<&str>,
    records: &[ArknightsRecord],
    i18n: &I18n,
) -> Result<()> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

    worksheet.write(0, 0, "uid")?;
    worksheet.write(0, 1, "nickName")?;
    worksheet.write(0, 2, "poolId")?;
    worksheet.write(0, 3, "poolName")?;
    worksheet.write(0, 4, "charId")?;
    worksheet.write(0, 5, "charName")?;
    worksheet.write(0, 6, "rarity")?;
    worksheet.write(0, 7, "isNew")?;
    worksheet.write(0, 8, "gachaTs")?;
    worksheet.write(0, 9, "pos")?;

    let format_none = Format::new();
    let format_four = Format::new().set_background_color("#ffbb03");
    let format_five = Format::new().set_background_color("#fe5a00");

    for (index, record) in records.iter().enumerate() {
        let row = (index + 1) as u32;
        let format = match record.rarity {
            5 => &format_five,
            4 => &format_four,
            _ => &format_none,
        };
        worksheet.write_with_format(row, 0, uid, format)?;
        worksheet.write_with_format(row, 1, nick_name.unwrap_or(""), format)?;
        worksheet.write_with_format(row, 2, record.pool_id.as_str(), format)?;
        worksheet.write_with_format(row, 3, record.pool_name.as_str(), format)?;
        worksheet.write_with_format(row, 4, record.char_id.as_str(), format)?;
        worksheet.write_with_format(row, 5, record.char_name.as_str(), format)?;
        worksheet.write_with_format(row, 6, record.rarity, format)?;
        worksheet.write_with_format(row, 7, record.is_new, format)?;
        worksheet.write_with_format(row, 8, record.gacha_ts.as_str(), format)?;
        worksheet.write_with_format(row, 9, record.pos, format)?;
    }

    workbook.save(path).context(i18n.err_write_xlsx())?;
    Ok(())
}

fn export_endfield_xlsx(
    path: &str,
    uid: &str,
    nick_name: Option<&str>,
    rows: &[EndfieldExportRow],
    i18n: &I18n,
) -> Result<()> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

    worksheet.write(0, 0, "uid")?;
    worksheet.write(0, 1, "nickName")?;
    worksheet.write(0, 2, "type")?;
    worksheet.write(0, 3, "kind")?;
    worksheet.write(0, 4, "poolId")?;
    worksheet.write(0, 5, "poolName")?;
    worksheet.write(0, 6, "itemId")?;
    worksheet.write(0, 7, "itemName")?;
    worksheet.write(0, 8, "itemType")?;
    worksheet.write(0, 9, "rarity")?;
    worksheet.write(0, 10, "isNew")?;
    worksheet.write(0, 11, "isFree")?;
    worksheet.write(0, 12, "gachaTs")?;
    worksheet.write(0, 13, "seqId")?;
    worksheet.write(0, 14, "poolVersion")?;
    worksheet.write(0, 15, "rawJson")?;

    let format_none = Format::new();
    let format_five = Format::new().set_background_color("#ffbb03");
    let format_six = Format::new().set_background_color("#fe5a00");

    for (index, record) in rows.iter().enumerate() {
        let row = (index + 1) as u32;
        let format = match record.rarity {
            Some(6) => &format_six,
            Some(5) => &format_five,
            _ => &format_none,
        };
        worksheet.write_with_format(row, 0, uid, format)?;
        worksheet.write_with_format(row, 1, nick_name.unwrap_or(""), format)?;
        worksheet.write_with_format(row, 2, record.record_type, format)?;
        worksheet.write_with_format(row, 3, record.kind.as_str(), format)?;
        worksheet.write_with_format(row, 4, record.pool_id.as_str(), format)?;
        worksheet.write_with_format(row, 5, record.pool_name.as_str(), format)?;
        worksheet.write_with_format(row, 6, record.item_id.as_str(), format)?;
        worksheet.write_with_format(row, 7, record.item_name.as_str(), format)?;
        worksheet.write_with_format(row, 8, record.item_type.as_str(), format)?;
        match record.rarity {
            Some(value) => worksheet.write_with_format(row, 9, value, format)?,
            None => worksheet.write_with_format(row, 9, "", format)?,
        };
        match record.is_new {
            Some(value) => worksheet.write_with_format(row, 10, value, format)?,
            None => worksheet.write_with_format(row, 10, "", format)?,
        };
        match record.is_free {
            Some(value) => worksheet.write_with_format(row, 11, value, format)?,
            None => worksheet.write_with_format(row, 11, "", format)?,
        };
        worksheet.write_with_format(row, 12, record.gacha_ts.as_str(), format)?;
        worksheet.write_with_format(row, 13, record.seq_id.as_str(), format)?;
        worksheet.write_with_format(row, 14, record.pool_version.as_str(), format)?;
        worksheet.write_with_format(row, 15, record.raw_json.as_str(), format)?;
    }

    workbook.save(path).context(i18n.err_write_xlsx())?;
    Ok(())
}

struct EndfieldExportRow {
    record_type: &'static str,
    kind: String,
    pool_id: String,
    pool_name: String,
    item_id: String,
    item_name: String,
    item_type: String,
    rarity: Option<i64>,
    is_new: Option<bool>,
    is_free: Option<bool>,
    gacha_ts: String,
    seq_id: String,
    pool_version: String,
    raw_json: String,
}

fn build_endfield_rows(user: &model::EndfieldUser) -> Vec<EndfieldExportRow> {
    let mut rows = Vec::new();
    for record in &user.char {
        rows.push(EndfieldExportRow {
            record_type: "char",
            kind: record.kind().to_string(),
            pool_id: record.text("poolId"),
            pool_name: record.text("poolName"),
            item_id: record.text("charId"),
            item_name: item_name(record, "charName"),
            item_type: "".to_string(),
            rarity: record.integer("rarity"),
            is_new: record.bool("isNew"),
            is_free: record.bool("isFree"),
            gacha_ts: record.text("gachaTs"),
            seq_id: record.text("seqId"),
            pool_version: record.text("poolVersion"),
            raw_json: record.raw_json(),
        });
    }
    for record in &user.weapon {
        rows.push(EndfieldExportRow {
            record_type: "weapon",
            kind: record.kind().to_string(),
            pool_id: record.text("poolId"),
            pool_name: record.text("poolName"),
            item_id: record.text("weaponId"),
            item_name: item_name(record, "weaponName"),
            item_type: record.text("weaponType"),
            rarity: record.integer("rarity"),
            is_new: record.bool("isNew"),
            is_free: None,
            gacha_ts: record.text("gachaTs"),
            seq_id: record.text("seqId"),
            pool_version: record.text("poolVersion"),
            raw_json: record.raw_json(),
        });
    }
    rows
}

fn item_name(record: &model::EndfieldRecord, specific_name_key: &str) -> String {
    let specific_name = record.text(specific_name_key);
    if specific_name.is_empty() {
        record.text("nameText")
    } else {
        specific_name
    }
}

fn prompt_input(prompt: &str, i18n: &I18n) -> Result<String> {
    print!("{}", prompt);
    io::stdout().flush().context(i18n.err_flush_stdout())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .context(i18n.err_read_input())?;
    if input.trim().is_empty() {
        return Err(anyhow!(i18n.err_input_empty()));
    }
    Ok(input.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::build_endfield_rows;
    use crate::model::{EndfieldRecord, EndfieldUser};
    use serde_json::json;

    #[test]
    fn 复刻导出显示池版本且旧记录版本为空() {
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/endfield/char-rerun.json"))
                .unwrap();
        let record = raw["data"]["list"][0].clone();
        let mut old_record = record.clone();
        old_record.as_object_mut().unwrap().remove("poolVersion");
        let user = EndfieldUser {
            char: vec![
                serde_json::from_value(record).unwrap(),
                serde_json::from_value(old_record).unwrap(),
            ],
            ..Default::default()
        };
        let rows = build_endfield_rows(&user);
        assert_eq!(rows[0].pool_version, "1");
        assert_eq!(rows[1].pool_version, "");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&rows[0].raw_json).unwrap(),
            raw["data"]["list"][0]
        );
    }

    #[test]
    fn 导出行保留附加奖励的类型和原始_json() {
        let raw = json!({
            "kind": "gift_intel_book",
            "nameText": "寻访情报书",
            "poolId": "special_1_4_2",
            "poolName": "晨星于此闪耀",
            "gachaTs": "1786410000000",
            "seqId": "793",
            "futureField": [1, 2, 3]
        });
        let user = EndfieldUser {
            char: vec![serde_json::from_value::<EndfieldRecord>(raw.clone()).unwrap()],
            ..Default::default()
        };

        let rows = build_endfield_rows(&user);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].record_type, "char");
        assert_eq!(rows[0].kind, "gift_intel_book");
        assert_eq!(rows[0].item_id, "");
        assert_eq!(rows[0].item_name, "寻访情报书");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&rows[0].raw_json).unwrap(),
            raw
        );
    }
}
