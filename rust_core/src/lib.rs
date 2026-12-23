#![allow(non_snake_case, non_camel_case_types, dead_code, static_mut_refs)]

pub mod gui;
pub mod audit_log;
pub mod bench_suite;
pub mod dev_mode;
pub mod dev_ui_editor;
pub mod release_stats;
pub mod diagnostics;
pub mod integrity;
pub mod profiles;
pub mod scheduler;
pub mod telemetry;
pub mod ui_config;
pub mod extras;
pub mod i18n;
pub mod player;

use std::collections::HashMap;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn install_dir() -> PathBuf {
    if Path::new(r"D:\Tele2Runner").is_dir() || Path::new("D:\\").is_dir() {
        PathBuf::from(r"D:\Tele2Runner")
    } else {
        env::var("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("Tele2Runner"))
            .unwrap_or_else(|_| PathBuf::from("."))
    }
}

pub fn config_path() -> PathBuf { install_dir().join("config.json") }
pub fn log_path() -> PathBuf { install_dir().join("tele2runner.log") }
pub fn quotes_path() -> PathBuf { install_dir().join("quotes.txt") }
pub fn daily_quote_path() -> PathBuf { install_dir().join("daily_quote.json") }
pub fn stats_path() -> PathBuf { install_dir().join("stats.json") }

#[derive(Clone, Debug)]
pub struct Config {
    pub virtual_drive: String,
    pub cache_dir: PathBuf,
    pub bin_dir: PathBuf,
    pub use_compressed_bin: bool,
    pub bin_compression: String,
    pub smart_skip_unity: bool,
    pub archive_bin_after_exit: bool,
    pub bin_ttl_hours: u64,
    pub max_bin_file_mb: u64,
    pub pinned_games: Vec<String>,
    pub language: String,
    pub theme: String,
    pub font_family: String,
    pub font_size: i32,
    pub wait_title: String,
    pub show_percent_in_title: bool,
    pub skip_ui_if_cached: bool,
    pub auto_check_updates: bool,
    pub check_mode: String,
    pub copy_workshop_dlls: bool,
    pub close_steam_window: bool,
    pub window_topmost: bool,
    pub cleanup_on_exit: bool,
    pub sync_back_to_vdrive: bool,
    pub ignore_temp_sync_back: bool,
    pub autostart: bool,
    pub beep_on_done: bool,
    pub open_cache_on_error: bool,
    pub process_priority: String,
    pub worker_threads: u32,
    pub min_free_gb: u64,
    pub chunk_mb: usize,
    pub launch_delay_sec: u64,
    pub show_speed: bool,
    pub show_eta: bool,
    pub enable_logging: bool,
    pub verbose_logging: bool,
    pub log_max_mb: u64,
}

pub fn default_wait_title(lang: &str) -> &'static str {
    match lang {
        "en" => "Please wait…",
        "it" => "Attendere prego…",
        "ja" => "しばらくお待ちください…",
        "zh" => "请稍候…",
        "de" => "Bitte warten…",
        "fr" => "Veuillez patienter…",
        "es" => "Por favor, espere…",
        "uk" => "Будь ласка, зачекайте…",
        _ => crate::i18n::default_wait_title_ext(lang).unwrap_or("Пожалуйста, подождите…"),
    }
}

pub fn tr_tray_tip(lang: &str) -> &'static str {
    match lang {
        "en" => "Tele2Runner 1.2.0 Full-Rust Ultimate",
        "it" => "Tele2Runner 1.2.0 — Edizione Full-Rust",
        "ja" => "Tele2Runner 1.2.0 Full-Rust 版",
        "zh" => "Tele2Runner 1.2.0 Full-Rust 版",
        "de" => "Tele2Runner 1.2.0 Full-Rust Edition",
        "fr" => "Tele2Runner 1.2.0 — Édition Full-Rust",
        "es" => "Tele2Runner 1.2.0 Edición Full-Rust",
        "uk" => "Tele2Runner 1.2.0 Full-Rust Ultimate",
        _ => crate::i18n::tr_tray_tip_ext(lang).unwrap_or("Tele2Runner 1.2.0 Full-Rust Ultimate"),
    }
}

