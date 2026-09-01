use sys_locale::get_locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn detect() -> Self {
        if let Some(locale) = get_locale() {
            let locale = locale.to_lowercase();
            if locale.contains("zh") {
                return Lang::Zh;
            }
        }
        Lang::En
    }
}

#[derive(Clone, Copy, Debug)]
pub struct I18n {
    lang: Lang,
}

impl I18n {
    pub fn new(lang: Option<Lang>) -> Self {
        Self {
            lang: lang.unwrap_or_else(Lang::detect),
        }
    }

    pub fn title(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "=== 明日方舟抽卡记录导出 ===",
            Lang::En => "=== Arknights Gacha Export ===",
        }
    }

    pub fn select_action(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请选择:",
            Lang::En => "Select an action:",
        }
    }

    pub fn action_update(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "1. 更新本地抽卡记录",
            Lang::En => "1. Update local gacha records",
        }
    }

    pub fn action_export(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "2. 导出本地抽卡记录",
            Lang::En => "2. Export local gacha records",
        }
    }

    pub fn select_game(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请选择游戏:",
            Lang::En => "Select game:",
        }
    }

    pub fn game_arknights(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "1. 明日方舟",
            Lang::En => "1. Arknights",
        }
    }

    pub fn game_endfield(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "2. 明日方舟：终末地",
            Lang::En => "2. Arknights: Endfield",
        }
    }

    pub fn select_export_mode(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请选择导出方式:",
            Lang::En => "Select export mode:",
        }
    }

    pub fn export_mode_incremental_default(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "1. 增量导出 (默认)",
            Lang::En => "1. Incremental (default)",
        }
    }

    pub fn export_mode_full(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "2. 全量导出",
            Lang::En => "2. Full",
        }
    }

    pub fn select_export_format(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请选择导出格式:",
            Lang::En => "Select export format:",
        }
    }

    pub fn export_format_xlsx_default(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "1. xlsx (默认)",
            Lang::En => "1. xlsx (default)",
        }
    }

    pub fn export_format_csv(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "2. csv",
            Lang::En => "2. csv",
        }
    }

    pub fn select_uid(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请选择 UID:",
            Lang::En => "Select UID:",
        }
    }

    pub fn prompt_index(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请输入序号: ",
            Lang::En => "Enter choice: ",
        }
    }

    pub fn prompt_index_default(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请输入序号 [默认 1]: ",
            Lang::En => "Enter choice [default 1]: ",
        }
    }

    pub fn account_token_intro_1(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "首先在浏览器登录鹰角网络账号：",
            Lang::En => "First log in to your Hypergryph account in the browser:",
        }
    }

    pub fn account_token_intro_2(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "然后打开以下链接复制 content 里的内容（不含引号）并粘贴进程序中：",
            Lang::En => "Then open this link, copy the content value (without quotes), and paste it into the program:",
        }
    }

    pub fn account_token_prompt(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "请输入 <ACCOUNT_TOKEN>: ",
            Lang::En => "Enter <ACCOUNT_TOKEN>: ",
        }
    }

    pub fn start_arknights(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "开始获取明日方舟抽卡记录...",
            Lang::En => "Fetching Arknights gacha records...",
        }
    }

    pub fn start_endfield(&self) -> &'static str {
        match self.lang {
            Lang::Zh => "开始获取终末地抽卡记录...",
            Lang::En => "Fetching Endfield gacha records...",
        }
    }

    pub fn pulling_pool(&self, name: &str, id: &str) -> String {
        match self.lang {
            Lang::Zh => format!("拉取卡池: {} ({})", name, id),
            Lang::En => format!("Fetching pool: {} ({})", name, id),
        }
    }

    pub fn pulling_char_pool_type(&self, pool_type: &str) -> String {
        match self.lang {
            Lang::Zh => format!("拉取角色池类型: {}", pool_type),
            Lang::En => format!("Fetching character pool type: {}", pool_type),
        }
    }

    pub fn pulling_weapon_pool(&self, name: &str, id: &str) -> String {
        match self.lang {
            Lang::Zh => format!("拉取武器池: {} ({})", name, id),
            Lang::En => format!("Fetching weapon pool: {} ({})", name, id),
        }
    }

    pub fn update_done_arknights(&self, added: usize, total: u64) -> String {
        match self.lang {
            Lang::Zh => format!("导出完成: 新增 {} 条, 当前总数 {}", added, total),
            Lang::En => format!("Update complete: +{} new, total {}", added, total),
        }
    }

    pub fn update_done_endfield(
        &self,
        added_char: usize,
        added_weapon: usize,
        total_char: u64,
        total_weapon: u64,
    ) -> String {
        match self.lang {
            Lang::Zh => format!(
                "导出完成: 角色池新增 {} 条, 武器新增 {} 条, 当前总数 角色池 {} / 武器 {}",
                added_char, added_weapon, total_char, total_weapon
            ),
            Lang::En => format!(
                "Update complete: +{} character-pool records, +{} weapons, total character-pool records {} / weapons {}",
                added_char, added_weapon, total_char, total_weapon
            ),
        }
    }

    pub fn saved_storage(&self, path: &str) -> String {
        match self.lang {
            Lang::Zh => format!("已写入 {}", path),
            Lang::En => format!("Saved to {}", path),
        }
    }

    pub fn exported_csv(&self, path: &str) -> String {
        match self.lang {
            Lang::Zh => format!("已导出 CSV: {}", path),
            Lang::En => format!("CSV exported: {}", path),
        }
    }

    pub fn exported_xlsx(&self, path: &str) -> String {
        match self.lang {
            Lang::Zh => format!("已导出 XLSX: {}", path),
            Lang::En => format!("XLSX exported: {}", path),
        }
    }

    pub fn err_invalid_choice(&self) -> String {
        match self.lang {
            Lang::Zh => "无效选择，请输入 1 或 2".to_string(),
            Lang::En => "Invalid choice, please enter 1 or 2".to_string(),
        }
    }

    pub fn err_invalid_index(&self) -> String {
        match self.lang {
            Lang::Zh => "无效选择，请输入列表中的序号".to_string(),
            Lang::En => "Invalid choice, please enter a number from the list".to_string(),
        }
    }

    pub fn err_input_empty(&self) -> String {
        match self.lang {
            Lang::Zh => "输入不能为空".to_string(),
            Lang::En => "Input cannot be empty".to_string(),
        }
    }

    pub fn err_no_local_arknights(&self) -> String {
        match self.lang {
            Lang::Zh => "本地没有明日方舟记录，请先更新本地抽卡记录".to_string(),
            Lang::En => "No local Arknights records. Please update first.".to_string(),
        }
    }

    pub fn err_no_local_endfield(&self) -> String {
        match self.lang {
            Lang::Zh => "本地没有终末地记录，请先更新本地抽卡记录".to_string(),
            Lang::En => "No local Endfield records. Please update first.".to_string(),
        }
    }

    pub fn err_create_export_dir(&self) -> String {
        match self.lang {
            Lang::Zh => "创建导出目录失败".to_string(),
            Lang::En => "Failed to create export directory".to_string(),
        }
    }

    pub fn err_read_number(&self) -> String {
        match self.lang {
            Lang::Zh => "请输入有效数字".to_string(),
            Lang::En => "Please enter a valid number".to_string(),
        }
    }

    pub fn err_init_http(&self) -> String {
        match self.lang {
            Lang::Zh => "初始化 HTTP 客户端失败".to_string(),
            Lang::En => "Failed to initialize HTTP client".to_string(),
        }
    }

    pub fn err_flush_stdout(&self) -> String {
        match self.lang {
            Lang::Zh => "刷新终端失败".to_string(),
            Lang::En => "Failed to flush stdout".to_string(),
        }
    }

    pub fn err_read_input(&self) -> String {
        match self.lang {
            Lang::Zh => "读取输入失败".to_string(),
            Lang::En => "Failed to read input".to_string(),
        }
    }

    pub fn err_write_csv(&self) -> String {
        match self.lang {
            Lang::Zh => "写入 CSV 失败".to_string(),
            Lang::En => "Failed to write CSV".to_string(),
        }
    }

    pub fn err_write_xlsx(&self) -> String {
        match self.lang {
            Lang::Zh => "写入 XLSX 失败".to_string(),
            Lang::En => "Failed to write XLSX".to_string(),
        }
    }
}
