#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![allow(non_snake_case, non_camel_case_types, dead_code, static_mut_refs)]

#[cfg(not(target_os = "windows"))]
fn main() {
    println!("tele2runner_tray предназначен для Windows.");
}

#[cfg(target_os = "windows")]
mod win {
    use std::ffi::OsStr;
    use std::mem::{size_of, zeroed};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::process::Command;
    use std::ptr::{null, null_mut};

    use tele2runner_core::{
        tr_tray, tr_tray_tip, tr_update,
        cleanup_expired_bins, config_path, format_stats_summary, get_daily_quote,
        install_dir, load_config, log_path, quotes_path, roll_quote, stats_path,
    };

    type BOOL = i32;
    type DWORD = u32;
    type UINT = u32;
    type WORD = u16;
    type WCHAR = u16;
    type HWND = *mut core::ffi::c_void;
    type HINSTANCE = *mut core::ffi::c_void;
    type HICON = *mut core::ffi::c_void;
    type HMENU = *mut core::ffi::c_void;
    type HBRUSH = *mut core::ffi::c_void;
    type HCURSOR = *mut core::ffi::c_void;
    type WPARAM = usize;
    type LPARAM = isize;
    type LRESULT = isize;

    const WM_DESTROY: UINT = 0x0002;
    const WM_COMMAND: UINT = 0x0111;
    const WM_RBUTTONUP: UINT = 0x0205;
    const WM_LBUTTONDBLCLK: UINT = 0x0203;
    const WM_APP_TRAY: UINT = 0x8001;

    const NIM_ADD: DWORD = 0x0000_0000;
    const NIM_DELETE: DWORD = 0x0000_0002;
    const NIF_MESSAGE: UINT = 0x0000_0001;
    const NIF_ICON: UINT = 0x0000_0002;
    const NIF_TIP: UINT = 0x0000_0004;

    const MF_STRING: UINT = 0x0000_0000;
    const MF_SEPARATOR: UINT = 0x0000_0800;
    const TPM_RIGHTBUTTON: UINT = 0x0002;
    const TPM_BOTTOMALIGN: UINT = 0x0020;

    const MB_OK: UINT = 0x0000_0000;
    const MB_ICONINFORMATION: UINT = 0x0000_0040;

    const ID_OPEN_SETTINGS: usize = 1000;
    const ID_SHOW_STATS: usize = 1001;
    const ID_DAILY_QUOTE: usize = 1002;
    const ID_RANDOM_QUOTE: usize = 1003;
    const ID_OPEN_CACHE: usize = 1004;
    const ID_OPEN_BIN: usize = 1005;
    const ID_OPEN_CONFIG: usize = 1006;
    const ID_OPEN_QUOTES: usize = 1007;
    const ID_OPEN_STATS_FILE: usize = 1008;
    const ID_OPEN_LOG: usize = 1009;
    const ID_ARCHIVE: usize = 1010;
    const ID_CLEAN_TTL: usize = 1011;
    const ID_CLEAN_CACHE: usize = 1012;
    const ID_TUTORIAL: usize = 1013;
    const ID_BOTTLE: usize = 1014;
    const ID_BENCH: usize = 1015;
    const ID_CHECK_DRIVES: usize = 1016;
    const ID_DEV_MODE: usize = 1097;
    const ID_CHECK_UPDATES: usize = 1098;
    const ID_OPEN_Z: usize = 1017;
    const ID_ACH: usize = 1018;
    const ID_MINIGAME: usize = 1019;
    const ID_STEAM_MGR: usize = 1020;
    const ID_LIVE_LOGS: usize = 1021;
    const ID_DEEP_CLEAN: usize = 1022;
    const ID_KILL_STEAM: usize = 1023;
    const ID_RESTART_EXP: usize = 1024;
    const ID_PLAYER: usize = 1025;
    const ID_PREVIEW: usize = 1026;
    const ID_EXIT: usize = 1099;

    #[repr(C)]
    struct POINT { x: i32, y: i32 }

    #[repr(C)]
    struct MSG {
        hwnd: HWND,
        message: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
        time: DWORD,
        pt: POINT,
    }

    #[repr(C)]
    struct WNDCLASSW {
        style: UINT,
        lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: HINSTANCE,
        h_icon: HICON,
        h_cursor: HCURSOR,
        hbr_background: HBRUSH,
        lpsz_menu_name: *const WCHAR,
        lpsz_class_name: *const WCHAR,
    }