pub fn tr_ui<'a>(lang: &str, key: &'a str) -> &'a str {
    match lang {
        "en" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — Settings (Full-Rust Ultimate)",
            "tab0" => "General",
            "tab1" => "Cache & Speed",
            "tab2" => "Steam",
            "tab3" => "Themes & Logs",
            "tab4" => "Profiles & More",
            "lbl_vdrive" => "Virtual drive:",
            "lbl_cache" => "Cache folder:",
            "lbl_bin" => "BinCache (.t2bin) folder:",
            "cb_compressed" => "Use compressed cache (.t2bin / .xz)",
            "cb_skip_unity" => "Smart skip Unity junk (il2cpp .bak)",
            "cb_sync_back" => "Sync changes/saves back to Z:",
            "cb_ignore_temp" => "Ignore .tmp/.bak/.lock/.log on sync",
            "cb_cleanup" => "Delete game cache after exit",
            "cb_archive_exit" => "Compress .t2bin to .xz after exit",
            "cb_skip_ui" => "Hide window if already cached",
            "cb_pct_title" => "Show % in window title",
            "cb_beep" => "Beep when copy finishes",
            "lbl_ttl" => "BinCache TTL (hours):",
            "lbl_chunk" => "Buffer size (MB):",
            "lbl_max_bin" => "Max file for .t2bin (MB):",
            "lbl_workers" => "Threads (0 = auto):",
            "lbl_min_free" => "Min free space (GB):",
            "lbl_pinned" => "Pinned games (comma-separated):",
            "btn_archive" => "Compress .t2bin (.xz)",
            "btn_clean_ttl" => "Clean TTL",
            "btn_bench" => "Benchmark D:",
            "btn_clean_cache" => "Clear Cache",
            "btn_clean_bins" => "Clear .t2bin",
            "btn_stats" => "Statistics",
            "cb_close_steam" => "Minimize Steam window on launch",
            "cb_workshop_dlls" => "Copy Steam Workshop DLLs",
            "cb_auto_updates" => "Check updates on Z: (size+mtime)",
            "lbl_delay" => "Launch delay (sec):",
            "lbl_steam_cmd" => "Steam launch options command:",
            "btn_copy_steam" => "Copy command",
            "btn_open_z" => "Folder on Z:",
            "btn_open_d" => "Folder on D:",
            "lbl_theme" => "Theme:",
            "lbl_wait_title" => "Wait window title:",
            "lbl_font_size" => "Font size (pt):",
            "lbl_log_max" => "Max log size (MB):",
            "cb_topmost" => "Progress window always on top",
            "cb_show_speed" => "Show speed (MB/s)",
            "cb_show_eta" => "Show ETA (time left)",
            "cb_logging" => "Enable log (tele2runner.log)",
            "cb_verbose" => "Verbose logging",
            "btn_open_log" => "Open logs",
            "btn_clear_log" => "Clear logs",
            "lbl_profiles" => "Quick settings profiles:",
            "btn_turbo" => "Turbo mode (speed)",
            "btn_space" => "Space saver",
            "btn_safe" => "Safe mode",
            "btn_reset" => "Reset to defaults",
            "cb_autostart" => "Start tray automatically with Windows (HKCU\\Run)",
            "lbl_extras" => "Windows, diagnostics & extras:",
            "btn_tutorial" => "Video tutorial (5 clips)",
            "btn_bottle" => "Lucky bottle",
            "btn_check_drives" => "Check drives",
            "btn_daily_quote" => "Quote of the day",
            "btn_random_quote" => "Gaming joke",
            "btn_open_config" => "Open config.json",
            "btn_ach" => "Achievements",
            "btn_minigame" => "Catch Packet",
            "btn_steam_mgr" => "Steam Manager",
            "btn_live_logs" => "Live Logs",
            "btn_deep_clean" => "Deep clean",
            "btn_backup" => "Backup cfg",
            "btn_restore" => "Restore cfg",
            "btn_kill_steam" => "Kill Steam",
            "btn_restart_exp" => "Restart Expl.",
            "btn_save" => "Save",
            "btn_close" => "Close",
            _ => key,
        },
        "it" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — Impostazioni (Full-Rust)",
            "tab0" => "Generale",
            "tab1" => "Cache e velocità",
            "tab2" => "Steam",
            "tab3" => "Temi e log",
            "tab4" => "Profili e altro",
            "lbl_vdrive" => "Unità virtuale:",
            "lbl_cache" => "Cartella Cache:",
            "lbl_bin" => "Cartella BinCache (.t2bin):",
            "cb_compressed" => "Usa cache compressa (.t2bin / .xz)",
            "cb_skip_unity" => "Salta file inutili Unity (il2cpp .bak)",
            "cb_sync_back" => "Sincronizza salvataggi su Z:",
            "cb_ignore_temp" => "Ignora .tmp/.bak/.lock/.log",
            "cb_cleanup" => "Elimina cache dopo l'uscita",
            "cb_archive_exit" => "Comprimi .t2bin in .xz all'uscita",
            "cb_skip_ui" => "Nascondi finestra se già in cache",
            "cb_pct_title" => "Mostra % nel titolo",
            "cb_beep" => "Segnale acustico al termine",
            "lbl_ttl" => "TTL BinCache (ore):",
            "lbl_chunk" => "Dimensione buffer (MB):",
            "lbl_max_bin" => "File max per .t2bin (MB):",
            "lbl_workers" => "Thread (0 = auto):",
            "lbl_min_free" => "Spazio libero min (GB):",
            "lbl_pinned" => "Giochi fissati (separati da virgola):",
            "btn_archive" => "Comprimi .t2bin (.xz)",
            "btn_clean_ttl" => "Pulisci TTL",
            "btn_bench" => "Benchmark D:",
            "btn_clean_cache" => "Pulisci Cache",
            "btn_clean_bins" => "Pulisci .t2bin",
            "btn_stats" => "Statistiche",
            "cb_close_steam" => "Riduci a icona Steam all'avvio",
            "cb_workshop_dlls" => "Copia DLL di Steam Workshop",
            "cb_auto_updates" => "Controlla aggiornamenti su Z:",
            "lbl_delay" => "Ritardo avvio (sec):",
            "lbl_steam_cmd" => "Comando opzioni di avvio Steam:",
            "btn_copy_steam" => "Copia comando",
            "btn_open_z" => "Cartella su Z:",
            "btn_open_d" => "Cartella su D:",
            "lbl_theme" => "Tema:",
            "lbl_wait_title" => "Titolo finestra di attesa:",
            "lbl_font_size" => "Dimensione carattere (pt):",
            "lbl_log_max" => "Dimensione max log (MB):",
            "cb_topmost" => "Finestra progresso in primo piano",
            "cb_show_speed" => "Mostra velocità (MB/s)",
            "cb_show_eta" => "Mostra ETA (tempo rimasto)",
            "cb_logging" => "Abilita log (tele2runner.log)",
            "cb_verbose" => "Log dettagliati (verbose)",
            "btn_open_log" => "Apri log",
            "btn_clear_log" => "Pulisci log",
            "lbl_profiles" => "Profili rapidi:",
            "btn_turbo" => "Modalità Turbo",
            "btn_space" => "Risparmio spazio",
            "btn_safe" => "Modalità sicura",
            "btn_reset" => "Ripristina predefiniti",
            "cb_autostart" => "Avvia tray con Windows (HKCU\\Run)",
            "lbl_extras" => "Finestre, diagnostica ed extra:",
            "btn_tutorial" => "Video tutorial",
            "btn_bottle" => "Bottiglia fortunata",
            "btn_check_drives" => "Controlla unità",
            "btn_daily_quote" => "Citazione del giorno",
            "btn_random_quote" => "Battuta gaming",
            "btn_open_config" => "Apri config.json",
            "btn_ach" => "Obiettivi",
            "btn_minigame" => "Prendi pacchetto",
            "btn_steam_mgr" => "Gestore Steam",
            "btn_live_logs" => "Log dal vivo",
            "btn_deep_clean" => "Pulizia profonda",
            "btn_backup" => "Backup cfg",
            "btn_restore" => "Ripristina cfg",
            "btn_kill_steam" => "Chiudi Steam",
            "btn_restart_exp" => "Riavvia Expl.",
            "btn_save" => "Salva",
            "btn_close" => "Chiudi",
            _ => key,
        },
        "ja" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — 設定 (Full-Rust)",
            "tab0" => "一般",
            "tab1" => "キャッシュと速度",
            "tab2" => "Steam",
            "tab3" => "テーマとログ",
            "tab4" => "プロファイル他",
            "lbl_vdrive" => "仮想ドライブ:",
            "lbl_cache" => "Cache フォルダ:",
            "lbl_bin" => "BinCache (.t2bin):",
            "cb_compressed" => "圧縮キャッシュを使用 (.t2bin / .xz)",
            "cb_skip_unity" => "Unity 不要ファイルをスキップ",
            "cb_sync_back" => "変更/セーブを Z: に同期",
            "cb_ignore_temp" => ".tmp/.bak/.lock/.log を除外",
            "cb_cleanup" => "終了後にキャッシュを削除",
            "cb_archive_exit" => "終了後に .t2bin を .xz に圧縮",
            "cb_skip_ui" => "キャッシュ済みなら画面を隠す",
            "cb_pct_title" => "タイトルに % を表示",
            "cb_beep" => "コピー完了時にビープ音",
            "lbl_ttl" => "BinCache TTL (時間):",
            "lbl_chunk" => "バッファサイズ (MB):",
            "lbl_max_bin" => ".t2bin 最大サイズ (MB):",
            "lbl_workers" => "スレッド数 (0 = 自動):",
            "lbl_min_free" => "最小空き容量 (GB):",
            "lbl_pinned" => "ピン留めゲーム (カンマ区切り):",
            "btn_archive" => ".t2bin を圧縮 (.xz)",
            "btn_clean_ttl" => "TTL 掃除",
            "btn_bench" => "D: ベンチ",
            "btn_clean_cache" => "Cache 削除",
            "btn_clean_bins" => ".t2bin 削除",
            "btn_stats" => "統計",
            "cb_close_steam" => "起動時に Steam を最小化",
            "cb_workshop_dlls" => "Workshop DLL をコピー",
            "cb_auto_updates" => "Z: の更新を確認",
            "lbl_delay" => "起動遅延 (秒):",
            "lbl_steam_cmd" => "Steam 起動オプション:",
            "btn_copy_steam" => "コマンドをコピー",
            "btn_open_z" => "Z: フォルダ",
            "btn_open_d" => "D: フォルダ",
            "lbl_theme" => "テーマ:",
            "lbl_wait_title" => "待機ウィンドウのタイトル:",
            "lbl_font_size" => "フォントサイズ (pt):",
            "lbl_log_max" => "最大ログサイズ (MB):",
            "cb_topmost" => "進捗画面を常に最前面",
            "cb_show_speed" => "速度を表示 (MB/s)",
            "cb_show_eta" => "残り時間 (ETA) を表示",
            "cb_logging" => "ログを記録 (tele2runner.log)",
            "cb_verbose" => "詳細ログ (verbose)",
            "btn_open_log" => "ログを開く",
            "btn_clear_log" => "ログを削除",
            "lbl_profiles" => "クイックプロファイル:",
            "btn_turbo" => "ターボ (速度重視)",
            "btn_space" => "容量節約",
            "btn_safe" => "セーフモード",
            "btn_reset" => "デフォルトに戻す",
            "cb_autostart" => "Windows 起動時にトレイを起動",
            "lbl_extras" => "診断・その他:",
            "btn_tutorial" => "動画チュートリアル",
            "btn_bottle" => "ラッキーボトル",
            "btn_check_drives" => "ドライブ確認",
            "btn_daily_quote" => "今日の名言",
            "btn_random_quote" => "ゲームジョーク",
            "btn_open_config" => "config.json を開く",
            "btn_ach" => "実績",
            "btn_minigame" => "パケットキャッチ",
            "btn_steam_mgr" => "Steam 管理",
            "btn_live_logs" => "ライブログ",
            "btn_deep_clean" => "完全清掃",
            "btn_backup" => "バックアップ",
            "btn_restore" => "復元",
            "btn_kill_steam" => "Steam 終了",
            "btn_restart_exp" => "Expl. 再起動",
            "btn_save" => "保存",
            "btn_close" => "閉じる",
            _ => key,
        },
        "zh" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — 设置 (Full-Rust)",
            "tab0" => "常规",
            "tab1" => "缓存与速度",
            "tab2" => "Steam",
            "tab3" => "主题与日志",
            "tab4" => "配置与更多",
            "lbl_vdrive" => "虚拟盘符:",
            "lbl_cache" => "Cache 文件夹:",
            "lbl_bin" => "BinCache (.t2bin):",
            "cb_compressed" => "使用压缩缓存 (.t2bin / .xz)",
            "cb_skip_unity" => "跳过 Unity 冗余文件",
            "cb_sync_back" => "将更改/存档同步回 Z:",
            "cb_ignore_temp" => "忽略 .tmp/.bak/.lock/.log",
            "cb_cleanup" => "退出后删除游戏缓存",
            "cb_archive_exit" => "退出后将 .t2bin 压缩为 .xz",
            "cb_skip_ui" => "已缓存时隐藏窗口",
            "cb_pct_title" => "在标题栏显示百分比",
            "cb_beep" => "复制完成时提示音",
            "lbl_ttl" => "BinCache TTL (小时):",
            "lbl_chunk" => "缓冲区大小 (MB):",
            "lbl_max_bin" => ".t2bin 最大文件 (MB):",
            "lbl_workers" => "线程数 (0 = 自动):",
            "lbl_min_free" => "最小可用空间 (GB):",
            "lbl_pinned" => "置顶游戏 (逗号分隔):",
            "btn_archive" => "压缩 .t2bin (.xz)",
            "btn_clean_ttl" => "清理 TTL",
            "btn_bench" => "测速 D:",
            "btn_clean_cache" => "清空 Cache",
            "btn_clean_bins" => "清空 .t2bin",
            "btn_stats" => "统计",
            "cb_close_steam" => "启动时最小化 Steam 窗口",
            "cb_workshop_dlls" => "复制 Steam 创意工坊 DLL",
            "cb_auto_updates" => "检查 Z: 更新",
            "lbl_delay" => "启动延迟 (秒):",
            "lbl_steam_cmd" => "Steam 启动选项命令:",
            "btn_copy_steam" => "复制命令",
            "btn_open_z" => "打开 Z:",
            "btn_open_d" => "打开 D:",
            "lbl_theme" => "主题:",
            "lbl_wait_title" => "等待窗口标题:",
            "lbl_font_size" => "字体大小 (pt):",
            "lbl_log_max" => "最大日志 (MB):",
            "cb_topmost" => "进度窗口置顶",
            "cb_show_speed" => "显示速度 (MB/s)",
            "cb_show_eta" => "显示预计剩余时间 (ETA)",
            "cb_logging" => "启用日志 (tele2runner.log)",
            "cb_verbose" => "详细日志 (verbose)",
            "btn_open_log" => "打开日志",
            "btn_clear_log" => "清空日志",
            "lbl_profiles" => "快速配置预设:",
            "btn_turbo" => "极速模式",
            "btn_space" => "节省空间",
            "btn_safe" => "安全模式",
            "btn_reset" => "恢复默认",
            "cb_autostart" => "随 Windows 启动托盘 (HKCU\\Run)",
            "lbl_extras" => "诊断与扩展:",
            "btn_tutorial" => "视频教程",
            "btn_bottle" => "幸运瓶",
            "btn_check_drives" => "检查磁盘",
            "btn_daily_quote" => "每日一言",
            "btn_random_quote" => "游戏笑话",
            "btn_open_config" => "打开 config.json",
            "btn_ach" => "成就",
            "btn_minigame" => "接数据包",
            "btn_steam_mgr" => "Steam 管理",
            "btn_live_logs" => "实时日志",
            "btn_deep_clean" => "深度清理",
            "btn_backup" => "备份配置",
            "btn_restore" => "恢复配置",
            "btn_kill_steam" => "结束 Steam",
            "btn_restart_exp" => "重启资源管理器",
            "btn_save" => "保存",
            "btn_close" => "关闭",
            _ => key,
        },
        "de" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — Einstellungen (Full-Rust)",
            "tab0" => "Allgemein",
            "tab1" => "Cache & Tempo",
            "tab2" => "Steam",
            "tab3" => "Themes & Logs",
            "tab4" => "Profile & Mehr",
            "lbl_vdrive" => "Virtuelles Laufwerk:",
            "lbl_cache" => "Cache-Ordner:",
            "lbl_bin" => "BinCache (.t2bin):",
            "cb_compressed" => "Komprimierten Cache nutzen (.t2bin / .xz)",
            "cb_skip_unity" => "Unity-Müll überspringen (il2cpp .bak)",
            "cb_sync_back" => "Änderungen/Saves nach Z: syncen",
            "cb_ignore_temp" => ".tmp/.bak/.lock/.log ignorieren",
            "cb_cleanup" => "Spielcache nach Beenden löschen",
            "cb_archive_exit" => ".t2bin nach Beenden in .xz packen",
            "cb_skip_ui" => "Fenster ausblenden wenn gecacht",
            "cb_pct_title" => "% im Fenstertitel anzeigen",
            "cb_beep" => "Signalton nach Abschluss",
            "lbl_ttl" => "BinCache TTL (Std):",
            "lbl_chunk" => "Puffergröße (MB):",
            "lbl_max_bin" => "Max. Datei für .t2bin (MB):",
            "lbl_workers" => "Threads (0 = auto):",
            "lbl_min_free" => "Min. freier Platz (GB):",
            "lbl_pinned" => "Angeheftete Spiele (Komma):",
            "btn_archive" => ".t2bin packen (.xz)",
            "btn_clean_ttl" => "TTL leeren",
            "btn_bench" => "Benchmark D:",
            "btn_clean_cache" => "Cache leeren",
            "btn_clean_bins" => ".t2bin leeren",
            "btn_stats" => "Statistik",
            "cb_close_steam" => "Steam beim Start minimieren",
            "cb_workshop_dlls" => "Steam Workshop DLLs kopieren",
            "cb_auto_updates" => "Updates auf Z: prüfen",
            "lbl_delay" => "Startverzögerung (Sek):",
            "lbl_steam_cmd" => "Steam-Startoptionen:",
            "btn_copy_steam" => "Befehl kopieren",
            "btn_open_z" => "Ordner auf Z:",
            "btn_open_d" => "Ordner auf D:",
            "lbl_theme" => "Theme:",
            "lbl_wait_title" => "Titel des Wartefensters:",
            "lbl_font_size" => "Schriftgröße (pt):",
            "lbl_log_max" => "Max. Log-Größe (MB):",
            "cb_topmost" => "Fortschrittsfenster immer oben",
            "cb_show_speed" => "Geschwindigkeit (MB/s)",
            "cb_show_eta" => "ETA anzeigen",
            "cb_logging" => "Log aktivieren (tele2runner.log)",
            "cb_verbose" => "Ausführliche Logs",
            "btn_open_log" => "Logs öffnen",
            "btn_clear_log" => "Logs leeren",
            "lbl_profiles" => "Schnellprofile:",
            "btn_turbo" => "Turbo-Modus",
            "btn_space" => "Platz sparen",
            "btn_safe" => "Sicherer Modus",
            "btn_reset" => "Standardwerte",
            "cb_autostart" => "Tray mit Windows starten (HKCU\\Run)",
            "lbl_extras" => "Diagnose & Extras:",
            "btn_tutorial" => "Video-Tutorial",
            "btn_bottle" => "Glücksflasche",
            "btn_check_drives" => "Laufwerke prüfen",
            "btn_daily_quote" => "Zitat des Tages",
            "btn_random_quote" => "Gaming-Witz",
            "btn_open_config" => "config.json öffnen",
            "btn_ach" => "Erfolge",
            "btn_minigame" => "Paket fangen",
            "btn_steam_mgr" => "Steam-Manager",
            "btn_live_logs" => "Live-Logs",
            "btn_deep_clean" => "Tiefenreinigung",
            "btn_backup" => "Backup cfg",
            "btn_restore" => "Restore cfg",
            "btn_kill_steam" => "Steam beenden",
            "btn_restart_exp" => "Expl. neustart",
            "btn_save" => "Speichern",
            "btn_close" => "Schließen",
            _ => key,
        },
        "fr" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — Paramètres (Full-Rust)",
            "tab0" => "Général",
            "tab1" => "Cache & Vitesse",
            "tab2" => "Steam",
            "tab3" => "Thèmes & Logs",
            "tab4" => "Profils & Plus",
            "lbl_vdrive" => "Disque virtuel :",
            "lbl_cache" => "Dossier Cache :",
            "lbl_bin" => "Dossier BinCache (.t2bin) :",
            "cb_compressed" => "Utiliser le cache compressé (.t2bin / .xz)",
            "cb_skip_unity" => "Ignorer les fichiers Unity inutiles",
            "cb_sync_back" => "Synchroniser les sauvegardes vers Z:",
            "cb_ignore_temp" => "Ignorer .tmp/.bak/.lock/.log",
            "cb_cleanup" => "Supprimer le cache après fermeture",
            "cb_archive_exit" => "Compresser .t2bin en .xz à la sortie",
            "cb_skip_ui" => "Masquer la fenêtre si déjà en cache",
            "cb_pct_title" => "Afficher % dans le titre",
            "cb_beep" => "Bip à la fin de la copie",
            "lbl_ttl" => "TTL BinCache (h) :",
            "lbl_chunk" => "Taille tampon (Mo) :",
            "lbl_max_bin" => "Fichier max .t2bin (Mo) :",
            "lbl_workers" => "Threads (0 = auto) :",
            "lbl_min_free" => "Espace libre min (Go) :",
            "lbl_pinned" => "Jeux épinglés (virgules) :",
            "btn_archive" => "Compresser .t2bin (.xz)",
            "btn_clean_ttl" => "Nettoyer TTL",
            "btn_bench" => "Benchmark D:",
            "btn_clean_cache" => "Vider Cache",
            "btn_clean_bins" => "Vider .t2bin",
            "btn_stats" => "Statistiques",
            "cb_close_steam" => "Réduire Steam au lancement",
            "cb_workshop_dlls" => "Copier les DLL Steam Workshop",
            "cb_auto_updates" => "Vérifier les maj sur Z:",
            "lbl_delay" => "Délai lancement (s) :",
            "lbl_steam_cmd" => "Options de lancement Steam :",
            "btn_copy_steam" => "Copier commande",
            "btn_open_z" => "Dossier Z:",
            "btn_open_d" => "Dossier D:",
            "lbl_theme" => "Thème :",
            "lbl_wait_title" => "Titre fenêtre d'attente :",
            "lbl_font_size" => "Taille police (pt) :",
            "lbl_log_max" => "Taille max log (Mo) :",
            "cb_topmost" => "Fenêtre toujours au premier plan",
            "cb_show_speed" => "Afficher la vitesse (Mo/s)",
            "cb_show_eta" => "Afficher l'ETA",
            "cb_logging" => "Activer le log (tele2runner.log)",
            "cb_verbose" => "Logs détaillés (verbose)",
            "btn_open_log" => "Ouvrir logs",
            "btn_clear_log" => "Vider logs",
            "lbl_profiles" => "Profils rapides :",
            "btn_turbo" => "Mode Turbo",
            "btn_space" => "Gain d'espace",
            "btn_safe" => "Mode sécurisé",
            "btn_reset" => "Réinitialiser",
            "cb_autostart" => "Lancer avec Windows (HKCU\\Run)",
            "lbl_extras" => "Diagnostic & extras :",
            "btn_tutorial" => "Tutoriel vidéo",
            "btn_bottle" => "Bouteille chance",
            "btn_check_drives" => "Vérifier disques",
            "btn_daily_quote" => "Citation du jour",
            "btn_random_quote" => "Blague gaming",
            "btn_open_config" => "Ouvrir config.json",
            "btn_ach" => "Succès",
            "btn_minigame" => "Attraper paquet",
            "btn_steam_mgr" => "Gestion Steam",
            "btn_live_logs" => "Logs en direct",
            "btn_deep_clean" => "Nettoyage prof.",
            "btn_backup" => "Sauv. cfg",
            "btn_restore" => "Restaurer cfg",
            "btn_kill_steam" => "Tuer Steam",
            "btn_restart_exp" => "Redém. Expl.",
            "btn_save" => "Enregistrer",
            "btn_close" => "Fermer",
            _ => key,
        },
        "es" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — Ajustes (Full-Rust)",
            "tab0" => "General",
            "tab1" => "Caché y velocidad",
            "tab2" => "Steam",
            "tab3" => "Temas y logs",
            "tab4" => "Perfiles y más",
            "lbl_vdrive" => "Unidad virtual:",
            "lbl_cache" => "Carpeta Cache:",
            "lbl_bin" => "Carpeta BinCache (.t2bin):",
            "cb_compressed" => "Usar caché comprimida (.t2bin / .xz)",
            "cb_skip_unity" => "Omitir basura de Unity (il2cpp .bak)",
            "cb_sync_back" => "Sincronizar partidas a Z:",
            "cb_ignore_temp" => "Ignorar .tmp/.bak/.lock/.log",
            "cb_cleanup" => "Borrar caché al salir",
            "cb_archive_exit" => "Comprimir .t2bin a .xz al salir",
            "cb_skip_ui" => "Ocultar ventana si ya está en caché",
            "cb_pct_title" => "Mostrar % en el título",
            "cb_beep" => "Pitido al terminar de copiar",
            "lbl_ttl" => "TTL BinCache (horas):",
            "lbl_chunk" => "Tamaño búfer (MB):",
            "lbl_max_bin" => "Archivo máx. .t2bin (MB):",
            "lbl_workers" => "Hilos (0 = auto):",
            "lbl_min_free" => "Espacio libre mín. (GB):",
            "lbl_pinned" => "Juegos fijados (por comas):",
            "btn_archive" => "Comprimir .t2bin (.xz)",
            "btn_clean_ttl" => "Limpiar TTL",
            "btn_bench" => "Benchmark D:",
            "btn_clean_cache" => "Limpiar Cache",
            "btn_clean_bins" => "Limpiar .t2bin",
            "btn_stats" => "Estadísticas",
            "cb_close_steam" => "Minimizar Steam al iniciar",
            "cb_workshop_dlls" => "Copiar DLL de Steam Workshop",
            "cb_auto_updates" => "Comprobar cambios en Z:",
            "lbl_delay" => "Retraso inicio (seg):",
            "lbl_steam_cmd" => "Comando opciones de lanzamiento Steam:",
            "btn_copy_steam" => "Copiar comando",
            "btn_open_z" => "Carpeta en Z:",
            "btn_open_d" => "Carpeta en D:",
            "lbl_theme" => "Tema:",
            "lbl_wait_title" => "Título ventana espera:",
            "lbl_font_size" => "Tamaño fuente (pt):",
            "lbl_log_max" => "Tamaño máx. log (MB):",
            "cb_topmost" => "Ventana siempre encima",
            "cb_show_speed" => "Mostrar velocidad (MB/s)",
            "cb_show_eta" => "Mostrar ETA",
            "cb_logging" => "Guardar log (tele2runner.log)",
            "cb_verbose" => "Logs detallados",
            "btn_open_log" => "Abrir logs",
            "btn_clear_log" => "Limpiar logs",
            "lbl_profiles" => "Perfiles rápidos:",
            "btn_turbo" => "Modo Turbo",
            "btn_space" => "Ahorro espacio",
            "btn_safe" => "Modo seguro",
            "btn_reset" => "Restablecer",
            "cb_autostart" => "Iniciar con Windows (HKCU\\Run)",
            "lbl_extras" => "Diagnóstico y extras:",
            "btn_tutorial" => "Video tutorial",
            "btn_bottle" => "Botella suerte",
            "btn_check_drives" => "Revisar discos",
            "btn_daily_quote" => "Cita del día",
            "btn_random_quote" => "Chiste gamer",
            "btn_open_config" => "Abrir config.json",
            "btn_ach" => "Logros",
            "btn_minigame" => "Atrapar paquete",
            "btn_steam_mgr" => "Gestor Steam",
            "btn_live_logs" => "Logs en vivo",
            "btn_deep_clean" => "Limp. profunda",
            "btn_backup" => "Copia cfg",
            "btn_restore" => "Restaurar cfg",
            "btn_kill_steam" => "Cerrar Steam",
            "btn_restart_exp" => "Rein. Expl.",
            "btn_save" => "Guardar",
            "btn_close" => "Cerrar",
            _ => key,
        },
        "uk" => match key {
            "settings_title" => "Tele2Runner 1.2.0 — Налаштування (Full-Rust)",
            "tab0" => "Основні",
            "tab1" => "Кеш і швидкість",
            "tab2" => "Steam",
            "tab3" => "Теми і логи",
            "tab4" => "Профілі та ще",
            "lbl_vdrive" => "Віртуальний диск:",
            "lbl_cache" => "Папка Cache:",
            "lbl_bin" => "Папка BinCache (.t2bin):",
            "cb_compressed" => "Стиснений кеш (.t2bin / .xz)",
            "cb_skip_unity" => "Пропускати сміття Unity (il2cpp .bak)",
            "cb_sync_back" => "Повертати зміни/сейви на Z:",
            "cb_ignore_temp" => "Не повертати .tmp/.bak/.lock/.log",
            "cb_cleanup" => "Видаляти кеш гри після виходу",
            "cb_archive_exit" => "Стискати .t2bin у .xz після виходу",
            "cb_skip_ui" => "Ховати вікно, якщо все вже в кеші",
            "cb_pct_title" => "Показувати % у заголовку вікна",
            "cb_beep" => "Звуковий сигнал після копіювання",
            "lbl_ttl" => "TTL BinCache (год):",
            "lbl_chunk" => "Розмір буфера (МБ):",
            "lbl_max_bin" => "Макс. файл для .t2bin (МБ):",
            "lbl_workers" => "Потоки (0 = авто):",
            "lbl_min_free" => "Мін. вільне місце (ГБ):",
            "lbl_pinned" => "Закріплені ігри (через кому):",
            "btn_archive" => "Стиснути .t2bin (.xz)",
            "btn_clean_ttl" => "Очистити TTL",
            "btn_bench" => "Бенчмарк D:",
            "btn_clean_cache" => "Очистити Cache",
            "btn_clean_bins" => "Очистити .t2bin",
            "btn_stats" => "Статистика",
            "cb_close_steam" => "Згортати вікно Steam у трей",
            "cb_workshop_dlls" => "Копіювати DLL Steam Workshop",
            "cb_auto_updates" => "Перевіряти оновлення на Z:",
            "lbl_delay" => "Затримка запуску (сек):",
            "lbl_steam_cmd" => "Команда для параметрів Steam:",
            "btn_copy_steam" => "Скопіювати команду",
            "btn_open_z" => "Папка на Z:",
            "btn_open_d" => "Папка на D:",
            "lbl_theme" => "Тема оформлення:",
            "lbl_wait_title" => "Заголовок вікна очікування:",
            "lbl_font_size" => "Розмір шрифту (пт):",
            "lbl_log_max" => "Макс. розмір логу (МБ):",
            "cb_topmost" => "Вікно прогресу поверх усіх",
            "cb_show_speed" => "Показувати швидкість (МБ/с)",
            "cb_show_eta" => "Показувати ETA (залишок часу)",
            "cb_logging" => "Вести лог (tele2runner.log)",
            "cb_verbose" => "Детальні логи (verbose)",
            "btn_open_log" => "Відкрити логи",
            "btn_clear_log" => "Очистити логи",
            "lbl_profiles" => "Швидкі профілі налаштувань:",
            "btn_turbo" => "Турбо-режим (швидкість)",
            "btn_space" => "Економія місця",
            "btn_safe" => "Безпечний режим",
            "btn_reset" => "Скинути за замовчуванням",
            "cb_autostart" => "Запускати трей разом із Windows (HKCU\\Run)",
            "lbl_extras" => "Вікна, діагностика та інше:",
            "btn_tutorial" => "Відео-навчання",
            "btn_bottle" => "Пляшка удачі",
            "btn_check_drives" => "Перевірити диски",
            "btn_daily_quote" => "Цитата дня",
            "btn_random_quote" => "Ігровий жарт",
            "btn_open_config" => "Відкрити config.json",
            "btn_ach" => "Досягнення",
            "btn_minigame" => "Зловити пакет",
            "btn_steam_mgr" => "Менеджер Steam",
            "btn_live_logs" => "Живі логи",
            "btn_deep_clean" => "Глиб. очистка",
            "btn_backup" => "Бекап конфігу",
            "btn_restore" => "Віднов. бекап",
            "btn_kill_steam" => "Закрити Steam",
            "btn_restart_exp" => "Рестарт Expl.",
            "btn_save" => "Зберегти",
            "btn_close" => "Закрити",
            _ => key,
        },
        other => if let Some(s) = crate::i18n::tr_ui_ext(other, key) { s } else { match key {
            "settings_title" => "Tele2Runner 1.2.0 — Настройки (Full-Rust Ultimate)",
            "tab0" => "Основные",
            "tab1" => "Кэш и скорость",
            "tab2" => "Steam",
            "tab3" => "Темы и логи",
            "tab4" => "Профили и ещё",
            "lbl_vdrive" => "Виртуальный диск:",
            "lbl_cache" => "Папка Cache:",
            "lbl_bin" => "Папка BinCache (.t2bin):",
            "cb_compressed" => "Использовать сжатый кэш (.t2bin / .xz)",
            "cb_skip_unity" => "Умный пропуск мусора Unity (il2cpp .bak)",
            "cb_sync_back" => "Возвращать изменения/сейвы на Z:",
            "cb_ignore_temp" => "Не возвращать .tmp/.bak/.lock/.log",
            "cb_cleanup" => "Удалять кэш игры после выхода",
            "cb_archive_exit" => "Сжимать .t2bin в .xz после выхода",
            "cb_skip_ui" => "Скрывать окно, если всё уже в кэше",
            "cb_pct_title" => "Показывать % в заголовке окна",
            "cb_beep" => "Звуковой сигнал после копирования",
            "lbl_ttl" => "TTL BinCache (часы):",
            "lbl_chunk" => "Размер буфера (МБ):",
            "lbl_max_bin" => "Макс. файл для .t2bin (МБ):",
            "lbl_workers" => "Потоки (0 = авто):",
            "lbl_min_free" => "Мин. свободное место (ГБ):",
            "lbl_pinned" => "Закреплённые игры (pinned_games, через запятую):",
            "btn_archive" => "Сжать .t2bin (.xz)",
            "btn_clean_ttl" => "Очистить TTL",
            "btn_bench" => "Бенчмарк D:",
            "btn_clean_cache" => "Очистить Cache",
            "btn_clean_bins" => "Очистить .t2bin",
            "btn_stats" => "Статистика",
            "cb_close_steam" => "Сворачивать окно Steam в трей при запуске",
            "cb_workshop_dlls" => "Копировать DLL Steam Workshop",
            "cb_auto_updates" => "Проверять обновления файлов на Z: (size+mtime)",
            "lbl_delay" => "Задержка запуска (сек):",
            "lbl_steam_cmd" => "Команда для параметров запуска Steam:",
            "btn_copy_steam" => "Скопировать команду",
            "btn_open_z" => "Папка на Z:",
            "btn_open_d" => "Папка на D:",
            "lbl_theme" => "Тема оформления:",
            "lbl_wait_title" => "Заголовок окна ожидания:",
            "lbl_font_size" => "Размер шрифта (пт):",
            "lbl_log_max" => "Макс. размер лога (МБ):",
            "cb_topmost" => "Окно прогресса поверх всех окон",
            "cb_show_speed" => "Показывать скорость (МБ/с)",
            "cb_show_eta" => "Показывать ETA (оставшееся время)",
            "cb_logging" => "Вести лог (tele2runner.log)",
            "cb_verbose" => "Подробные логи (verbose)",
            "btn_open_log" => "Открыть логи",
            "btn_clear_log" => "Очистить логи",
            "lbl_profiles" => "Быстрые профили настроек:",
            "btn_turbo" => "Турбо-режим (скорость)",
            "btn_space" => "Экономия места",
            "btn_safe" => "Безопасный режим",
            "btn_reset" => "Сбросить по умолчанию",
            "cb_autostart" => "Запускать трей автоматически вместе с Windows (HKCU\\Run)",
            "lbl_extras" => "Окна, диагностика и развлечения:",
            "btn_tutorial" => "Видео-обучение (5 роликов)",
            "btn_bottle" => "Бутылка удачи",
            "btn_check_drives" => "Проверить диски",
            "btn_daily_quote" => "Цитата дня",
            "btn_random_quote" => "Игровая шутка",
            "btn_open_config" => "Открыть config.json",
            "btn_ach" => "Ачивки",
            "btn_minigame" => "Поймать пакет",
            "btn_steam_mgr" => "Менеджер Steam",
            "btn_live_logs" => "Живые логи",
            "btn_deep_clean" => "Глуб. очистка",
            "btn_backup" => "Бэкап конфига",
            "btn_restore" => "Восст. бэкап",
            "btn_kill_steam" => "Убить Steam",
            "btn_restart_exp" => "Рестарт Expl.",
            "btn_save" => "Сохранить",
            "btn_close" => "Закрыть",
            _ => key,
        } },
    }
}


