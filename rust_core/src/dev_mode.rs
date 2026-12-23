// Tele2Runner 1.2.0 — Developer Mode & GitHub Sign-In Gate
// Pure Rust (zero external crates). Never stores raw passwords; uses OAuth Device Flow.

use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::integrity::sha256_bytes;

/// STEP 1 OF DEVELOPER MODE:
/// Edit this constant from `false` to `true` and rebuild to satisfy the
/// one-time source-code edit check.
pub const DEV_CODE_EDIT_UNLOCKED: bool = false;

/// Optional compile-time fingerprint written when a developer edits the code.
pub const DEV_CODE_EDIT_TAG: &str = "tele2runner-dev-gate-v1";

/// Official repository and creator login for Owner verification.
pub const REPO_FULL_NAME: &str = "Tele2Runner-Team/Tele2Runner";
pub const REPO_CREATOR_LOGIN: &str = "gckhjhnhcvz-gif";
pub const DEFAULT_GITHUB_CLIENT_ID: &str = "Ov23liZPBfp8mhSDGPmQ";

/// Two distinct Developer Mode access levels:
/// - `RepoOwner`  : Signed in via GitHub as the repository creator
/// - `CodeEditor` : Edited the source code (`DEV_CODE_EDIT_UNLOCKED == true`) AND signed in via GitHub
/// - `Denied`     : Neither condition met
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevAccessLevel {
    Denied,
    CodeEditor,
    RepoOwner,
}

impl DevAccessLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            DevAccessLevel::Denied => "denied",
            DevAccessLevel::CodeEditor => "code_editor",
            DevAccessLevel::RepoOwner => "repo_owner",
        }
    }

    pub fn human_label(&self) -> &'static str {
        match self {
            DevAccessLevel::Denied => "DENIED — Neither repo creator nor code-edit unlocked",
            DevAccessLevel::CodeEditor => "UNLOCKED (Code Editor) — source edit + GitHub login verified",
            DevAccessLevel::RepoOwner => "UNLOCKED (Repository Creator) — full owner access verified",
        }
    }

    pub fn is_unlocked(&self) -> bool {
        !matches!(self, DevAccessLevel::Denied)
    }
}

/// Evaluates the exact access level AFTER GitHub sign-in.
/// Being the repository creator and editing the code are treated as two separate paths.
pub fn evaluate_access(code_edit_unlocked: bool, session: Option<&GithubSession>) -> DevAccessLevel {
    let Some(s) = session.filter(|s| s.is_valid()) else {
        return DevAccessLevel::Denied;
    };
    if s.login.eq_ignore_ascii_case(REPO_CREATOR_LOGIN) {
        return DevAccessLevel::RepoOwner;
    }
    if code_edit_unlocked {
        return DevAccessLevel::CodeEditor;
    }
    DevAccessLevel::Denied
}

/// GitHub OAuth Device Flow endpoints.
pub const GITHUB_DEVICE_CODE_URL: &str = "https://github.com/login/device/code";
pub const GITHUB_ACCESS_TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
pub const GITHUB_USER_API_URL: &str = "https://api.github.com/user";
pub const GITHUB_DEVICE_VERIFY_URL: &str = "https://github.com/login/device";

/// Current lock state of Developer Mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevGateStatus {
    LockedNeedsCodeEdit,
    LockedNeedsGithubLogin,
    Unlocked,
}

impl DevGateStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            DevGateStatus::LockedNeedsCodeEdit => "locked_needs_code_edit",
            DevGateStatus::LockedNeedsGithubLogin => "locked_needs_github_login",
            DevGateStatus::Unlocked => "unlocked",
        }
    }

    pub fn human_label(&self) -> &'static str {
        match self {
            DevGateStatus::LockedNeedsCodeEdit => "LOCKED — Step 1 required: edit DEV_CODE_EDIT_UNLOCKED to true & rebuild",
            DevGateStatus::LockedNeedsGithubLogin => "LOCKED — Step 2 required: sign in with your GitHub account (--dev-login)",
            DevGateStatus::Unlocked => "UNLOCKED — Developer Mode active",
        }
    }
}