    #[repr(C)]
    struct NOTIFYICONDATAW {
        cb_size: DWORD,
        hwnd: HWND,
        u_id: UINT,
        u_flags: UINT,
        u_callback_message: UINT,
        h_icon: HICON,
        sz_tip: [WCHAR; 128],
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(wc: *const WNDCLASSW) -> WORD;
        fn CreateWindowExW(
            dwExStyle: DWORD, lpClassName: *const WCHAR, lpWindowName: *const WCHAR,
            dwStyle: DWORD, x: i32, y: i32, nWidth: i32, nHeight: i32,
            hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: *mut core::ffi::c_void,
        ) -> HWND;
        fn DefWindowProcW(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
        fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, min: UINT, max: UINT) -> BOOL;
        fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
        fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
        fn PostQuitMessage(nExitCode: i32);
        fn DestroyWindow(hwnd: HWND) -> BOOL;
        fn CreatePopupMenu() -> HMENU;
        fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const WCHAR) -> BOOL;
        fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const core::ffi::c_void) -> BOOL;
        fn DestroyMenu(hMenu: HMENU) -> BOOL;
        fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
        fn SetForegroundWindow(hwnd: HWND) -> BOOL;
        fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const WCHAR) -> HICON;
        fn LoadImageW(hInst: HINSTANCE, name: *const WCHAR, imgType: UINT, cx: i32, cy: i32, fuLoad: UINT) -> HICON;
        fn MessageBoxW(hwnd: HWND, text: *const WCHAR, caption: *const WCHAR, uType: UINT) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *mut NOTIFYICONDATAW) -> BOOL;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lpModuleName: *const WCHAR) -> HINSTANCE;
    }

    fn to_wide(s: &str) -> Vec<WCHAR> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    fn copy_wide_into(dst: &mut [WCHAR], s: &str) {
        let wide = to_wide(s);
        let len = wide.len().min(dst.len());
        dst[..len].copy_from_slice(&wide[..len]);
    }

    fn open_path(path: &Path) {
        let _ = Command::new("explorer.exe").arg(path).spawn();
    }

    fn msg_box(hwnd: HWND, title: &str, text: &str) {
        let w_text = to_wide(text);
        let w_title = to_wide(title);
        unsafe {
            MessageBoxW(hwnd, w_text.as_ptr(), w_title.as_ptr(), MB_OK | MB_ICONINFORMATION);
        }
    }

    fn run_core(flag: &str) {
        let exe = install_dir().join("tele2runner_core.exe");
        let _ = Command::new(exe).arg(flag).spawn();
    }

    unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
        match msg {
            WM_APP_TRAY => {
                let ev = (l_param as u32) & 0xFFFF;
                if ev == WM_RBUTTONUP {
                    let menu = CreatePopupMenu();
                    let cfg_m = load_config();
                    let tl = cfg_m.language.as_str();
                    let items: &[(usize, &str)] = &[
                        (ID_OPEN_SETTINGS, tr_tray(tl, "m_settings")),
                        (ID_PREVIEW, tr_tray(tl, "m_preview")),
                        (ID_PLAYER, tr_tray(tl, "m_player")),
                        (ID_TUTORIAL, tr_tray(tl, "m_tutorial")),
                        (ID_BOTTLE, tr_tray(tl, "m_bottle")),
                        (ID_MINIGAME, tr_tray(tl, "m_minigame")),
                        (ID_ACH, tr_tray(tl, "m_ach")),
                        (ID_STEAM_MGR, tr_tray(tl, "m_steam_mgr")),
                        (ID_LIVE_LOGS, tr_tray(tl, "m_live_logs")),
                        (ID_SHOW_STATS, tr_tray(tl, "m_stats")),
                        (ID_BENCH, tr_tray(tl, "m_bench")),
                        (ID_CHECK_DRIVES, tr_tray(tl, "m_check_drives")),
                        (ID_CHECK_UPDATES, tr_update(tl, "btn_check")),
                        (ID_DEV_MODE, tele2runner_core::dev_mode::tr_dev_button(tl)),
                        (ID_DAILY_QUOTE, tr_tray(tl, "m_daily_quote")),
                        (ID_RANDOM_QUOTE, tr_tray(tl, "m_random_quote")),
                        (0, ""),
                        (ID_OPEN_Z, tr_tray(tl, "m_open_z")),
                        (ID_OPEN_CACHE, tr_tray(tl, "m_open_cache")),
                        (ID_OPEN_BIN, tr_tray(tl, "m_open_bin")),
                        (ID_OPEN_CONFIG, tr_tray(tl, "m_open_config")),
                        (ID_OPEN_QUOTES, tr_tray(tl, "m_open_quotes")),
                        (ID_OPEN_STATS_FILE, tr_tray(tl, "m_open_stats")),
                        (ID_OPEN_LOG, tr_tray(tl, "m_open_log")),
                        (0, ""),
                        (ID_ARCHIVE, tr_tray(tl, "m_archive")),
                        (ID_CLEAN_TTL, tr_tray(tl, "m_clean_ttl")),
                        (ID_CLEAN_CACHE, tr_tray(tl, "m_clean_cache")),
                        (ID_DEEP_CLEAN, tr_tray(tl, "m_deep_clean")),
                        (ID_KILL_STEAM, tr_tray(tl, "m_kill_steam")),
                        (ID_RESTART_EXP, tr_tray(tl, "m_restart_exp")),
                        (0, ""),
                        (ID_EXIT, tr_tray(tl, "m_exit")),
                    ];
                    for (id, label) in items {
                        if *id == 0 {
                            AppendMenuW(menu, MF_SEPARATOR, 0, null());
                        } else {
                            let w = to_wide(label);
                            AppendMenuW(menu, MF_STRING, *id, w.as_ptr());
                        }
                    }
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt);
                    SetForegroundWindow(hwnd);
                    TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, null());
                    DestroyMenu(menu);
                } else if ev == WM_LBUTTONDBLCLK {
                    run_core("--settings");
                }
                0
            }
            WM_COMMAND => {
                let id = w_param & 0xFFFF;
                let cfg = load_config();
                match id {
                    ID_OPEN_SETTINGS => run_core("--settings"),
                    ID_PREVIEW => run_core("--preview"),
                    ID_PLAYER => run_core("--player"),
                    ID_TUTORIAL => run_core("--tutorial"),
                    ID_BOTTLE => run_core("--bottle"),
                    ID_ACH => run_core("--achievements"),
                    ID_MINIGAME => run_core("--minigame"),
                    ID_STEAM_MGR => run_core("--steam-manager"),
                    ID_LIVE_LOGS => run_core("--logs"),
                    ID_DEEP_CLEAN => run_core("--deep-clean"),
                    ID_KILL_STEAM => run_core("--kill-steam"),
                    ID_RESTART_EXP => run_core("--restart-explorer"),
                    ID_BENCH => run_core("--bench"),
                    ID_CHECK_DRIVES => run_core("--check-drives"),
                    ID_CHECK_UPDATES => run_core("--check-updates"),
                    ID_DEV_MODE => run_core(tele2runner_core::dev_mode::dev_button_cli_flag()),
                    ID_OPEN_Z => { let z = format!("{}\\", cfg.virtual_drive.trim().trim_end_matches('\\')); open_path(Path::new(&z)); }
                    ID_SHOW_STATS => msg_box(hwnd, tr_tray(&cfg.language, "p_stats"), &format_stats_summary(&cfg)),
                    ID_DAILY_QUOTE => msg_box(hwnd, tr_tray(&cfg.language, "p_daily"), &get_daily_quote()),
                    ID_RANDOM_QUOTE => {
                        let (q, is_rare) = roll_quote();
                        let title = if is_rare { tr_tray(&cfg.language, "p_rare") } else { tr_tray(&cfg.language, "p_quote") };
                        msg_box(hwnd, title, &q);
                    }
                    ID_OPEN_CACHE => open_path(&cfg.cache_dir),
                    ID_OPEN_BIN => open_path(&cfg.bin_dir),
                    ID_OPEN_CONFIG => open_path(&config_path()),
                    ID_OPEN_QUOTES => open_path(&quotes_path()),
                    ID_OPEN_STATS_FILE => open_path(&stats_path()),
                    ID_OPEN_LOG => open_path(&log_path()),
                    ID_ARCHIVE => run_core("--archive-bins"),
                    ID_CLEAN_TTL => {
                        let n = cleanup_expired_bins(&cfg);
                        msg_box(hwnd, tr_tray(&cfg.language, "p_ttl"), &format!("{}: {}", tr_tray(&cfg.language, "p_ttl_msg"), n));
                    }
                    ID_CLEAN_CACHE => run_core("--clean-cache"),
                    ID_EXIT => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_DESTROY => {
                let mut nid: NOTIFYICONDATAW = zeroed();
                nid.cb_size = size_of::<NOTIFYICONDATAW>() as DWORD;
                nid.hwnd = hwnd;
                nid.u_id = 1;
                Shell_NotifyIconW(NIM_DELETE, &mut nid);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub fn run() {
        unsafe {
            let h_inst = GetModuleHandleW(null());
            let ico_path = install_dir().join("tele2runner.ico");
            let ico_w = to_wide(&ico_path.to_string_lossy());
            let custom_ico = if ico_path.is_file() { LoadImageW(null_mut(), ico_w.as_ptr(), 1, 0, 0, 0x0010 | 0x0040) } else { null_mut() };
            let tray_icon = if !custom_ico.is_null() { custom_ico } else { LoadIconW(null_mut(), 32512 as *const WCHAR) };
            let class_name = to_wide("Tele2RunnerRustTrayClass");
            let wc = WNDCLASSW {
                style: 0,
                lpfn_wnd_proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: h_inst,
                h_icon: tray_icon,
                h_cursor: null_mut(),
                hbr_background: null_mut(),
                lpsz_menu_name: null(),
                lpsz_class_name: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let win_title = to_wide("Tele2Runner 1.2.0 Full-Rust Tray");
            let hwnd = CreateWindowExW(
                0, class_name.as_ptr(), win_title.as_ptr(),
                0, 0, 0, 0, 0, null_mut(), null_mut(), h_inst, null_mut(),
            );

            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cb_size = size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hwnd = hwnd;
            nid.u_id = 1;
            nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.u_callback_message = WM_APP_TRAY;
            nid.h_icon = tray_icon;
            let init_cfg = load_config();
            copy_wide_into(&mut nid.sz_tip, tr_tray_tip(&init_cfg.language));
            Shell_NotifyIconW(NIM_ADD, &mut nid);

            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn main() {
    win::run();
}