pub fn tr_tray<'a>(lang: &str, key: &'a str) -> &'a str {
    match lang {
        "en" => match key {
            "m_settings" => "Settings (Rust GUI)",
            "m_preview" => "Full feature preview",
            "m_player" => "Media player (5 lessons)",
            "m_tutorial" => "Video tutorial (5 clips)",
            "m_bottle" => "Lucky bottle",
            "m_minigame" => "Catch Packet (+50 MB)",
            "m_ach" => "Achievements & stats",
            "m_steam_mgr" => "Steam Game Manager",
            "m_live_logs" => "Live Logs",
            "m_stats" => "Statistics (Cache / Drops)",
            "m_bench" => "Benchmark drive D:",
            "m_check_drives" => "Check drives",
            "m_daily_quote" => "Quote of the day",
            "m_random_quote" => "Random / Rare quote",
            "m_open_z" => "Open drive Z:",
            "m_open_cache" => "Open Cache folder",
            "m_open_bin" => "Open BinCache",
            "m_open_config" => "Open config.json",
            "m_open_quotes" => "Open quotes.txt",
            "m_open_stats" => "Open stats.json",
            "m_open_log" => "Open logs",
            "m_archive" => "Compress .t2bin (.xz)",
            "m_clean_ttl" => "Clean expired .t2bin (TTL)",
            "m_clean_cache" => "Clear Cache",
            "m_deep_clean" => "Deep junk cleanup",
            "m_kill_steam" => "Kill frozen Steam",
            "m_restart_exp" => "Restart Explorer",
            "m_exit" => "Exit",
            "p_stats" => "Tele2Runner Statistics",
            "p_daily" => "Quote of the day",
            "p_rare" => "RARE QUOTE — Tele2Runner",
            "p_quote" => "Quote — Tele2Runner",
            "p_ttl" => "TTL Cleanup",
            "p_ttl_msg" => "Removed expired archives",
            _ => key,
        },
        "it" => match key {
            "m_settings" => "Impostazioni (Rust GUI)",
            "m_preview" => "Anteprima completa",
            "m_player" => "Lettore multimediale (5 lezioni)",
            "m_tutorial" => "Video tutorial (5 clip)",
            "m_bottle" => "Bottiglia fortunata",
            "m_minigame" => "Prendi pacchetto (+50 MB)",
            "m_ach" => "Obiettivi e statistiche",
            "m_steam_mgr" => "Gestore giochi Steam",
            "m_live_logs" => "Log dal vivo",
            "m_stats" => "Statistiche (Cache / Drop)",
            "m_bench" => "Benchmark unità D:",
            "m_check_drives" => "Controlla unità",
            "m_daily_quote" => "Citazione del giorno",
            "m_random_quote" => "Citazione casuale / rara",
            "m_open_z" => "Apri unità Z:",
            "m_open_cache" => "Apri cartella Cache",
            "m_open_bin" => "Apri BinCache",
            "m_open_config" => "Apri config.json",
            "m_open_quotes" => "Apri quotes.txt",
            "m_open_stats" => "Apri stats.json",
            "m_open_log" => "Apri log",
            "m_archive" => "Comprimi .t2bin (.xz)",
            "m_clean_ttl" => "Pulisci .t2bin scaduti (TTL)",
            "m_clean_cache" => "Pulisci Cache",
            "m_deep_clean" => "Pulizia profonda",
            "m_kill_steam" => "Termina Steam",
            "m_restart_exp" => "Riavvia Esplora file",
            "m_exit" => "Esci",
            "p_stats" => "Statistiche Tele2Runner",
            "p_daily" => "Citazione del giorno",
            "p_rare" => "CITAZIONE RARA — Tele2Runner",
            "p_quote" => "Citazione — Tele2Runner",
            "p_ttl" => "Pulizia TTL",
            "p_ttl_msg" => "Archivi scaduti rimossi",
            _ => key,
        },
        "ja" => match key {
            "m_settings" => "設定 (Rust GUI)",
            "m_preview" => "全機能プレビュー",
            "m_player" => "メディアプレーヤー (5 レッスン)",
            "m_tutorial" => "動画チュートリアル (5 本)",
            "m_bottle" => "ラッキーボトル",
            "m_minigame" => "パケットキャッチ (+50 MB)",
            "m_ach" => "実績と統計",
            "m_steam_mgr" => "Steam ゲーム管理",
            "m_live_logs" => "ライブログ",
            "m_stats" => "統計 (Cache / ドロップ)",
            "m_bench" => "D: ベンチマーク",
            "m_check_drives" => "ドライブ確認",
            "m_daily_quote" => "今日の名言",
            "m_random_quote" => "ランダム / レア名言",
            "m_open_z" => "Z: ドライブを開く",
            "m_open_cache" => "Cache フォルダを開く",
            "m_open_bin" => "BinCache を開く",
            "m_open_config" => "config.json を開く",
            "m_open_quotes" => "quotes.txt を開く",
            "m_open_stats" => "stats.json を開く",
            "m_open_log" => "ログを開く",
            "m_archive" => ".t2bin を圧縮 (.xz)",
            "m_clean_ttl" => "期限切れ .t2bin 削除 (TTL)",
            "m_clean_cache" => "Cache をクリア",
            "m_deep_clean" => "完全ジャンク清掃",
            "m_kill_steam" => "Steam を強制終了",
            "m_restart_exp" => "エクスプローラー再起動",
            "m_exit" => "終了",
            "p_stats" => "Tele2Runner 統計",
            "p_daily" => "今日の名言",
            "p_rare" => "レア名言 — Tele2Runner",
            "p_quote" => "名言 — Tele2Runner",
            "p_ttl" => "TTL 掃除",
            "p_ttl_msg" => "削除した期限切れアーカイブ",
            _ => key,
        },
        "zh" => match key {
            "m_settings" => "设置 (Rust GUI)",
            "m_preview" => "完整功能预览",
            "m_player" => "媒体播放器 (5 课)",
            "m_tutorial" => "视频教程 (5 段)",
            "m_bottle" => "幸运瓶",
            "m_minigame" => "接数据包 (+50 MB)",
            "m_ach" => "成就与统计",
            "m_steam_mgr" => "Steam 游戏管理",
            "m_live_logs" => "实时日志",
            "m_stats" => "统计 (Cache / 掉落)",
            "m_bench" => "测速 D: 盘",
            "m_check_drives" => "检查磁盘",
            "m_daily_quote" => "每日一言",
            "m_random_quote" => "随机 / 稀有语录",
            "m_open_z" => "打开 Z: 盘",
            "m_open_cache" => "打开 Cache 文件夹",
            "m_open_bin" => "打开 BinCache",
            "m_open_config" => "打开 config.json",
            "m_open_quotes" => "打开 quotes.txt",
            "m_open_stats" => "打开 stats.json",
            "m_open_log" => "打开日志",
            "m_archive" => "压缩 .t2bin (.xz)",
            "m_clean_ttl" => "清理过期 .t2bin (TTL)",
            "m_clean_cache" => "清空 Cache",
            "m_deep_clean" => "深度垃圾清理",
            "m_kill_steam" => "结束卡死的 Steam",
            "m_restart_exp" => "重启资源管理器",
            "m_exit" => "退出",
            "p_stats" => "Tele2Runner 统计",
            "p_daily" => "每日一言",
            "p_rare" => "稀有语录 — Tele2Runner",
            "p_quote" => "语录 — Tele2Runner",
            "p_ttl" => "TTL 清理",
            "p_ttl_msg" => "已删除过期压缩包",
            _ => key,
        },
        "de" => match key {
            "m_settings" => "Einstellungen (Rust GUI)",
            "m_preview" => "Funktionsvorschau",
            "m_player" => "Mediaplayer (5 Lektionen)",
            "m_tutorial" => "Video-Tutorial (5 Clips)",
            "m_bottle" => "Glücksflasche",
            "m_minigame" => "Paket fangen (+50 MB)",
            "m_ach" => "Erfolge & Statistik",
            "m_steam_mgr" => "Steam-Spielmanager",
            "m_live_logs" => "Live-Logs",
            "m_stats" => "Statistik (Cache / Drops)",
            "m_bench" => "Benchmark Laufwerk D:",
            "m_check_drives" => "Laufwerke prüfen",
            "m_daily_quote" => "Zitat des Tages",
            "m_random_quote" => "Zufälliges / seltenes Zitat",
            "m_open_z" => "Laufwerk Z: öffnen",
            "m_open_cache" => "Cache-Ordner öffnen",
            "m_open_bin" => "BinCache öffnen",
            "m_open_config" => "config.json öffnen",
            "m_open_quotes" => "quotes.txt öffnen",
            "m_open_stats" => "stats.json öffnen",
            "m_open_log" => "Logs öffnen",
            "m_archive" => ".t2bin packen (.xz)",
            "m_clean_ttl" => "Abgelaufene .t2bin löschen (TTL)",
            "m_clean_cache" => "Cache leeren",
            "m_deep_clean" => "Tiefenreinigung",
            "m_kill_steam" => "Steam beenden",
            "m_restart_exp" => "Explorer neustarten",
            "m_exit" => "Beenden",
            "p_stats" => "Tele2Runner Statistik",
            "p_daily" => "Zitat des Tages",
            "p_rare" => "SELTENES ZITAT — Tele2Runner",
            "p_quote" => "Zitat — Tele2Runner",
            "p_ttl" => "TTL-Bereinigung",
            "p_ttl_msg" => "Entfernte alte Archive",
            _ => key,
        },
        "fr" => match key {
            "m_settings" => "Paramètres (Rust GUI)",
            "m_preview" => "Aperçu complet",
            "m_player" => "Lecteur média (5 leçons)",
            "m_tutorial" => "Tutoriel vidéo (5 clips)",
            "m_bottle" => "Bouteille chance",
            "m_minigame" => "Attraper paquet (+50 Mo)",
            "m_ach" => "Succès et stats",
            "m_steam_mgr" => "Gestionnaire Steam",
            "m_live_logs" => "Logs en direct",
            "m_stats" => "Statistiques (Cache / Drops)",
            "m_bench" => "Benchmark disque D:",
            "m_check_drives" => "Vérifier les disques",
            "m_daily_quote" => "Citation du jour",
            "m_random_quote" => "Citation aléatoire / rare",
            "m_open_z" => "Ouvrir disque Z:",
            "m_open_cache" => "Ouvrir dossier Cache",
            "m_open_bin" => "Ouvrir BinCache",
            "m_open_config" => "Ouvrir config.json",
            "m_open_quotes" => "Ouvrir quotes.txt",
            "m_open_stats" => "Ouvrir stats.json",
            "m_open_log" => "Ouvrir les logs",
            "m_archive" => "Compresser .t2bin (.xz)",
            "m_clean_ttl" => "Nettoyer .t2bin expirés (TTL)",
            "m_clean_cache" => "Vider Cache",
            "m_deep_clean" => "Nettoyage profond",
            "m_kill_steam" => "Tuer Steam",
            "m_restart_exp" => "Redémarrer l'Explorateur",
            "m_exit" => "Quitter",
            "p_stats" => "Statistiques Tele2Runner",
            "p_daily" => "Citation du jour",
            "p_rare" => "CITATION RARE — Tele2Runner",
            "p_quote" => "Citation — Tele2Runner",
            "p_ttl" => "Nettoyage TTL",
            "p_ttl_msg" => "Archives expirées supprimées",
            _ => key,
        },
        "es" => match key {
            "m_settings" => "Ajustes (Rust GUI)",
            "m_preview" => "Vista previa completa",
            "m_player" => "Reproductor (5 lecciones)",
            "m_tutorial" => "Video tutorial (5 clips)",
            "m_bottle" => "Botella de la suerte",
            "m_minigame" => "Atrapar paquete (+50 MB)",
            "m_ach" => "Logros y estadísticas",
            "m_steam_mgr" => "Gestor de juegos Steam",
            "m_live_logs" => "Logs en vivo",
            "m_stats" => "Estadísticas (Cache / Drops)",
            "m_bench" => "Benchmark disco D:",
            "m_check_drives" => "Revisar discos",
            "m_daily_quote" => "Cita del día",
            "m_random_quote" => "Cita aleatoria / rara",
            "m_open_z" => "Abrir disco Z:",
            "m_open_cache" => "Abrir carpeta Cache",
            "m_open_bin" => "Abrir BinCache",
            "m_open_config" => "Abrir config.json",
            "m_open_quotes" => "Abrir quotes.txt",
            "m_open_stats" => "Abrir stats.json",
            "m_open_log" => "Abrir logs",
            "m_archive" => "Comprimir .t2bin (.xz)",
            "m_clean_ttl" => "Limpiar .t2bin expirados (TTL)",
            "m_clean_cache" => "Limpiar Cache",
            "m_deep_clean" => "Limpieza profunda",
            "m_kill_steam" => "Cerrar Steam",
            "m_restart_exp" => "Reiniciar Explorador",
            "m_exit" => "Salir",
            "p_stats" => "Estadísticas Tele2Runner",
            "p_daily" => "Cita del día",
            "p_rare" => "CITA RARA — Tele2Runner",
            "p_quote" => "Cita — Tele2Runner",
            "p_ttl" => "Limpieza TTL",
            "p_ttl_msg" => "Archivos expirados eliminados",
            _ => key,
        },
        "uk" => match key {
            "m_settings" => "Налаштування (Rust GUI)",
            "m_preview" => "Повний перегляд функцій",
            "m_player" => "Медіа-плеєр (5 уроків)",
            "m_tutorial" => "Відео-навчання (5 роликів)",
            "m_bottle" => "Пляшка удачі",
            "m_minigame" => "Зловити пакет (+50 МБ)",
            "m_ach" => "Досягнення і статистика",
            "m_steam_mgr" => "Менеджер ігор Steam",
            "m_live_logs" => "Живі логи",
            "m_stats" => "Статистика (Cache / Дропи)",
            "m_bench" => "Бенчмарк диска D:",
            "m_check_drives" => "Перевірити диски",
            "m_daily_quote" => "Цитата дня",
            "m_random_quote" => "Випадкова / Рідкісна цитата",
            "m_open_z" => "Відкрити диск Z:",
            "m_open_cache" => "Відкрити папку Cache",
            "m_open_bin" => "Відкрити BinCache",
            "m_open_config" => "Відкрити config.json",
            "m_open_quotes" => "Відкрити quotes.txt",
            "m_open_stats" => "Відкрити stats.json",
            "m_open_log" => "Відкрити логи",
            "m_archive" => "Стиснути .t2bin (.xz)",
            "m_clean_ttl" => "Очистити застарілі .t2bin (TTL)",
            "m_clean_cache" => "Очистити Cache",
            "m_deep_clean" => "Глибока очистка сміття",
            "m_kill_steam" => "Закрити завислий Steam",
            "m_restart_exp" => "Перезапустити Провідник",
            "m_exit" => "Вихід",
            "p_stats" => "Статистика Tele2Runner",
            "p_daily" => "Цитата дня",
            "p_rare" => "РІДКІСНА ЦИТАТА — Tele2Runner",
            "p_quote" => "Цитата — Tele2Runner",
            "p_ttl" => "Очищення TTL",
            "p_ttl_msg" => "Видалено застарілих архівів",
            _ => key,
        },
        other => if let Some(s) = crate::i18n::tr_tray_ext(other, key) { s } else { match key {
            "m_settings" => "Настройки (Rust GUI)",
            "m_preview" => "Полный предпоказ всех функций",
            "m_player" => "Медиа-плеер (5 озвученных уроков)",
            "m_tutorial" => "Видео-обучение (5 роликов)",
            "m_bottle" => "Бутылка удачи",
            "m_minigame" => "Поймай пакет (+50 МБ)",
            "m_ach" => "Достижения и статистика",
            "m_steam_mgr" => "Менеджер игр Steam",
            "m_live_logs" => "Живые логи",
            "m_stats" => "Статистика (Cache / Дропы)",
            "m_bench" => "Бенчмарк диска D:",
            "m_check_drives" => "Проверить диски",
            "m_daily_quote" => "Цитата дня",
            "m_random_quote" => "Случайная / Редкая цитата",
            "m_open_z" => "Открыть диск Z:",
            "m_open_cache" => "Открыть папку Cache",
            "m_open_bin" => "Открыть BinCache",
            "m_open_config" => "Открыть config.json",
            "m_open_quotes" => "Открыть quotes.txt",
            "m_open_stats" => "Открыть stats.json",
            "m_open_log" => "Открыть логи",
            "m_archive" => "Сжать .t2bin (.xz)",
            "m_clean_ttl" => "Очистить устаревшие .t2bin (TTL)",
            "m_clean_cache" => "Очистить Cache",
            "m_deep_clean" => "Глубокая очистка мусора",
            "m_kill_steam" => "Убить зависший Steam",
            "m_restart_exp" => "Перезапустить Проводник",
            "m_exit" => "Выход",
            "p_stats" => "Статистика Tele2Runner",
            "p_daily" => "Цитата дня",
            "p_rare" => "РЕДКАЯ ЦИТАТА — Tele2Runner",
            "p_quote" => "Цитата — Tele2Runner",
            "p_ttl" => "Очистка TTL",
            "p_ttl_msg" => "Удалено устаревших архивов",
            _ => key,
        } },
    }
}