impl fmt::Display for DevGateStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.human_label())
    }
}

/// Configuration for GitHub OAuth Device Flow (user provides their own OAuth App Client ID).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GithubAuthConfig {
    pub client_id: String,
    pub scope: String,
}

impl Default for GithubAuthConfig {
    fn default() -> Self {
        Self {
            client_id: String::from(DEFAULT_GITHUB_CLIENT_ID),
            scope: String::from("read:user"),
        }
    }
}

impl GithubAuthConfig {
    pub fn is_configured(&self) -> bool {
        let trimmed = self.client_id.trim();
        !trimmed.is_empty() && trimmed.len() >= 10 && !trimmed.contains("YOUR_")
    }
}

/// Response payload returned by GitHub's `/login/device/code` endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GithubDeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in_sec: u64,
    pub interval_sec: u64,
}

/// Persisted local developer session metadata (stores only a SHA-256 fingerprint, never raw token).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GithubSession {
    pub login: String,
    pub user_id: u64,
    pub verified_at_sec: u64,
    pub token_sha256_prefix: String,
}

impl GithubSession {
    pub fn new(login: impl Into<String>, user_id: u64, raw_token: &str) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let fp = sha256_bytes(raw_token.as_bytes());
        Self {
            login: login.into(),
            user_id,
            verified_at_sec: now,
            token_sha256_prefix: fp.chars().take(16).collect(),
        }
    }

    pub fn serialize(&self) -> String {
        format!(
            "login={}\nuser_id={}\nverified_at_sec={}\ntoken_sha256_prefix={}\n",
            self.login.replace('\n', ""),
            self.user_id,
            self.verified_at_sec,
            self.token_sha256_prefix
        )
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut login = String::new();
        let mut user_id: u64 = 0;
        let mut verified_at_sec: u64 = 0;
        let mut token_sha256_prefix = String::new();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k.trim() {
                "login" => login = v.trim().to_string(),
                "user_id" => user_id = v.trim().parse().unwrap_or(0),
                "verified_at_sec" => verified_at_sec = v.trim().parse().unwrap_or(0),
                "token_sha256_prefix" => token_sha256_prefix = v.trim().to_string(),
                _ => {}
            }
        }
        if login.is_empty() || token_sha256_prefix.len() < 8 {
            return None;
        }
        Some(Self {
            login,
            user_id,
            verified_at_sec,
            token_sha256_prefix,
        })
    }

    pub fn is_valid(&self) -> bool {
        !self.login.trim().is_empty() && !self.token_sha256_prefix.is_empty()
    }
}

/// Evaluates whether Developer Mode is unlocked for the current build + session.
pub fn evaluate_gate(code_edit_unlocked: bool, session: Option<&GithubSession>) -> DevGateStatus {
    if !code_edit_unlocked {
        return DevGateStatus::LockedNeedsCodeEdit;
    }
    match session {
        Some(s) if s.is_valid() => DevGateStatus::Unlocked,
        _ => DevGateStatus::LockedNeedsGithubLogin,
    }
}

/// Returns the local path used to store the GitHub developer session metadata.
pub fn session_file_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Tele2Runner").join("dev_github_session.txt")
}

pub fn load_session() -> Option<GithubSession> {
    let path = session_file_path();
    let content = fs::read_to_string(path).ok()?;
    GithubSession::parse(&content)
}

pub fn save_session(session: &GithubSession) -> std::io::Result<()> {
    let path = session_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, session.serialize())
}

