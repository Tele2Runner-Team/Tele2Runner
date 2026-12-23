// Tele2Runner 1.2.0 — Developer-ONLY Advanced UI Editor & Developer Panel
// Both are strictly gated behind `dev_mode::is_dev_mode_unlocked()`.
// Pure Rust + Native Win32 API (zero external crates).

use crate::dev_mode::{
    evaluate_access, is_dev_mode_unlocked, load_session, open_github_auth_window,
    DEV_CODE_EDIT_UNLOCKED, REPO_CREATOR_LOGIN, REPO_FULL_NAME,
};
use crate::release_stats::format_release_stats_report;
use crate::ui_config::{load_ui_config, reset_ui_config, save_ui_config, UiTheme};

/// Launches a native Win32 Developer-ONLY Advanced UI Editor (`--dev-ui-editor`).
#[cfg(target_os = "windows")]
pub fn open_dev_ui_editor() {
    use core::ffi::c_void;

    if !is_dev_mode_unlocked() {
        show_box(
            "Tele2Runner 1.2.0 — Access Denied",
            "Advanced UI Editor is for verified developers only.\n\n\
             Unlock Developer Mode first via GitHub Sign-In (Repo Creator or Code Editor).",
        );
        return;
    }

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
        fn GetWindowTextW(hwnd: *mut c_void, buf: *mut u16, max: i32) -> i32;
        fn SetWindowTextW(hwnd: *mut c_void, text: *const u16) -> i32;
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
    unsafe fn read_edit(hwnd: *mut c_void) -> String {
        if hwnd.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 256];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), 255);
        if n <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..n as usize])
    }

    const WS_OVERLAPPED: u32 = 0x0000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const WM_COMMAND: u32 = 0x0111;
    const WM_DESTROY: u32 = 0x0002;

    const ID_SAVE: usize = 401;
    const ID_RESET: usize = 402;
    const ID_JSON: usize = 403;
    const ID_CLOSE: usize = 404;

    static mut H_THEME: *mut c_void = core::ptr::null_mut();
    static mut H_TITLE: *mut c_void = core::ptr::null_mut();
    static mut H_ACCENT: *mut c_void = core::ptr::null_mut();
    static mut H_FONT: *mut c_void = core::ptr::null_mut();
    static mut H_W: *mut c_void = core::ptr::null_mut();
    static mut H_H: *mut c_void = core::ptr::null_mut();
    static mut H_STATUS: *mut c_void = core::ptr::null_mut();

    extern "system" fn wnd_proc(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize {
        unsafe {
            match msg {
                WM_COMMAND => {
                    let id = wp & 0xffff;
                    if id == ID_SAVE {
                        let mut cfg = load_ui_config();
                        cfg.theme = UiTheme::from_str(&read_edit(H_THEME));
                        cfg.custom_title = read_edit(H_TITLE);
                        cfg.accent_hex = read_edit(H_ACCENT);
                        if let Ok(v) = read_edit(H_FONT).trim().parse::<u8>() {
                            cfg.font_size_px = v;
                        }
                        if let Ok(v) = read_edit(H_W).trim().parse::<u16>() {
                            cfg.window_width = v;
                        }
                        if let Ok(v) = read_edit(H_H).trim().parse::<u16>() {
                            cfg.window_height = v;
                        }
                        let msg_txt = match save_ui_config(&cfg) {
                            Ok(()) => "Saved! Changes written to ui_config.txt.",
                            Err(_) => "Error: could not write ui_config.txt.",
                        };
                        let m = w(msg_txt);
                        SetWindowTextW(H_STATUS, m.as_ptr());
                    } else if id == ID_RESET {
                        let _ = reset_ui_config();
                        let def = load_ui_config();
                        SetWindowTextW(H_THEME, w(def.theme.as_str()).as_ptr());
                        SetWindowTextW(H_TITLE, w(&def.custom_title).as_ptr());
                        SetWindowTextW(H_ACCENT, w(&def.accent_hex).as_ptr());
                        SetWindowTextW(H_FONT, w(&def.font_size_px.to_string()).as_ptr());
                        SetWindowTextW(H_W, w(&def.window_width.to_string()).as_ptr());
                        SetWindowTextW(H_H, w(&def.window_height.to_string()).as_ptr());
                        SetWindowTextW(H_STATUS, w("Reset to default theme.").as_ptr());
                    } else if id == ID_JSON {
                        let cfg = load_ui_config();
                        show_box("UI Config JSON Export", &cfg.to_json());
                    } else if id == ID_CLOSE {
                        DestroyWindow(hwnd);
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

    let cfg = load_ui_config();
    let cls = w("Tele2RunnerDevUiEditor");
    let hinst = unsafe { GetModuleHandleW(core::ptr::null()) };
    let wc = WndClassW {
        style: 0,
        lpfn_wnd_proc: wnd_proc,
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinst,
        h_icon: core::ptr::null_mut(),
        h_cursor: core::ptr::null_mut(),
        hbr_background: 6 as *mut c_void,
        lpsz_menu_name: core::ptr::null(),
        lpsz_class_name: cls.as_ptr(),
    };

    unsafe {
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            0, cls.as_ptr(),
            w("Tele2Runner 1.2.0 — Advanced UI Editor (DEV ONLY)").as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            280, 180, 480, 340,
            core::ptr::null_mut(), core::ptr::null_mut(), hinst, core::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let st = w("STATIC");
        let ed = w("EDIT");
        let bt = w("BUTTON");

        let rows: [(&str, String, i32, *mut *mut c_void); 6] = [
            ("Theme (light/dark/ocean_blue/tele2_slate):", cfg.theme.as_str().to_string(), 20, &mut H_THEME),
            ("Window Title:", cfg.custom_title.clone(), 56, &mut H_TITLE),
            ("Accent Hex (#RRGGBB):", cfg.accent_hex.clone(), 92, &mut H_ACCENT),
            ("Font Size (10–22 px):", cfg.font_size_px.to_string(), 128, &mut H_FONT),
            ("Window Width (px):", cfg.window_width.to_string(), 164, &mut H_W),
            ("Window Height (px):", cfg.window_height.to_string(), 200, &mut H_H),
        ];

        for (label, val, y, target) in rows {
            CreateWindowExW(0, st.as_ptr(), w(label).as_ptr(), WS_CHILD | WS_VISIBLE, 18, y + 3, 250, 22, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());
            let ctrl = CreateWindowExW(0, ed.as_ptr(), w(&val).as_ptr(), WS_CHILD | WS_VISIBLE | WS_BORDER, 274, y, 178, 24, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());
            *target = ctrl;
        }

        CreateWindowExW(0, bt.as_ptr(), w("Save").as_ptr(), WS_CHILD | WS_VISIBLE, 18, 240, 100, 30, hwnd, ID_SAVE as *mut c_void, hinst, core::ptr::null_mut());
        CreateWindowExW(0, bt.as_ptr(), w("Reset").as_ptr(), WS_CHILD | WS_VISIBLE, 126, 240, 100, 30, hwnd, ID_RESET as *mut c_void, hinst, core::ptr::null_mut());
        CreateWindowExW(0, bt.as_ptr(), w("Export JSON").as_ptr(), WS_CHILD | WS_VISIBLE, 234, 240, 110, 30, hwnd, ID_JSON as *mut c_void, hinst, core::ptr::null_mut());
        CreateWindowExW(0, bt.as_ptr(), w("Close").as_ptr(), WS_CHILD | WS_VISIBLE, 352, 240, 100, 30, hwnd, ID_CLOSE as *mut c_void, hinst, core::ptr::null_mut());

        H_STATUS = CreateWindowExW(0, st.as_ptr(), w("Developer Mode verified — edit values and click Save.").as_ptr(), WS_CHILD | WS_VISIBLE, 18, 278, 434, 24, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());

        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);

        let mut msg = Msg { hwnd: core::ptr::null_mut(), message: 0, w_param: 0, l_param: 0, time: 0, pt_x: 0, pt_y: 0 };
        while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn open_dev_ui_editor() {}

/// Launches the standalone Advanced Developer Panel window (`--dev` / `--dev-panel`).
/// Features a live scrollable output console on the right and all dev tools on the left.
#[cfg(target_os = "windows")]
pub fn open_dev_panel_window() {
    use core::ffi::c_void;

    if !is_dev_mode_unlocked() {
        open_github_auth_window();
        return;
    }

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
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateFontW(
            h: i32, w: i32, esc: i32, orient: i32, weight: i32,
            italic: u32, underline: u32, strike: u32, charset: u32,
            out_prec: u32, clip_prec: u32, quality: u32, pitch: u32, face: *const u16,
        ) -> *mut c_void;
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
        format!("{}\0", s.replace("\r\n", "\n").replace('\n', "\r\n")).encode_utf16().collect()
    }

    const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const WS_VSCROLL: u32 = 0x0020_0000;
    const WS_HSCROLL: u32 = 0x0010_0000;
    const ES_MULTILINE: u32 = 0x0004;
    const ES_READONLY: u32 = 0x0800;
    const ES_AUTOVSCROLL: u32 = 0x0040;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const WM_COMMAND: u32 = 0x0111;
    const WM_DESTROY: u32 = 0x0002;
    const WM_SETFONT: u32 = 0x0030;

    const ID_DL_STATS: usize = 601;
    const ID_UI_EDITOR: usize = 602;
    const ID_DEV_BTN: usize = 603;
    const ID_TELEMETRY: usize = 604;
    const ID_BENCH: usize = 605;
    const ID_AUDIT: usize = 606;
    const ID_VERIFY: usize = 607;
    const ID_SCHED: usize = 608;
    const ID_PROFILES: usize = 609;
    const ID_UICFG: usize = 610;
    const ID_COPY: usize = 611;
    const ID_CLOSE: usize = 612;

    static mut G_CONSOLE: *mut c_void = core::ptr::null_mut();
    static mut G_LAST_TEXT: *mut String = core::ptr::null_mut();

    unsafe fn set_console(text: &str) {
        if !G_LAST_TEXT.is_null() {
            *G_LAST_TEXT = text.to_string();
        }
        if !G_CONSOLE.is_null() {
            let wide = w(text);
            SetWindowTextW(G_CONSOLE, wide.as_ptr());
        }
    }

    extern "system" fn wnd_proc(hwnd: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize {
        unsafe {
            match msg {
                WM_COMMAND => {
                    match wp & 0xffff {
                        ID_DL_STATS => {
                            set_console("Fetching live release download counts from GitHub...");
                            set_console(&format_release_stats_report());
                        }
                        ID_UI_EDITOR => open_dev_ui_editor(),
                        ID_DEV_BTN => {
                            let sess = load_session();
                            let level = evaluate_access(DEV_CODE_EDIT_UNLOCKED, sess.as_ref());
                            let login = sess.map(|s| s.login).unwrap_or_else(|| String::from("unknown"));
                            set_console(&format!(
                                "Tele2Runner 1.2.0 — Developer Button\n\
                                 ====================================\n\n\
                                 Account : @{}\n\
                                 Access  : {}\n\
                                 Repo    : {} (creator: @{})\n\
                                 Modules : 18 pure-Rust files (zero external crates)\n\
                                 Locales : 18 supported languages\n\
                                 Status  : Local Advanced Developer Console active.\n",
                                login, level.human_label(), REPO_FULL_NAME, REPO_CREATOR_LOGIN
                            ));
                        }
                        ID_TELEMETRY => set_console(&crate::telemetry::sample_closed_beta_snapshot().format_summary()),
                        ID_BENCH => set_console(&crate::bench_suite::format_benchmark_report()),
                        ID_AUDIT => set_console(&crate::audit_log::sample_audit_report()),
                        ID_VERIFY => set_console(&crate::integrity::run_self_test()),
                        ID_SCHED => set_console(&crate::scheduler::TaskScheduler::default_closed_beta().format_table()),
                        ID_PROFILES => set_console(&crate::profiles::format_presets_table()),
                        ID_UICFG => set_console(&crate::ui_config::format_ui_config_summary()),
                        ID_COPY => {
                            if !G_LAST_TEXT.is_null() {
                                let _ = crate::dev_mode::copy_to_clipboard(&*G_LAST_TEXT);
                            }
                        }
                        ID_CLOSE => { DestroyWindow(hwnd); }
                        _ => {}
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

    let sess = load_session();
    let access = evaluate_access(DEV_CODE_EDIT_UNLOCKED, sess.as_ref());
    let who = sess.map(|s| format!("@{}", s.login)).unwrap_or_else(|| String::from("developer"));

    let cls = w("Tele2RunnerAdvancedDevPanel");
    let hinst = unsafe { GetModuleHandleW(core::ptr::null()) };
    let wc = WndClassW {
        style: 0,
        lpfn_wnd_proc: wnd_proc,
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinst,
        h_icon: core::ptr::null_mut(),
        h_cursor: core::ptr::null_mut(),
        hbr_background: 6 as *mut c_void,
        lpsz_menu_name: core::ptr::null(),
        lpsz_class_name: cls.as_ptr(),
    };

    unsafe {
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            0, cls.as_ptr(),
            w("Tele2Runner 1.2.0 — Advanced Developer Panel").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            200, 120, 820, 560,
            core::ptr::null_mut(), core::ptr::null_mut(), hinst, core::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let st = w("STATIC");
        let bt = w("BUTTON");
        let ed = w("EDIT");

        let header = format!("Developer Console — {} | {}", who, access.human_label());
        CreateWindowExW(0, st.as_ptr(), w(&header).as_ptr(), WS_CHILD | WS_VISIBLE, 14, 10, 776, 22, hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut());

        let buttons: [(usize, &str, i32); 12] = [
            (ID_DL_STATS,  "Download Stats (Live)",   42),
            (ID_UI_EDITOR, "Advanced UI Editor",      78),
            (ID_DEV_BTN,   "Developer Button",       114),
            (ID_TELEMETRY, "Telemetry Metrics",      158),
            (ID_BENCH,     "Benchmark Suite",        194),
            (ID_AUDIT,     "Audit Log",              230),
            (ID_VERIFY,    "Integrity Self-Test",    266),
            (ID_SCHED,     "Task Scheduler",         302),
            (ID_PROFILES,  "Cache Profiles",         338),
            (ID_UICFG,     "Public UI Config",       374),
            (ID_COPY,      "Copy Output",            422),
            (ID_CLOSE,     "Close Panel",            462),
        ];
        for (id, label, y) in buttons {
            CreateWindowExW(0, bt.as_ptr(), w(label).as_ptr(), WS_CHILD | WS_VISIBLE, 14, y, 200, 30, hwnd, id as *mut c_void, hinst, core::ptr::null_mut());
        }

        let console = CreateWindowExW(
            0, ed.as_ptr(), w("").as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_BORDER | WS_VSCROLL | WS_HSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | ES_AUTOHSCROLL,
            228, 42, 562, 450,
            hwnd, core::ptr::null_mut(), hinst, core::ptr::null_mut(),
        );
        G_CONSOLE = console;

        // Monospace Consolas font for crisp tables inside the console
        let mono = CreateFontW(14, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, w("Consolas").as_ptr());
        if !mono.is_null() {
            SendMessageW(console, WM_SETFONT, mono as usize, 1);
        }

        let init_buf = Box::into_raw(Box::new(String::new()));
        G_LAST_TEXT = init_buf;
        set_console(&format!(
            "Welcome to Tele2Runner 1.2.0 — Advanced Developer Panel\n\
             ========================================================\n\n\
             Signed in : {}\n\
             Access    : {}\n\
             Repo      : {}\n\n\
             Pick any tool on the left — output renders directly in this console.\n\
             Click \"Download Stats (Live)\" to fetch downloads for every GitHub release.\n",
            who, access.human_label(), REPO_FULL_NAME
        ));

        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);

        let mut msg = Msg { hwnd: core::ptr::null_mut(), message: 0, w_param: 0, l_param: 0, time: 0, pt_x: 0, pt_y: 0 };
        while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        G_CONSOLE = core::ptr::null_mut();
        G_LAST_TEXT = core::ptr::null_mut();
        drop(Box::from_raw(init_buf));
    }
}

#[cfg(not(target_os = "windows"))]
pub fn open_dev_panel_window() {}

#[cfg(target_os = "windows")]
fn show_box(title: &str, body: &str) {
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
fn show_box(_title: &str, _body: &str) {}