pub fn tr_runner<'a>(lang: &str, key: &'a str) -> &'a str {
    match lang {
        "en" => match key {
            "bench_title" => "Benchmark drive D:",
            "drives_title" => "Check drives",
            "clean_bins" => "Clear .t2bin",
            "deleted_files" => "Deleted files",
            "deep_clean" => "Deep cleanup",
            "junk_deleted" => "Junk files removed",
            "freed" => "Freed",
            "backup_title" => "Config backup",
            "saved_to" => "Saved to",
            "backup_err" => "Backup error",
            "restore_title" => "Restore config",
            "restored_from" => "Restored from",
            "err_title" => "Error",
            "archive_title" => "Archive .t2bin",
            "archived_files" => "Compressed to .xz",
            "cache_cleared" => "Cache cleared",
            "launch_err" => "Launch error — Tele2Runner",
            "launch_failed" => "Failed to launch",
            _ => key,
        },
        "it" => match key {
            "bench_title" => "Benchmark unità D:",
            "drives_title" => "Controlla unità",
            "clean_bins" => "Pulizia .t2bin",
            "deleted_files" => "File eliminati",
            "deep_clean" => "Pulizia profonda",
            "junk_deleted" => "File inutili rimossi",
            "freed" => "Spazio liberato",
            "backup_title" => "Backup config",
            "saved_to" => "Salvato in",
            "backup_err" => "Errore backup",
            "restore_title" => "Ripristino config",
            "restored_from" => "Ripristinato da",
            "err_title" => "Errore",
            "archive_title" => "Archivio .t2bin",
            "archived_files" => "Compressi in .xz",
            "cache_cleared" => "Cache pulita",
            "launch_err" => "Errore avvio — Tele2Runner",
            "launch_failed" => "Impossibile avviare",
            _ => key,
        },
        "ja" => match key {
            "bench_title" => "D: ベンチマーク",
            "drives_title" => "ドライブ確認",
            "clean_bins" => ".t2bin 削除",
            "deleted_files" => "削除ファイル数",
            "deep_clean" => "完全清掃",
            "junk_deleted" => "不要ファイル削除",
            "freed" => "解放容量",
            "backup_title" => "設定バックアップ",
            "saved_to" => "保存先",
            "backup_err" => "バックアップエラー",
            "restore_title" => "設定復元",
            "restored_from" => "復元元",
            "err_title" => "エラー",
            "archive_title" => ".t2bin 圧縮",
            "archived_files" => ".xz に圧縮",
            "cache_cleared" => "キャッシュ削除完了",
            "launch_err" => "起動エラー — Tele2Runner",
            "launch_failed" => "起動できませんでした",
            _ => key,
        },
        "zh" => match key {
            "bench_title" => "测速 D: 盘",
            "drives_title" => "检查磁盘",
            "clean_bins" => "清理 .t2bin",
            "deleted_files" => "已删除文件",
            "deep_clean" => "深度清理",
            "junk_deleted" => "已清理垃圾文件",
            "freed" => "释放空间",
            "backup_title" => "配置备份",
            "saved_to" => "已保存到",
            "backup_err" => "备份失败",
            "restore_title" => "恢复配置",
            "restored_from" => "恢复自",
            "err_title" => "错误",
            "archive_title" => "压缩 .t2bin",
            "archived_files" => "已压缩为 .xz",
            "cache_cleared" => "缓存已清空",
            "launch_err" => "启动错误 — Tele2Runner",
            "launch_failed" => "无法启动",
            _ => key,
        },
        "de" => match key {
            "bench_title" => "Benchmark Laufwerk D:",
            "drives_title" => "Laufwerke prüfen",
            "clean_bins" => ".t2bin leeren",
            "deleted_files" => "Gelöschte Dateien",
            "deep_clean" => "Tiefenreinigung",
            "junk_deleted" => "Entfernte Müll-Dateien",
            "freed" => "Freigegeben",
            "backup_title" => "Konfig-Backup",
            "saved_to" => "Gespeichert unter",
            "backup_err" => "Backup-Fehler",
            "restore_title" => "Wiederherstellen",
            "restored_from" => "Wiederhergestellt aus",
            "err_title" => "Fehler",
            "archive_title" => ".t2bin archivieren",
            "archived_files" => "In .xz gepackt",
            "cache_cleared" => "Cache geleert",
            "launch_err" => "Startfehler — Tele2Runner",
            "launch_failed" => "Konnte nicht starten",
            _ => key,
        },
        "fr" => match key {
            "bench_title" => "Benchmark disque D:",
            "drives_title" => "Vérifier disques",
            "clean_bins" => "Vider .t2bin",
            "deleted_files" => "Fichiers supprimés",
            "deep_clean" => "Nettoyage profond",
            "junk_deleted" => "Fichiers inutiles supprimés",
            "freed" => "Espace libéré",
            "backup_title" => "Sauvegarde config",
            "saved_to" => "Enregistré dans",
            "backup_err" => "Erreur de sauvegarde",
            "restore_title" => "Restauration",
            "restored_from" => "Restauré depuis",
            "err_title" => "Erreur",
            "archive_title" => "Archiver .t2bin",
            "archived_files" => "Compressés en .xz",
            "cache_cleared" => "Cache vidé",
            "launch_err" => "Erreur de lancement — Tele2Runner",
            "launch_failed" => "Impossible de lancer",
            _ => key,
        },
        "es" => match key {
            "bench_title" => "Benchmark disco D:",
            "drives_title" => "Revisar discos",
            "clean_bins" => "Limpiar .t2bin",
            "deleted_files" => "Archivos eliminados",
            "deep_clean" => "Limpieza profunda",
            "junk_deleted" => "Basura eliminada",
            "freed" => "Espacio liberado",
            "backup_title" => "Copia de config",
            "saved_to" => "Guardado en",
            "backup_err" => "Error de copia",
            "restore_title" => "Restaurar config",
            "restored_from" => "Restaurado desde",
            "err_title" => "Error",
            "archive_title" => "Archivar .t2bin",
            "archived_files" => "Comprimidos a .xz",
            "cache_cleared" => "Caché limpiada",
            "launch_err" => "Error al iniciar — Tele2Runner",
            "launch_failed" => "No se pudo iniciar",
            _ => key,
        },
        "uk" => match key {
            "bench_title" => "Бенчмарк диска D:",
            "drives_title" => "Перевірка дисків",
            "clean_bins" => "Очищення .t2bin",
            "deleted_files" => "Видалено файлів",
            "deep_clean" => "Глибока очистка",
            "junk_deleted" => "Видалено сміття",
            "freed" => "Звільнено",
            "backup_title" => "Бекап конфігу",
            "saved_to" => "Збережено",
            "backup_err" => "Помилка бекапу",
            "restore_title" => "Відновлення",
            "restored_from" => "Відновлено з",
            "err_title" => "Помилка",
            "archive_title" => "Архівація .t2bin",
            "archived_files" => "Стиснуто в .xz",
            "cache_cleared" => "Кеш очищено",
            "launch_err" => "Помилка запуску — Tele2Runner",
            "launch_failed" => "Не вдалося запустити",
            _ => key,
        },
        other => if let Some(s) = crate::i18n::tr_runner_ext(other, key) { s } else { match key {
            "bench_title" => "Бенчмарк диска D:",
            "drives_title" => "Проверка дисков",
            "clean_bins" => "Очистка .t2bin",
            "deleted_files" => "Удалено файлов",
            "deep_clean" => "Глубокая очистка",
            "junk_deleted" => "Удалено мусорных файлов",
            "freed" => "Освобождено",
            "backup_title" => "Бэкап конфига",
            "saved_to" => "Сохранено",
            "backup_err" => "Ошибка бэкапа",
            "restore_title" => "Восстановление",
            "restored_from" => "Восстановлено из",
            "err_title" => "Ошибка",
            "archive_title" => "Архивация .t2bin",
            "archived_files" => "Сжато файлов в .xz",
            "cache_cleared" => "Кэш очищен",
            "launch_err" => "Ошибка запуска — Tele2Runner",
            "launch_failed" => "Не удалось запустить",
            _ => key,
        } },
    }
}