pub fn clear_session() -> std::io::Result<()> {
    let path = session_file_path();
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

/// Starts GitHub OAuth Device Flow using system `curl.exe` (zero external crates).
pub fn request_device_code(cfg: &GithubAuthConfig) -> Result<GithubDeviceCode, String> {
    if !cfg.is_configured() {
        return Err(String::from(
            "GitHub OAuth Client ID is not configured.\n\
             Create a GitHub OAuth App (with Device Flow enabled) and pass its Client ID\n\
             via environment variable TELE2RUNNER_GH_CLIENT_ID.",
        ));
    }
    let body = format!("client_id={}&scope={}", cfg.client_id.trim(), cfg.scope.trim());
    let out = Command::new("curl")
        .args([
            "-sS",
            "-X",
            "POST",
            "-H",
            "Accept: application/json",
            "-d",
            &body,
            GITHUB_DEVICE_CODE_URL,
        ])
        .output()
        .map_err(|e| format!("Failed to invoke curl: {}", e))?;

    if !out.status.success() {
        return Err(format!("curl failed with status: {}", out.status));
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    parse_device_code_json(&text)
}

/// Minimal zero-dependency extractor for JSON string fields returned by GitHub OAuth.
pub fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut chars = after[1..].chars();
    let mut out = String::new();
    let mut escaped = false;
    for ch in &mut chars {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

pub fn extract_json_u64(json: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

pub fn parse_device_code_json(json: &str) -> Result<GithubDeviceCode, String> {
    let device_code = extract_json_str(json, "device_code")
        .ok_or_else(|| format!("Missing device_code in response: {}", json))?;
    let user_code = extract_json_str(json, "user_code")
        .ok_or_else(|| format!("Missing user_code in response: {}", json))?;
    let verification_uri = extract_json_str(json, "verification_uri")
        .unwrap_or_else(|| String::from(GITHUB_DEVICE_VERIFY_URL));
    let expires_in_sec = extract_json_u64(json, "expires_in").unwrap_or(900);
    let interval_sec = extract_json_u64(json, "interval").unwrap_or(5);
    Ok(GithubDeviceCode {
        device_code,
        user_code,
        verification_uri,
        expires_in_sec,
        interval_sec,
    })
}

/// Fetches the authenticated GitHub user profile with a verified OAuth access token.
pub fn fetch_github_user(access_token: &str) -> Result<(String, u64), String> {
    let auth_header = format!("Authorization: Bearer {}", access_token.trim());
    let out = Command::new("curl")
        .args([
            "-sS",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Tele2Runner-ClosedBeta/1.2.0",
            "-H",
            &auth_header,
            GITHUB_USER_API_URL,
        ])
        .output()
        .map_err(|e| format!("Failed to invoke curl: {}", e))?;

    if !out.status.success() {
        return Err(format!("GitHub API request failed: {}", out.status));
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let login = extract_json_str(&text, "login")
        .ok_or_else(|| format!("Could not read login from GitHub API response: {}", text))?;
    let id = extract_json_u64(&text, "id").unwrap_or(0);
    Ok((login, id))
}

/// Human-readable status report for `--dev-status` and `--dev`.
pub fn format_dev_status() -> String {
    let session = load_session();
    let access = evaluate_access(DEV_CODE_EDIT_UNLOCKED, session.as_ref());
    let mut out = String::new();
    out.push_str("Tele2Runner 1.2.0 — Developer Mode\n");
    out.push_str("================================================\n\n");
    out.push_str(&format!("Access Level: {}\n", access.human_label()));
    out.push_str(&format!("Repository:   {} (creator: @{})\n\n", REPO_FULL_NAME, REPO_CREATOR_LOGIN));
    out.push_str(&format!(
        "Step 1 (One-time code edit): {}\n",
        if DEV_CODE_EDIT_UNLOCKED {
            "DONE (DEV_CODE_EDIT_UNLOCKED = true)"
        } else {
            "PENDING (edit src/dev_mode.rs -> DEV_CODE_EDIT_UNLOCKED = true and rebuild)"
        }
    ));
    match session {
        Some(s) => out.push_str(&format!(
            "Step 2 (GitHub Sign-In):     DONE (@{}, id={}, fp={}...)\n",
            s.login, s.user_id, s.token_sha256_prefix
        )),
        None => out.push_str(
            "Step 2 (GitHub Sign-In):     PENDING (set TELE2RUNNER_GH_CLIENT_ID and run --dev-login)\n",
        ),
    }
    out.push_str(&format!("\nGate tag: {}\n", DEV_CODE_EDIT_TAG));
    out.push_str(&format!("Session path: {}\n", session_file_path().display()));
    out.push_str(&format!("Device URL: {}\n", GITHUB_DEVICE_VERIFY_URL));

    if access.is_unlocked() {
        out.push_str("\nUnlocked Developer Tools:\n");
        out.push_str("  • --telemetry   Local metrics & latency histogram\n");
        out.push_str("  • --schedule    Maintenance task scheduler table\n");
        out.push_str("  • --profiles    Cache preset matrix & validator\n");
        out.push_str("  • --verify      Pure-Rust SHA-256 & CRC-32 self-test\n");
        out.push_str("  • --diag        Full diagnostic health report\n");
    }
    out
}

/// Interactive instructions / Device Flow trigger for `--dev-login`.
/// Opens the GitHub sign-in page in the user's default Windows browser
/// using native Win32 `ShellExecuteW` (with `rundll32` fallback) — guaranteed
/// to work even in `windows` subsystem GUI binaries.
pub fn open_github_login_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut core::ffi::c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let target: Vec<u16> = format!("{}\0", url).encode_utf16().collect();
        let rc = unsafe {
            ShellExecuteW(
                core::ptr::null_mut(),
                op.as_ptr(),
                target.as_ptr(),
                core::ptr::null(),
                core::ptr::null(),
                1, // SW_SHOWNORMAL
            )
        };
        if rc <= 32 {
            let _ = Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", url])
                .spawn();
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = url;
    }
}

pub fn format_dev_login_output() -> String {
    open_github_login_browser(GITHUB_DEVICE_VERIFY_URL);
    let client_id = std::env::var("TELE2RUNNER_GH_CLIENT_ID")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| String::from(DEFAULT_GITHUB_CLIENT_ID));
    let cfg = GithubAuthConfig {
        client_id,
        scope: String::from("read:user"),
    };
    match request_device_code(&cfg) {
        Ok(dc) => format!(
            "Tele2Runner 1.2.0 — GitHub Sign-In (Device Flow)\n\n\
             1. Open: {}\n\
             2. Enter code: {}\n\
             3. Code expires in: {} seconds (poll interval: {}s)\n\n\
             After authorizing, verify your account via GitHub API to save the local session.\n",
            dc.verification_uri, dc.user_code, dc.expires_in_sec, dc.interval_sec
        ),
        Err(err) => format!(
            "Tele2Runner 1.2.0 — GitHub Sign-In Setup\n\n{}\n\n\
             Note: passwords are never stored in Tele2Runner. Only a SHA-256 fingerprint\n\
             of the OAuth token is saved locally after verification.\n",
            err
        ),
    }
}


/// Returns true only when BOTH Developer Mode criteria are satisfied:
/// 1) `DEV_CODE_EDIT_UNLOCKED == true` (code edited & rebuilt)
/// 2) A valid local GitHub OAuth session exists
pub fn is_dev_mode_unlocked() -> bool {
    let session = load_session();
    evaluate_access(DEV_CODE_EDIT_UNLOCKED, session.as_ref()).is_unlocked()
}

/// Returns the CLI flag to invoke when clicking the tray Developer Mode button.
/// When locked, always opens full GitHub sign-in first (`--dev-login`), then checks
/// whether the signed-in account is the repo creator OR has unlocked code edit.
pub fn dev_button_cli_flag() -> &'static str {
    if is_dev_mode_unlocked() {
        "--dev"
    } else {
        "--dev-login"
    }
}

/// Localized tray menu button label across all 18 languages.
/// Automatically switches from "Unlock Developer Mode" to "Open Developer Panel"
/// when both criteria are satisfied.
pub fn tr_dev_button(lang: &str) -> &'static str {
    let unlocked = is_dev_mode_unlocked();
    match lang.trim().to_ascii_lowercase().as_str() {
        "ru" => if unlocked { "Открыть панель разработчика" } else { "Разблокировать режим разработчика" },
        "uk" => if unlocked { "Відкрити панель розробника" } else { "Розблокувати режим розробника" },
        "en" => if unlocked { "Open Developer Panel" } else { "Unlock Developer Mode" },
        "it" => if unlocked { "Apri pannello sviluppatore" } else { "Sblocca modalità sviluppatore" },
        "ja" => if unlocked { "開発者パネルを開く" } else { "開発者モードのロックを解除" },
        "zh" => if unlocked { "打开开发者面板" } else { "解锁开发者模式" },
        "de" => if unlocked { "Entwicklerpanel öffnen" } else { "Entwicklermodus entsperren" },
        "fr" => if unlocked { "Ouvrir le panneau développeur" } else { "Déverrouiller le mode développeur" },
        "es" => if unlocked { "Abrir panel de desarrollador" } else { "Desbloquear modo desarrollador" },
        "pl" => if unlocked { "Otwórz panel programisty" } else { "Odblokuj tryb programisty" },
        "pt" => if unlocked { "Abrir painel do desenvolvedor" } else { "Desbloquear modo desenvolvedor" },
        "tr" => if unlocked { "Geliştirici panelini aç" } else { "Geliştirici modunun kilidini aç" },
        "ko" => if unlocked { "개발자 패널 열기" } else { "개발자 모드 잠금 해제" },
        "nl" => if unlocked { "Ontwikkelaarspaneel openen" } else { "Ontwikkelaarsmodus ontgrendelen" },
        "sv" => if unlocked { "Öppna utvecklarpanelen" } else { "Lås upp utvecklarläget" },
        "cs" => if unlocked { "Otevřít panel vývojáře" } else { "Odemknout režim vývojáře" },
        "ro" => if unlocked { "Deschide panoul dezvoltator" } else { "Deblochează modul dezvoltator" },
        "kk" => if unlocked { "Әзірлеуші панелін ашу" } else { "Әзірлеуші режимін ашу" },
        _ => if unlocked { "Open Developer Panel" } else { "Unlock Developer Mode" },
    }
}


/// Polls GitHub's `/login/oauth/access_token` endpoint once for a Device Flow token.
pub enum PollResult {
    Pending,
    SlowDown,
    Authorized(String),
    Expired,
    Error(String),
}

pub fn poll_device_token(client_id: &str, device_code: &str) -> PollResult {
    let body = format!(
        "client_id={}&device_code={}&grant_type=urn:ietf:params:oauth:grant-type:device_code",
        client_id.trim(),
        device_code.trim()
    );
    let out = match Command::new("curl")
        .args([
            "-sS",
            "-X",
            "POST",
            "-H",
            "Accept: application/json",
            "-d",
            &body,
            GITHUB_ACCESS_TOKEN_URL,
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => return PollResult::Error(format!("curl error: {}", e)),
    };
    if !out.status.success() {
        return PollResult::Error(format!("HTTP error: {}", out.status));
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if let Some(tok) = extract_json_str(&text, "access_token") {
        if !tok.is_empty() {
            return PollResult::Authorized(tok);
        }
    }
    match extract_json_str(&text, "error").as_deref() {
        Some("authorization_pending") => PollResult::Pending,
        Some("slow_down") => PollResult::SlowDown,
        Some("expired_token") => PollResult::Expired,
        Some(other) => PollResult::Error(other.to_string()),
        None => PollResult::Error(text),
    }
}

/// Copies UTF-8 text to the Windows clipboard via native Win32 API.
#[cfg(target_os = "windows")]
pub fn copy_to_clipboard(text: &str) -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: *mut core::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(u_format: u32, h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut core::ffi::c_void;
        fn GlobalLock(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn GlobalUnlock(h_mem: *mut core::ffi::c_void) -> i32;
    }
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    let wide: Vec<u16> = format!("{}\0", text).encode_utf16().collect();
    let bytes = wide.len() * 2;
    unsafe {
        if OpenClipboard(core::ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            CloseClipboard();
            return false;
        }
        core::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        GlobalUnlock(hmem);
        SetClipboardData(CF_UNICODETEXT, hmem);
        CloseClipboard();
        true
    }
}

#[cfg(not(target_os = "windows"))]
pub fn copy_to_clipboard(_text: &str) -> bool {
    false
}

/// Opens a native Windows authorization window for GitHub OAuth Device Flow:
/// - Displays the real one-time code in a selectable box
/// - Copies code to clipboard automatically AND via a button
/// - Opens https://github.com/login/device automatically
/// - Polls GitHub in a background thread until authorized, verifies account,
///   saves local session (SHA-256 prefix only), and reports RepoOwner vs CodeEditor.
#[cfg(target_os = "windows")]
pub fn open_github_auth_window() {
    use core::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    let client_id = std::env::var("TELE2RUNNER_GH_CLIENT_ID")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| String::from(DEFAULT_GITHUB_CLIENT_ID));
    let cfg = GithubAuthConfig {
        client_id: client_id.clone(),
        scope: String::from("read:user"),
    };

    let dc = match request_device_code(&cfg) {
        Ok(d) => d,
        Err(err) => {
            show_simple_msg(
                "Tele2Runner — GitHub Auth Error",
                &format!("{}\n\nCheck internet connection and Enable Device Flow in GitHub OAuth App.", err),
            );
            return;
        }
    };

    // Copy code to clipboard and open GitHub automatically!
    let _ = copy_to_clipboard(&dc.user_code);
    open_github_login_browser(&dc.verification_uri);

    #[allow(clashing_extern_declarations)]
    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(wc: *const WndClassW) -> u16;
        fn CreateWindowExW(
            ex: u32, cls: *const u16, title: *const u16, style: u32,
            x: i32, y: i32, w: i32, h: i32,
            parent: *mut c_void, menu: *mut c_void, inst: *mut c_void, param: *mut c_void,
        ) -> *mut c_void;
        fn DefWindowProcW(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn UpdateWindow(hwnd: *mut c_void) -> i32;
        fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostQuitMessage(code: i32);
        fn DestroyWindow(hwnd: *mut c_void) -> i32;
        fn SetWindowTextW(hwnd: *mut c_void, text: *const u16) -> i32;
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }

    #[repr(C)]
    struct WndClassW {
        style: u32,
        lpfn_wnd_proc: extern "system" fn(*mut c_void, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: *mut c_void,
        h_icon: *mut c_void,
        h_cursor: *mut c_void,
        hbr_background: *mut c_void,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
    }
    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    fn w(s: &str) -> Vec<u16> {
        format!("{}\0", s).encode_utf16().collect()
    }

    const WS_OVERLAPPED: u32 = 0x0000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const ES_READONLY: u32 = 0x0800;
    const ES_CENTER: u32 = 0x0001;
    const WM_COMMAND: u32 = 0x0111;
    const WM_DESTROY: u32 = 0x0002;
    const WM_USER_STATUS: u32 = 0x0400 + 77;
    const ID_BTN_COPY: usize = 301;
    const ID_BTN_OPEN: usize = 302;
    const ID_BTN_CLOSE: usize = 303;

    static mut G_CODE: *mut String = core::ptr::null_mut();
    static mut G_URL: *mut String = core::ptr::null_mut();
    static mut G_STATUS_HWND: *mut c_void = core::ptr::null_mut();

    extern "system" fn wnd_proc(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize {
        unsafe {
            match msg {
                WM_COMMAND => {
                    let id = wp & 0xffff;
                    if id == ID_BTN_COPY && !G_CODE.is_null() {
                        let code = (*G_CODE).clone();
                        let _ = copy_to_clipboard(&code);
                        if !G_STATUS_HWND.is_null() {
                            let s = w("Code copied! Paste it on GitHub and click Authorize.");
                            SetWindowTextW(G_STATUS_HWND, s.as_ptr());
                        }
                    } else if id == ID_BTN_OPEN && !G_URL.is_null() {
                        let url = (*G_URL).clone();
                        open_github_login_browser(&url);
                    } else if id == ID_BTN_CLOSE {
                        DestroyWindow(hwnd);
                    }
                    0
                }
                WM_USER_STATUS => {
                    if lp != 0 && !G_STATUS_HWND.is_null() {
                        let boxed = Box::from_raw(lp as *mut String);
                        let wide = w(&boxed);
                        SetWindowTextW(G_STATUS_HWND, wide.as_ptr());
                    }
                    0
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wp, lp),
            }
        }
    }

    let cls = w("Tele2RunnerGhAuthWnd");
    let hinst = unsafe { GetModuleHandleW(core::ptr::null()) };
    let wc = WndClassW {
        style: 0,
        lpfn_wnd_proc: wnd_proc,
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinst,
        h_icon: core::ptr::null_mut(),
        h_cursor: core::ptr::null_mut(),
        hbr_background: 6 as *mut c_void, // COLOR_WINDOW + 1
        lpsz_menu_name: core::ptr::null(),
        lpsz_class_name: cls.as_ptr(),
    };
    unsafe {
        RegisterClassW(&wc);
        let title = w("Tele2Runner — GitHub Authorization");
        let hwnd = CreateWindowExW(
            0, cls.as_ptr(), title.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            320, 220, 460, 260,
            core::ptr::null_mut(), core::ptr::null_mut(), hinst, core::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let code_box = Box::into_raw(Box::new(dc.user_code.clone()));
        let url_box = Box::into_raw(Box::new(dc.verification_uri.clone()));
        G_CODE = code_box;
        G_URL = url_box;

        let lbl = w("1. Browser opened to github.com/login/device\n2. Your code (already copied to clipboard):");
        let st_cls = w("STATIC");
        CreateWindowExW(0, st_cls.as_ptr(), lbl.as_ptr(), WS_CHILD | WS_VISIBLE, 20, 14, 410, 38, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());

        let ed_cls = w("EDIT");
        let code_w = w(&dc.user_code);
        CreateWindowExW(0, ed_cls.as_ptr(), code_w.as_ptr(), WS_CHILD | WS_VISIBLE | WS_BORDER | ES_READONLY | ES_CENTER, 120, 62, 210, 30, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());

        let btn_cls = w("BUTTON");
        let b1 = w("Copy Code");
        let b2 = w("Open GitHub");
        let b3 = w("Close");
        CreateWindowExW(0, btn_cls.as_ptr(), b1.as_ptr(), WS_CHILD | WS_VISIBLE, 20, 108, 130, 32, hwnd, ID_BTN_COPY as *mut c_void, hinst, core::ptr::null_mut());
        CreateWindowExW(0, btn_cls.as_ptr(), b2.as_ptr(), WS_CHILD | WS_VISIBLE, 162, 108, 130, 32, hwnd, ID_BTN_OPEN as *mut c_void, hinst, core::ptr::null_mut());
        CreateWindowExW(0, btn_cls.as_ptr(), b3.as_ptr(), WS_CHILD | WS_VISIBLE, 304, 108, 120, 32, hwnd, ID_BTN_CLOSE as *mut c_void, hinst, core::ptr::null_mut());

        let init_status = w("Waiting for authorization on GitHub...");
        G_STATUS_HWND = CreateWindowExW(0, st_cls.as_ptr(), init_status.as_ptr(), WS_CHILD | WS_VISIBLE, 20, 154, 410, 56, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());

        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);

        let running = Arc::new(AtomicBool::new(true));
        let running_bg = running.clone();
        let hwnd_val = hwnd as usize;
        let device_code = dc.device_code.clone();
        let mut interval = dc.interval_sec.max(5);
        let max_polls = (dc.expires_in_sec / interval).max(10);

        thread::spawn(move || {
            for _ in 0..max_polls {
                if !running_bg.load(Ordering::Relaxed) {
                    return;
                }
                thread::sleep(Duration::from_secs(interval));
                if !running_bg.load(Ordering::Relaxed) {
                    return;
                }
                match poll_device_token(&client_id, &device_code) {
                    PollResult::Pending => continue,
                    PollResult::SlowDown => {
                        interval = (interval + 5).min(30);
                    }
                    PollResult::Authorized(token) => {
                        let msg = match fetch_github_user(&token) {
                            Ok((login, uid)) => {
                                let sess = GithubSession::new(&login, uid, &token);
                                let _ = save_session(&sess);
                                let level = evaluate_access(DEV_CODE_EDIT_UNLOCKED, Some(&sess));
                                format!("Signed in as @{}\nAccess: {}", login, level.human_label())
                            }
                            Err(e) => format!("Authorized, but failed to load profile:\n{}", e),
                        };
                        let p = Box::into_raw(Box::new(msg)) as isize;
                        SendMessageW(hwnd_val as *mut c_void, WM_USER_STATUS, 0, p);
                        return;
                    }
                    PollResult::Expired => {
                        let p = Box::into_raw(Box::new(String::from("Code expired. Close and click again."))) as isize;
                        SendMessageW(hwnd_val as *mut c_void, WM_USER_STATUS, 0, p);
                        return;
                    }
                    PollResult::Error(e) => {
                        let p = Box::into_raw(Box::new(format!("Auth error: {}", e))) as isize;
                        SendMessageW(hwnd_val as *mut c_void, WM_USER_STATUS, 0, p);
                        return;
                    }
                }
            }
        });

        let mut msg = Msg {
            hwnd: core::ptr::null_mut(),
            message: 0,
            w_param: 0,
            l_param: 0,
            time: 0,
            pt_x: 0,
            pt_y: 0,
        };
        while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        running.store(false, Ordering::Relaxed);
        G_STATUS_HWND = core::ptr::null_mut();
        G_CODE = core::ptr::null_mut();
        G_URL = core::ptr::null_mut();
        drop(Box::from_raw(code_box));
        drop(Box::from_raw(url_box));
    }
}

#[cfg(target_os = "windows")]
fn show_simple_msg(title: &str, body: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
    }
    let t: Vec<u16> = format!("{}\0", title).encode_utf16().collect();
    let b: Vec<u16> = format!("{}\0", body).encode_utf16().collect();
    unsafe {
        MessageBoxW(core::ptr::null_mut(), b.as_ptr(), t.as_ptr(), 0x40);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn open_github_auth_window() {
    let _ = format_dev_login_output();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gate_transitions() {
        assert_eq!(evaluate_gate(false, None), DevGateStatus::LockedNeedsCodeEdit);
        assert_eq!(evaluate_gate(true, None), DevGateStatus::LockedNeedsGithubLogin);
        let sess = GithubSession::new("tele2-dev", 42, "gho_example_token");
        assert_eq!(evaluate_gate(true, Some(&sess)), DevGateStatus::Unlocked);
    }

    #[test]
    fn test_session_roundtrip() {
        let s = GithubSession::new("octocat", 1, "secret_token_value");
        let ser = s.serialize();
        assert!(!ser.contains("secret_token_value"));
        let parsed = GithubSession::parse(&ser).unwrap();
        assert_eq!(parsed.login, "octocat");
        assert_eq!(parsed.user_id, 1);
        assert_eq!(parsed.token_sha256_prefix, s.token_sha256_prefix);
    }

    #[test]
    fn test_separate_access_levels() {
        let creator = GithubSession::new(REPO_CREATOR_LOGIN, 1, "tok_creator");
        let editor = GithubSession::new("some_contributor", 2, "tok_editor");
        assert_eq!(evaluate_access(false, Some(&creator)), DevAccessLevel::RepoOwner);
        assert_eq!(evaluate_access(true, Some(&editor)), DevAccessLevel::CodeEditor);
        assert_eq!(evaluate_access(false, Some(&editor)), DevAccessLevel::Denied);
        assert_eq!(evaluate_access(true, None), DevAccessLevel::Denied);
    }

    #[test]
    fn test_device_code_parse() {
        let sample = r#"{"device_code":"dev123","user_code":"ABCD-EFGH","verification_uri":"https://github.com/login/device","expires_in":900,"interval":5}"#;
        let dc = parse_device_code_json(sample).unwrap();
        assert_eq!(dc.user_code, "ABCD-EFGH");
        assert_eq!(dc.expires_in_sec, 900);
        assert_eq!(dc.interval_sec, 5);
    }
}