pub const GITHUB_REPO: &str = "Tele2Runner-Team/Tele2Runner";
pub const APP_SEMVER: &str = "1.2.0";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_tag: String,
    pub release_name: String,
    pub html_url: String,
    pub is_prerelease: bool,
    pub has_update: bool,
    pub asset_name: String,
    pub asset_url: String,
}

/// Parses versions like "v1.0.0", "1.0.0", "1.0.0-rc.1", "1.0.0".
/// Returns (major, minor, patch, stage_rank, pre_num) where:
/// dev=0, alpha=1, beta=2, rc=3, stable=4.
pub fn parse_semver(raw: &str) -> (u32, u32, u32, u32, u32) {
    let s = raw.trim().trim_start_matches('v').trim_start_matches('V').to_lowercase();
    let normalized = s.replace(' ', "-");
    let (core, pre) = match normalized.split_once('-') {
        Some((c, p)) => (c, p),
        None => (normalized.as_str(), ""),
    };
    let mut nums = core
        .split('.')
        .filter_map(|part| part.trim().parse::<u32>().ok());
    let major = nums.next().unwrap_or(0);
    let minor = nums.next().unwrap_or(0);
    let patch = nums.next().unwrap_or(0);

    let (stage, pre_num) = if pre.is_empty() {
        (4u32, 0u32)
    } else {
        let st = if pre.contains("rc") {
            3
        } else if pre.contains("beta") {
            2
        } else if pre.contains("alpha") {
            1
        } else {
            0
        };
        let mut digits = String::new();
        for ch in pre.chars().rev() {
            if ch.is_ascii_digit() {
                digits.push(ch);
            } else if !digits.is_empty() {
                break;
            }
        }
        let pn = digits.chars().rev().collect::<String>().parse::<u32>().unwrap_or(0);
        (st, pn)
    };
    (major, minor, patch, stage, pre_num)
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    parse_semver(candidate) > parse_semver(current)
}

pub fn tr_update<'a>(lang: &str, key: &'a str) -> &'a str {
    match lang {
        "en" => match key {
            "btn_check" => "Check updates",
            "title" => "Tele2Runner — Updates",
            "up_to_date" => "You are using the latest version!",
            "available" => "A new version is available on GitHub!",
            "current" => "Current",
            "latest" => "Latest",
            "prerelease" => "Pre-release",
            "stable" => "Stable",
            "open_q" => "Open the GitHub release page in your browser?",
            "err_net" => "Could not check GitHub for updates",
            "no_rel" => "No releases found on GitHub yet.",
            _ => key,
        },
        "it" => match key {
            "btn_check" => "Controlla aggiornamenti",
            "title" => "Tele2Runner — Aggiornamenti",
            "up_to_date" => "Stai già usando l'ultima versione!",
            "available" => "Nuova versione disponibile su GitHub!",
            "current" => "Attuale",
            "latest" => "Ultima",
            "prerelease" => "Pre-release",
            "stable" => "Stabile",
            "open_q" => "Aprire la pagina della release su GitHub?",
            "err_net" => "Impossibile verificare gli aggiornamenti su GitHub",
            "no_rel" => "Nessuna release trovata su GitHub.",
            _ => key,
        },
        "ja" => match key {
            "btn_check" => "更新を確認",
            "title" => "Tele2Runner — アップデート",
            "up_to_date" => "最新バージョンを使用中です！",
            "available" => "GitHub に新しいバージョンがあります！",
            "current" => "現在",
            "latest" => "最新",
            "prerelease" => "プレリリース",
            "stable" => "安定版",
            "open_q" => "GitHub のリリースページをブラウザで開きますか？",
            "err_net" => "GitHub から更新を確認できませんでした",
            "no_rel" => "GitHub にリリースが見つかりませんでした。",
            _ => key,
        },
        "zh" => match key {
            "btn_check" => "检查更新",
            "title" => "Tele2Runner — 更新检查",
            "up_to_date" => "当前已是最新版本！",
            "available" => "GitHub 上有新版本可用！",
            "current" => "当前版本",
            "latest" => "最新版本",
            "prerelease" => "预发布版",
            "stable" => "正式版",
            "open_q" => "是否在浏览器中打开 GitHub 发布页面？",
            "err_net" => "无法连接到 GitHub 检查更新",
            "no_rel" => "在 GitHub 上未找到任何发布版本。",
            _ => key,
        },
        "de" => match key {
            "btn_check" => "Nach Updates suchen",
            "title" => "Tele2Runner — Updates",
            "up_to_date" => "Du nutzt bereits die neueste Version!",
            "available" => "Eine neue Version ist auf GitHub verfügbar!",
            "current" => "Aktuell",
            "latest" => "Neueste",
            "prerelease" => "Vorabversion",
            "stable" => "Stabil",
            "open_q" => "GitHub-Release-Seite im Browser öffnen?",
            "err_net" => "Konnte GitHub nicht auf Updates prüfen",
            "no_rel" => "Noch keine Releases auf GitHub gefunden.",
            _ => key,
        },
        "fr" => match key {
            "btn_check" => "Vérifier les mises à jour",
            "title" => "Tele2Runner — Mises à jour",
            "up_to_date" => "Vous utilisez déjà la dernière version !",
            "available" => "Une nouvelle version est disponible sur GitHub !",
            "current" => "Actuelle",
            "latest" => "Dernière",
            "prerelease" => "Pré-version",
            "stable" => "Stable",
            "open_q" => "Ouvrir la page de release GitHub dans le navigateur ?",
            "err_net" => "Impossible de vérifier les mises à jour sur GitHub",
            "no_rel" => "Aucune release trouvée sur GitHub.",
            _ => key,
        },
        "es" => match key {
            "btn_check" => "Buscar actualizaciones",
            "title" => "Tele2Runner — Actualizaciones",
            "up_to_date" => "¡Ya usas la última versión!",
            "available" => "¡Hay una nueva versión disponible en GitHub!",
            "current" => "Actual",
            "latest" => "Última",
            "prerelease" => "Pre-release",
            "stable" => "Estable",
            "open_q" => "¿Abrir la página de release en GitHub?",
            "err_net" => "No se pudo comprobar actualizaciones en GitHub",
            "no_rel" => "No se encontraron releases en GitHub.",
            _ => key,
        },
        "uk" => match key {
            "btn_check" => "Перевірити оновлення",
            "title" => "Tele2Runner — Оновлення",
            "up_to_date" => "У вас встановлена найновіша версія!",
            "available" => "На GitHub доступна нова версія!",
            "current" => "Поточна",
            "latest" => "Остання",
            "prerelease" => "Pre-release",
            "stable" => "Стабільна",
            "open_q" => "Відкрити сторінку релізу на GitHub у браузері?",
            "err_net" => "Не вдалося перевірити оновлення на GitHub",
            "no_rel" => "На GitHub ще немає релізів.",
            _ => key,
        },
        other => if let Some(s) = crate::i18n::tr_update_ext(other, key) { s } else { match key {
            "btn_check" => "Проверить обновления",
            "title" => "Tele2Runner — Обновления",
            "up_to_date" => "У вас установлена последняя версия!",
            "available" => "На GitHub доступна новая версия!",
            "current" => "Текущая",
            "latest" => "Последняя",
            "prerelease" => "Pre-release",
            "stable" => "Стабильная",
            "open_q" => "Открыть страницу релиза на GitHub в браузере?",
            "err_net" => "Не удалось проверить обновления на GitHub",
            "no_rel" => "На GitHub пока нет релизов.",
            _ => key,
        } },
    }
}

pub fn open_url_in_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = url;
    }
}

pub fn check_github_updates(include_prerelease: bool) -> Result<UpdateInfo, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let url = format!("https://api.github.com/repos/{}/releases", GITHUB_REPO);
        let filter = if include_prerelease {
            "$r = $all | Where-Object { -not $_.draft } | Select-Object -First 1"
        } else {
            "$r = $all | Where-Object { -not $_.draft -and -not $_.prerelease } | Select-Object -First 1"
        };
        let ps = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $h = @{{'User-Agent'='Tele2Runner-Updater'}}; \
             $all = Invoke-RestMethod -Uri '{}' -Headers $h -TimeoutSec 12; \
             {}; \
             if (-not $r) {{ Write-Output 'NONE'; exit 0 }}; \
             $a = $r.assets | Where-Object {{ $_.name -like '*.py' -or $_.name -like '*.zip' }} | Select-Object -First 1; \
             $an = if ($a) {{ $a.name }} else {{ '' }}; \
             $au = if ($a) {{ $a.browser_download_url }} else {{ '' }}; \
             Write-Output ($r.tag_name + '|' + $r.name + '|' + $r.html_url + '|' + $r.prerelease + '|' + $an + '|' + $au)",
            url, filter
        );
        let out = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() { "PowerShell HTTP request failed".to_string() } else { err });
        }
        let line = String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or("").trim().to_string();
        if line.is_empty() || line == "NONE" {
            return Err("NONE".to_string());
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 4 {
            return Err("Invalid GitHub API response".to_string());
        }
        let latest_tag = parts[0].trim().to_string();
        let release_name = parts[1].trim().to_string();
        let html_url = parts[2].trim().to_string();
        let is_prerelease = parts[3].trim().eq_ignore_ascii_case("true");
        let asset_name = parts.get(4).map(|s| s.trim().to_string()).unwrap_or_default();
        let asset_url = parts.get(5).map(|s| s.trim().to_string()).unwrap_or_default();
        let has_update = is_newer_version(APP_SEMVER, &latest_tag);
        Ok(UpdateInfo {
            current_version: APP_SEMVER.to_string(),
            latest_tag,
            release_name,
            html_url,
            is_prerelease,
            has_update,
            asset_name,
            asset_url,
        })
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = include_prerelease;
        Err("Update checker requires Windows".to_string())
    }
}

pub fn format_update_message(info: &UpdateInfo, lang: &str) -> String {
    let kind = if info.is_prerelease { tr_update(lang, "prerelease") } else { tr_update(lang, "stable") };
    let mut msg = format!(
        "{}\n\n{}: v{}\n{}: {} ({})",
        if info.has_update { tr_update(lang, "available") } else { tr_update(lang, "up_to_date") },
        tr_update(lang, "current"),
        info.current_version,
        tr_update(lang, "latest"),
        info.latest_tag,
        kind
    );
    if !info.asset_name.is_empty() {
        msg.push_str(&format!("\nAsset: {}", info.asset_name));
    }
    if info.has_update {
        msg.push_str(&format!("\n\n{}", tr_update(lang, "open_q")));
    }
    msg
}

impl Default for Config {
    fn default() -> Self {
        let base = install_dir();
        Self {
            virtual_drive: "Z:".to_string(),
            cache_dir: base.join("Cache"),
            bin_dir: base.join("BinCache"),
            use_compressed_bin: true,
            bin_compression: "fast".to_string(),
            smart_skip_unity: true,
            archive_bin_after_exit: false,
            bin_ttl_hours: 8,
            max_bin_file_mb: 250,
            pinned_games: Vec::new(),
            language: "ru".to_string(),
            theme: "Telegram".to_string(),
            font_family: "Segoe UI".to_string(),
            font_size: 9,
            wait_title: "Пожалуйста, подождите…".to_string(),
            show_percent_in_title: true,
            skip_ui_if_cached: true,
            auto_check_updates: true,
            check_mode: "size_mtime".to_string(),
            copy_workshop_dlls: true,
            close_steam_window: true,
            window_topmost: true,
            cleanup_on_exit: false,
            sync_back_to_vdrive: true,
            ignore_temp_sync_back: true,
            autostart: false,
            beep_on_done: false,
            open_cache_on_error: false,
            process_priority: "normal".to_string(),
            worker_threads: 0,
            min_free_gb: 2,
            chunk_mb: 4,
            launch_delay_sec: 0,
            show_speed: true,
            show_eta: true,
            enable_logging: true,
            verbose_logging: false,
            log_max_mb: 2,
        }
    }
}

pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn parse_flat_json(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw_line in text.lines() {
        let line = raw_line.trim().trim_end_matches(',');
        if !line.starts_with('"') {
            continue;
        }
        if let Some(colon_pos) = line.find(':') {
            let key = line[..colon_pos].trim().trim_matches('"').to_string();
            let val_raw = line[colon_pos + 1..].trim();
            if val_raw.starts_with('[') || val_raw.starts_with('{') {
                continue;
            }
            let val = if val_raw.starts_with('"') && val_raw.ends_with('"') && val_raw.len() >= 2 {
                val_raw[1..val_raw.len() - 1]
                    .replace("\\\\", "\\")
                    .replace("\\\"", "\"")
                    .replace("\\n", "\n")
                    .replace("\\r", "")
            } else {
                val_raw.to_string()
            };
            map.insert(key, val);
        }
    }
    map
}

fn parse_pinned_games(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(pos) = text.find("\"pinned_games\"") else { return out; };
    let rest = &text[pos..];
    let Some(start) = rest.find('[') else { return out; };
    let Some(end) = rest[start..].find(']') else { return out; };
    let slice = &rest[start + 1..start + end];
    for part in slice.split(',') {
        let cleaned = part.trim().trim_matches('"').trim().to_string();
        if !cleaned.is_empty() {
            out.push(cleaned);
        }
    }
    out
}

pub fn load_config() -> Config {
    let mut cfg = Config::default();
    let Ok(text) = fs::read_to_string(config_path()) else {
        return cfg;
    };
    let map = parse_flat_json(&text);
    cfg.pinned_games = parse_pinned_games(&text);

    macro_rules! get_str {
        ($k:expr, $field:expr) => {
            if let Some(v) = map.get($k) {
                if !v.is_empty() { $field = v.clone(); }
            }
        };
    }
    macro_rules! get_bool {
        ($k:expr, $field:expr) => {
            if let Some(v) = map.get($k) {
                $field = v.eq_ignore_ascii_case("true");
            }
        };
    }

    get_str!("language", cfg.language);
    get_str!("virtual_drive", cfg.virtual_drive);
    if let Some(v) = map.get("cache_dir") { if !v.is_empty() { cfg.cache_dir = PathBuf::from(v); } }
    if let Some(v) = map.get("bin_dir") { if !v.is_empty() { cfg.bin_dir = PathBuf::from(v); } }
    get_str!("bin_compression", cfg.bin_compression);
    get_str!("theme", cfg.theme);
    get_str!("font_family", cfg.font_family);
    get_str!("wait_title", cfg.wait_title);
    get_str!("check_mode", cfg.check_mode);
    get_str!("process_priority", cfg.process_priority);

    get_bool!("use_compressed_bin", cfg.use_compressed_bin);
    get_bool!("smart_skip_unity", cfg.smart_skip_unity);
    get_bool!("archive_bin_after_exit", cfg.archive_bin_after_exit);
    get_bool!("show_percent_in_title", cfg.show_percent_in_title);
    get_bool!("skip_ui_if_cached", cfg.skip_ui_if_cached);
    get_bool!("auto_check_updates", cfg.auto_check_updates);
    get_bool!("copy_workshop_dlls", cfg.copy_workshop_dlls);
    get_bool!("close_steam_window", cfg.close_steam_window);
    get_bool!("window_topmost", cfg.window_topmost);
    get_bool!("cleanup_on_exit", cfg.cleanup_on_exit);
    get_bool!("sync_back_to_vdrive", cfg.sync_back_to_vdrive);
    get_bool!("ignore_temp_sync_back", cfg.ignore_temp_sync_back);
    get_bool!("autostart", cfg.autostart);
    get_bool!("beep_on_done", cfg.beep_on_done);
    get_bool!("open_cache_on_error", cfg.open_cache_on_error);
    get_bool!("show_speed", cfg.show_speed);
    get_bool!("show_eta", cfg.show_eta);
    get_bool!("enable_logging", cfg.enable_logging);
    get_bool!("verbose_logging", cfg.verbose_logging);

    if let Some(v) = map.get("font_size").and_then(|s| s.parse::<i32>().ok()) { cfg.font_size = v.clamp(7, 18); }
    if let Some(v) = map.get("bin_ttl_hours").and_then(|s| s.parse::<u64>().ok()) { cfg.bin_ttl_hours = v; }
    if let Some(v) = map.get("max_bin_file_mb").and_then(|s| s.parse::<u64>().ok()) { cfg.max_bin_file_mb = v.max(1); }
    if let Some(v) = map.get("worker_threads").and_then(|s| s.parse::<u32>().ok()) { cfg.worker_threads = v; }
    if let Some(v) = map.get("min_free_gb").and_then(|s| s.parse::<u64>().ok()) { cfg.min_free_gb = v; }
    if let Some(v) = map.get("chunk_mb").and_then(|s| s.parse::<usize>().ok()) { cfg.chunk_mb = v.clamp(1, 64); }
    if let Some(v) = map.get("launch_delay_sec").and_then(|s| s.parse::<u64>().ok()) { cfg.launch_delay_sec = v; }
    if let Some(v) = map.get("log_max_mb").and_then(|s| s.parse::<u64>().ok()) { cfg.log_max_mb = v.max(1); }
    cfg
}

pub fn save_config(cfg: &Config) -> Result<(), String> {
    let pinned_json = cfg
        .pinned_games
        .iter()
        .map(|s| format!("\"{}\"", escape_json_str(s)))
        .collect::<Vec<_>>()
        .join(", ");

    let json = format!(
        "{{\n\
  \"language\": \"{}\",\n\
  \"virtual_drive\": \"{}\",\n\
  \"cache_dir\": \"{}\",\n\
  \"bin_dir\": \"{}\",\n\
  \"use_compressed_bin\": {},\n\
  \"bin_compression\": \"{}\",\n\
  \"smart_skip_unity\": {},\n\
  \"archive_bin_after_exit\": {},\n\
  \"bin_ttl_hours\": {},\n\
  \"max_bin_file_mb\": {},\n\
  \"pinned_games\": [{}],\n\
  \"theme\": \"{}\",\n\
  \"font_family\": \"{}\",\n\
  \"font_size\": {},\n\
  \"wait_title\": \"{}\",\n\
  \"show_percent_in_title\": {},\n\
  \"skip_ui_if_cached\": {},\n\
  \"auto_check_updates\": {},\n\
  \"check_mode\": \"{}\",\n\
  \"copy_workshop_dlls\": {},\n\
  \"close_steam_window\": {},\n\
  \"window_topmost\": {},\n\
  \"cleanup_on_exit\": {},\n\
  \"sync_back_to_vdrive\": {},\n\
  \"ignore_temp_sync_back\": {},\n\
  \"autostart\": {},\n\
  \"beep_on_done\": {},\n\
  \"open_cache_on_error\": {},\n\
  \"process_priority\": \"{}\",\n\
  \"worker_threads\": {},\n\
  \"min_free_gb\": {},\n\
  \"chunk_mb\": {},\n\
  \"launch_delay_sec\": {},\n\
  \"show_speed\": {},\n\
  \"show_eta\": {},\n\
  \"enable_logging\": {},\n\
  \"verbose_logging\": {},\n\
  \"log_max_mb\": {}\n\
}}\n",
        escape_json_str(&cfg.language),
        escape_json_str(&cfg.virtual_drive),
        escape_json_str(&cfg.cache_dir.to_string_lossy()),
        escape_json_str(&cfg.bin_dir.to_string_lossy()),
        cfg.use_compressed_bin,
        escape_json_str(&cfg.bin_compression),
        cfg.smart_skip_unity,
        cfg.archive_bin_after_exit,
        cfg.bin_ttl_hours,
        cfg.max_bin_file_mb,
        pinned_json,
        escape_json_str(&cfg.theme),
        escape_json_str(&cfg.font_family),
        cfg.font_size,
        escape_json_str(&cfg.wait_title),
        cfg.show_percent_in_title,
        cfg.skip_ui_if_cached,
        cfg.auto_check_updates,
        escape_json_str(&cfg.check_mode),
        cfg.copy_workshop_dlls,
        cfg.close_steam_window,
        cfg.window_topmost,
        cfg.cleanup_on_exit,
        cfg.sync_back_to_vdrive,
        cfg.ignore_temp_sync_back,
        cfg.autostart,
        cfg.beep_on_done,
        cfg.open_cache_on_error,
        escape_json_str(&cfg.process_priority),
        cfg.worker_threads,
        cfg.min_free_gb,
        cfg.chunk_mb,
        cfg.launch_delay_sec,
        cfg.show_speed,
        cfg.show_eta,
        cfg.enable_logging,
        cfg.verbose_logging,
        cfg.log_max_mb,
    );

    if let Some(parent) = config_path().parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(config_path(), json).map_err(|e| e.to_string())?;
    apply_autostart(cfg.autostart);
    Ok(())
}

/// Включает/выключает автозапуск tele2runner_tray.exe через HKCU\...\Run (без консоли).
pub fn apply_autostart(enabled: bool) {
    #[cfg(target_os = "windows")]
    {
        let tray_exe = install_dir().join("tele2runner_tray.exe");
        let reg_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let mut cmd = Command::new("reg");
        if enabled {
            let val = format!("\"{}\"", tray_exe.to_string_lossy());
            cmd.args(["add", reg_key, "/v", "Tele2Runner", "/t", "REG_SZ", "/d", &val, "/f"]);
        } else {
            cmd.args(["delete", reg_key, "/v", "Tele2Runner", "/f"]);
        }
        let _ = hide_console(&mut cmd).status();
    }
    #[cfg(not(target_os = "windows"))]
    let _ = enabled;
}

pub fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn now_nanos() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(42)
}

pub fn today_day_index() -> u64 {
    now_unix() / 86_400
}

pub fn log_line(cfg: &Config, msg: &str) {
    if !cfg.enable_logging {
        return;
    }
    let path = log_path();
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > cfg.log_max_mb * 1024 * 1024 {
            let backup = install_dir().join("tele2runner.log.old");
            let _ = fs::rename(&path, backup);
        }
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[{}] {}", now_unix(), msg);
    }
}

pub fn rand_f64() -> f64 {
    let mut x = now_nanos() as u64;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    x = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    (x as f64) / (u64::MAX as f64)
}

fn load_quotes_split() -> (Vec<String>, Vec<(String, f64)>) {
    let mut normal = Vec::new();
    let mut rare = Vec::new();
    let Ok(content) = fs::read_to_string(quotes_path()) else {
        return (normal, rare);
    };
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((text, chance_raw)) = trimmed.rsplit_once('|') {
            let chance_clean = chance_raw.trim().trim_end_matches('%').replace(',', ".");
            if let Ok(pct) = chance_clean.parse::<f64>() {
                if pct > 0.0 {
                    rare.push((text.trim().to_string(), pct / 100.0));
                    continue;
                }
            }
        }
        normal.push(trimmed.to_string());
    }
    (normal, rare)
}

pub fn get_daily_quote() -> String {
    let today = today_day_index().to_string();
    if let Ok(text) = fs::read_to_string(daily_quote_path()) {
        let map = parse_flat_json(&text);
        if map.get("day").map(|d| d == &today).unwrap_or(false) {
            if let Some(q) = map.get("quote") {
                if !q.is_empty() {
                    return q.clone();
                }
            }
        }
    }
    let (normal, _) = load_quotes_split();
    let quote = if normal.is_empty() {
        "Tele2Runner 1.2.0 Full-Rust: скорость без Python-интерфейса!".to_string()
    } else {
        let idx = (today_day_index() as usize) % normal.len();
        normal[idx].clone()
    };
    let json = format!("{{\n  \"day\": \"{}\",\n  \"quote\": \"{}\"\n}}\n", today, escape_json_str(&quote));
    let _ = fs::write(daily_quote_path(), json);
    quote
}

pub fn read_quote_clicks() -> (u64, u64) {
    let Ok(text) = fs::read_to_string(stats_path()) else { return (0, 0); };
    let map = parse_flat_json(&text);
    let clicks = map.get("quote_clicks").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let rares = map.get("rare_count").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    (clicks, rares)
}

fn record_quote_click(quote: &str, is_rare: bool) {
    let (mut clicks, mut rares) = read_quote_clicks();
    clicks += 1;
    if is_rare {
        rares += 1;
    }
    let last_rare = if is_rare {
        quote.to_string()
    } else {
        fs::read_to_string(stats_path())
            .ok()
            .and_then(|t| parse_flat_json(&t).get("last_rare").cloned())
            .unwrap_or_default()
    };
    let json = format!(
        "{{\n  \"quote_clicks\": {},\n  \"rare_count\": {},\n  \"last_rare\": \"{}\"\n}}\n",
        clicks, rares, escape_json_str(&last_rare)
    );
    let _ = fs::write(stats_path(), json);
}

pub fn roll_quote() -> (String, bool) {
    let (normal, rare) = load_quotes_split();
    let mut r = rand_f64();
    for (q, prob) in &rare {
        if r < *prob {
            record_quote_click(q, true);
            return (q.clone(), true);
        }
        r -= *prob;
    }
    let q = if normal.is_empty() {
        "Tele2Runner 1.2.0 Full-Rust готов к запуску!".to_string()
    } else {
        let idx = ((rand_f64() * normal.len() as f64) as usize).min(normal.len() - 1);
        normal[idx].clone()
    };
    record_quote_click(&q, false);
    (q, false)
}

pub fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB { format!("{:.2} ГБ", b / GB) }
    else if b >= MB { format!("{:.2} МБ", b / MB) }
    else if b >= KB { format!("{:.1} КБ", b / KB) }
    else { format!("{} Б", bytes) }
}

pub fn format_eta(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    if m > 0 { format!("{:02}:{:02}", m, s) } else { format!("00:{:02}", s) }
}

pub fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return; };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() { collect_files(&p, out); }
        else if p.is_file() { out.push(p); }
    }
}

pub fn dir_size(dir: &Path) -> u64 {
    let mut files = Vec::new();
    collect_files(dir, &mut files);
    files.into_iter().filter_map(|p| fs::metadata(p).ok().map(|m| m.len())).sum()
}

pub fn is_pinned(path: &Path, cfg: &Config) -> bool {
    let name = path.to_string_lossy().to_lowercase();
    cfg.pinned_games.iter().any(|p| !p.is_empty() && name.contains(&p.to_lowercase()))
}

pub fn cleanup_expired_bins(cfg: &Config) -> usize {
    if cfg.bin_ttl_hours == 0 || !cfg.bin_dir.is_dir() {
        return 0;
    }
    let max_age_secs = cfg.bin_ttl_hours * 3600;
    let now = SystemTime::now();
    let mut files = Vec::new();
    collect_files(&cfg.bin_dir, &mut files);
    let mut removed = 0usize;

    for f in files {
        let low = f.file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !(low.ends_with(".t2bin") || low.ends_with(".t2bin.xz")) {
            continue;
        }
        if is_pinned(&f, cfg) {
            continue;
        }
        let Ok(meta) = fs::metadata(&f) else { continue; };
        let Ok(modified) = meta.modified() else { continue; };
        let Ok(age) = now.duration_since(modified) else { continue; };
        if age.as_secs() > max_age_secs && fs::remove_file(&f).is_ok() {
            removed += 1;
            log_line(cfg, &format!("TTL CLEAN: удалён устаревший {}", f.display()));
        }
    }
    removed
}

#[cfg(target_os = "windows")]
pub fn hide_console(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000)
}

#[cfg(not(target_os = "windows"))]
pub fn hide_console(cmd: &mut Command) -> &mut Command {
    cmd
}

#[cfg(target_os = "windows")]
pub fn show_popup(title: &str, text: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, u_type: u32) -> i32;
    }
    let w_text: Vec<u16> = OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let w_title: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(null_mut(), w_text.as_ptr(), w_title.as_ptr(), 0x0000_0040);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn show_popup(title: &str, text: &str) {
    println!("[{}] {}", title, text);
}

#[cfg(target_os = "windows")]
pub fn close_steam_window_to_tray(cfg: &Config) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> *mut core::ffi::c_void;
        fn PostMessageW(hwnd: *mut core::ffi::c_void, msg: u32, w: usize, l: isize) -> i32;
    }
    const WM_CLOSE: u32 = 0x0010;
    let w_title: Vec<u16> = OsStr::new("Steam").encode_wide().chain(Some(0)).collect();
    unsafe {
        let hwnd = FindWindowW(core::ptr::null(), w_title.as_ptr());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
            log_line(cfg, "CLOSE STEAM: отправлен WM_CLOSE главному окну Steam.");
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn close_steam_window_to_tray(_cfg: &Config) {}

pub fn beep_done() {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn Beep(dwFreq: u32, dwDuration: u32) -> i32;
        }
        unsafe {
            Beep(880, 90);
            Beep(1174, 120);
        }
    }
}

pub fn decompress_xz_if_needed(xz_path: &Path, cfg: &Config) -> bool {
    if !xz_path.is_file() {
        return false;
    }
    let xz_str = xz_path.to_string_lossy().to_string();
    let mut c_xz = Command::new("xz");
    c_xz.args(["-d", "-f", &xz_str]);
    let ok_xz = hide_console(&mut c_xz).status().map(|s| s.success()).unwrap_or(false);
    if ok_xz {
        log_line(cfg, &format!("DECOMPRESSED (xz): {}", xz_str));
        return true;
    }
    let py_code = format!(
        "import lzma, os, shutil; src=r'{}'; dst=src[:-3]; \
         f_in=lzma.open(src,'rb'); f_out=open(dst,'wb'); \
         shutil.copyfileobj(f_in,f_out,4*1024*1024); f_in.close(); f_out.close(); os.remove(src)",
        xz_str.replace('\'', "''")
    );
    let mut c_py = Command::new("python");
    c_py.args(["-c", &py_code]);
    let ok_py = hide_console(&mut c_py).status().map(|s| s.success()).unwrap_or(false);
    if ok_py {
        log_line(cfg, &format!("DECOMPRESSED (py-lzma): {}", xz_str));
    }
    ok_py
}

pub fn archive_all_bins(cfg: &Config) -> usize {
    let mut files = Vec::new();
    collect_files(&cfg.bin_dir, &mut files);
    let bins: Vec<PathBuf> = files
        .into_iter()
        .filter(|p| p.extension().map(|e| e.eq_ignore_ascii_case("t2bin")).unwrap_or(false))
        .collect();
    let mut done = 0usize;
    for bin in bins {
        let bin_str = bin.to_string_lossy().to_string();
        let xz_path = format!("{}.xz", bin_str);
        let mut c_xz = Command::new("xz");
        c_xz.args(["-z", "-T0", "-3", &bin_str]);
        if hide_console(&mut c_xz).status().map(|s| s.success()).unwrap_or(false) {
            log_line(cfg, &format!("ARCHIVED (xz): {}", xz_path));
            done += 1;
            continue;
        }
        let py_code = format!(
            "import lzma, os, shutil; src=r'{}'; dst=src+'.xz'; \
             f_in=open(src,'rb'); f_out=lzma.open(dst,'wb',preset=3); \
             shutil.copyfileobj(f_in,f_out,4*1024*1024); f_in.close(); f_out.close(); os.remove(src)",
            bin_str.replace('\'', "''")
        );
        let mut c_py = Command::new("python");
        c_py.args(["-c", &py_code]);
        if hide_console(&mut c_py).status().map(|s| s.success()).unwrap_or(false) {
            log_line(cfg, &format!("ARCHIVED (py-lzma): {}", xz_path));
            done += 1;
        }
    }
    done
}

pub fn format_stats_summary(cfg: &Config) -> String {
    let cache_sz = dir_size(&cfg.cache_dir);
    let bin_sz = dir_size(&cfg.bin_dir);
    let (clicks, rares) = read_quote_clicks();
    format!(
        "Tele2Runner 1.2.0 Full-Rust Ultimate\n\n\
         Виртуальный диск: {}\n\
         Cache: {} ({})\n\
         BinCache: {} ({})\n\
         TTL BinCache: {} ч.\n\
         Кликов по цитатам: {}\n\
         Поймано редких дропов: {}",
        cfg.virtual_drive,
        human_size(cache_sz),
        cfg.cache_dir.display(),
        human_size(bin_sz),
        cfg.bin_dir.display(),
        cfg.bin_ttl_hours,
        clicks,
        rares
    )
}

pub fn clear_all_bins(cfg: &Config) -> usize {
    let mut files = Vec::new();
    collect_files(&cfg.bin_dir, &mut files);
    let mut removed = 0usize;
    for f in files {
        let low = f.file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        if low.ends_with(".t2bin") || low.ends_with(".t2bin.xz") {
            if fs::remove_file(&f).is_ok() {
                removed += 1;
            }
        }
    }
    log_line(cfg, &format!("CLEAN-BINS: удалено файлов .t2bin/.xz: {}", removed));
    removed
}

pub fn clear_log_file() -> bool {
    let p = log_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&p, "").is_ok()
}

pub fn benchmark_cache_disk(cfg: &Config) -> String {
    use std::io::{Read, Write};
    use std::time::Instant;

    let _ = fs::create_dir_all(&cfg.cache_dir);
    let tmp = cfg.cache_dir.join(".t2_bench.tmp");
    let total_mb: usize = 64;
    let block = vec![0x5Au8; 1024 * 1024];

    let t_w = Instant::now();
    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        for _ in 0..total_mb {
            f.write_all(&block)?;
        }
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return format!("Ошибка записи при бенчмарке ({}): {}", tmp.display(), e);
    }
    let w_sec = t_w.elapsed().as_secs_f64().max(0.001);
    let w_speed = total_mb as f64 / w_sec;

    let mut rbuf = vec![0u8; 1024 * 1024];
    let t_r = Instant::now();
    let mut bytes_read: u64 = 0;
    let read_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::open(&tmp)?;
        loop {
            let n = f.read(&mut rbuf)?;
            if n == 0 {
                break;
            }
            bytes_read += n as u64;
        }
        Ok(())
    })();
    let _ = fs::remove_file(&tmp);
    if let Err(e) = read_res {
        return format!("Ошибка чтения при бенчмарке: {}", e);
    }
    let r_sec = t_r.elapsed().as_secs_f64().max(0.001);
    let r_speed = (bytes_read as f64 / (1024.0 * 1024.0)) / r_sec;

    let msg = format!(
        "Бенчмарк диска ({} МБ, {})\n\nЗапись: {:.1} МБ/с ({:.2} сек)\nЧтение: {:.1} МБ/с ({:.2} сек)",
        total_mb,
        cfg.cache_dir.display(),
        w_speed,
        w_sec,
        r_speed,
        r_sec
    );
    log_line(cfg, &format!("BENCH: write={:.1} MB/s, read={:.1} MB/s", w_speed, r_speed));
    msg
}

#[cfg(target_os = "windows")]
fn free_space_for(path_str: &str) -> Option<(u64, u64)> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            lpDirectoryName: *const u16,
            lpFreeBytesAvailable: *mut u64,
            lpTotalNumberOfBytes: *mut u64,
            lpTotalNumberOfFreeBytes: *mut u64,
        ) -> i32;
    }
    let w: Vec<u16> = OsStr::new(path_str).encode_wide().chain(Some(0)).collect();
    let mut avail: u64 = 0;
    let mut total: u64 = 0;
    let mut free: u64 = 0;
    let ok = unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) };
    if ok != 0 {
        Some((avail, total))
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
fn free_space_for(_path_str: &str) -> Option<(u64, u64)> {
    None
}

pub fn check_drives_status(cfg: &Config) -> String {
    let v = cfg.virtual_drive.trim().trim_end_matches('\\');
    let v_root = if v.is_empty() { "Z:\\".to_string() } else { format!("{}\\", v) };
    let mut lines = Vec::new();
    lines.push("Состояние дисков и папок Tele2Runner:".to_string());
    lines.push(String::new());
    for drv in ["C:\\", "D:\\", v_root.as_str()] {
        let p = Path::new(drv);
        if p.exists() {
            if let Some((avail, total)) = free_space_for(drv) {
                lines.push(format!("• {} — доступен (свободно {} из {})", drv, human_size(avail), human_size(total)));
            } else {
                lines.push(format!("• {} — доступен", drv));
            }
        } else {
            lines.push(format!("• {} — не найден / отключён", drv));
        }
    }
    lines.push(String::new());
    lines.push(format!("• Cache: {} ({})", cfg.cache_dir.display(), human_size(dir_size(&cfg.cache_dir))));
    lines.push(format!("• BinCache: {} ({})", cfg.bin_dir.display(), human_size(dir_size(&cfg.bin_dir))));
    lines.join("\n")
}

#[cfg(target_os = "windows")]
pub fn copy_text_to_clipboard(text: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{copy_nonoverlapping, null_mut};

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;

    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: *mut core::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(uFormat: u32, hMem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> *mut core::ffi::c_void;
        fn GlobalLock(hMem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn GlobalUnlock(hMem: *mut core::ffi::c_void) -> i32;
    }

    let wide: Vec<u16> = OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let byte_len = wide.len() * 2;
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            CloseClipboard();
            return false;
        }
        copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        GlobalUnlock(hmem);
        let ok = !SetClipboardData(CF_UNICODETEXT, hmem).is_null();
        CloseClipboard();
        ok
    }
}

#[cfg(not(target_os = "windows"))]
pub fn copy_text_to_clipboard(_text: &str) -> bool {
    false
}

pub fn backups_dir() -> PathBuf {
    install_dir().join("backups")
}

pub fn deep_clean_cache(cfg: &Config) -> (usize, u64) {
    let junk_exts = [".tmp", ".temp", ".bak", ".lock", ".part", ".crdownload"];
    let mut files = Vec::new();
    collect_files(&cfg.cache_dir, &mut files);
    let mut removed = 0usize;
    let mut freed = 0u64;
    for f in files {
        let low = f.file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        if low == ".t2_bench.tmp" || junk_exts.iter().any(|e| low.ends_with(e)) {
            let sz = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&f).is_ok() {
                removed += 1;
                freed += sz;
            }
        }
    }
    log_line(cfg, &format!("DEEP-CLEAN: удалено {} файлов, освобождено {}", removed, human_size(freed)));
    (removed, freed)
}

pub fn backup_config_file() -> Result<PathBuf, String> {
    let src = config_path();
    if !src.is_file() {
        return Err("Файл config.json ещё не создан.".to_string());
    }
    let dir = backups_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dst = dir.join(format!("config_backup_{}.json", ts));
    fs::copy(&src, &dst).map_err(|e| e.to_string())?;
    Ok(dst)
}

pub fn restore_latest_backup() -> Result<PathBuf, String> {
    let dir = backups_dir();
    let rd = fs::read_dir(&dir).map_err(|_| "Папка backups не найдена.".to_string())?;
    let mut items: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().starts_with("config_backup_") && n.to_string_lossy().ends_with(".json"))
                .unwrap_or(false)
        })
        .collect();
    items.sort();
    let latest = items.pop().ok_or_else(|| "Нет сохранённых бэкапов в backups/.".to_string())?;
    fs::copy(&latest, config_path()).map_err(|e| e.to_string())?;
    Ok(latest)
}

pub fn read_log_tail(max_lines: usize) -> String {
    let p = log_path();
    let Ok(text) = fs::read_to_string(&p) else {
        return "Лог-файл пока пуст или не создан.".to_string();
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return "Лог-файл пуст.".to_string();
    }
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\r\n")
}

pub fn kill_steam_tree() {
    for exe in ["steam.exe", "steamwebhelper.exe", "steamservice.exe"] {
        let mut c = Command::new("taskkill");
        c.args(["/F", "/T", "/IM", exe]);
        let _ = hide_console(&mut c).status();
    }
}

pub fn restart_explorer() {
    let mut c = Command::new("taskkill");
    c.args(["/F", "/IM", "explorer.exe"]);
    let _ = hide_console(&mut c).status();
    let _ = Command::new("explorer.exe").spawn();
}

pub fn dashboard_status_line(cfg: &Config) -> String {
    let c_sz = human_size(dir_size(&cfg.cache_dir));
    let b_sz = human_size(dir_size(&cfg.bin_dir));
    let v = cfg.virtual_drive.trim().trim_end_matches('\\');
    let v_root = if v.is_empty() { "Z:\\".to_string() } else { format!("{}\\", v) };
    let z_ok = if Path::new(&v_root).exists() { "OK" } else { "OFF" };
    let d_free = free_space_for("D:\\")
        .map(|(a, _)| human_size(a))
        .unwrap_or_else(|| "?".to_string());
    let free_word = crate::i18n::find_language(&cfg.language).free_word;
    format!("Cache: {} | BinCache: {} | D: {} {} | {}: {}", c_sz, b_sz, free_word, d_free, v_root, z_ok)
}

#[cfg(target_os = "windows")]
pub fn apply_process_priority(child: &std::process::Child, priority: &str) {
    use std::os::windows::io::AsRawHandle;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    const NORMAL_PRIORITY_CLASS: u32 = 0x0000_0020;
    const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;
    const HIGH_PRIORITY_CLASS: u32 = 0x0000_0080;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetPriorityClass(hProcess: *mut core::ffi::c_void, dwPriorityClass: u32) -> i32;
    }

    let cls = match priority.to_lowercase().as_str() {
        "below_normal" => BELOW_NORMAL_PRIORITY_CLASS,
        "above_normal" => ABOVE_NORMAL_PRIORITY_CLASS,
        "high" => HIGH_PRIORITY_CLASS,
        _ => NORMAL_PRIORITY_CLASS,
    };
    let h = child.as_raw_handle() as *mut core::ffi::c_void;
    if !h.is_null() {
        unsafe { let _ = SetPriorityClass(h, cls); }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_process_priority(_child: &std::process::Child, _priority: &str) {}
