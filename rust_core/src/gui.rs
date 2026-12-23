#![allow(non_snake_case, non_camel_case_types, dead_code, static_mut_refs)]

use crate::Config;

pub struct ProgressWindow {
    #[cfg(target_os = "windows")]
    inner: win::ProgressWin,
    pub cancelled: bool,
}

impl ProgressWindow {
    pub fn new(title_exe: &str, cfg: &Config, initial_quote: &str) -> Self {
        #[cfg(target_os = "windows")]
        {
            Self {
                inner: win::ProgressWin::create(title_exe, cfg, initial_quote),
                cancelled: false,
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (title_exe, cfg, initial_quote);
            Self { cancelled: false }
        }
    }

    pub fn update(&mut self, pct: u32, file_label: &str, detail_label: &str, show_pct_in_title: bool, wait_title: &str) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.inner.update(pct, file_label, detail_label, show_pct_in_title, wait_title);
            self.cancelled = self.inner.is_cancelled();
            !self.cancelled
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (pct, file_label, detail_label, show_pct_in_title, wait_title);
            true
        }
    }

    pub fn pump(&mut self) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.inner.pump();
            self.cancelled = self.inner.is_cancelled();
            !self.cancelled
        }
        #[cfg(not(target_os = "windows"))]
        {
            true
        }
    }

    pub fn close(self) {
        #[cfg(target_os = "windows")]
        {
            self.inner.destroy();
        }
    }
}

pub fn open_settings_window() {
    #[cfg(target_os = "windows")]
    { win::run_settings_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Нативное окно настроек доступно на Windows."); }
}

pub fn open_tutorial_window() {
    #[cfg(target_os = "windows")]
    { win::run_tutorial_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Окно обучения доступно на Windows."); }
}

pub fn open_bottle_window() {
    #[cfg(target_os = "windows")]
    { win::run_bottle_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Окно бутылки удачи доступно на Windows."); }
}

#[cfg(target_os = "windows")]
mod win {
    use std::ffi::OsStr;
    use std::fs;
    use std::mem::zeroed;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use crate::{
        check_github_updates, default_wait_title, format_update_message, open_url_in_browser, tr_ui, tr_update,
        archive_all_bins, backup_config_file, benchmark_cache_disk, check_drives_status,
        cleanup_expired_bins, clear_all_bins, clear_log_file, config_path,
        copy_text_to_clipboard, dashboard_status_line, deep_clean_cache,
        format_stats_summary, get_daily_quote, install_dir, kill_steam_tree,
        load_config, log_path, quotes_path, restart_explorer, restore_latest_backup,
        roll_quote, save_config, stats_path, Config,
    };

    type BOOL = i32;
    type DWORD = u32;
    type UINT = u32;
    type WORD = u16;
    type WCHAR = u16;
    type COLORREF = u32;
    type HWND = *mut core::ffi::c_void;
    type HINSTANCE = *mut core::ffi::c_void;
    type HICON = *mut core::ffi::c_void;
    type HMENU = *mut core::ffi::c_void;
    type HBRUSH = *mut core::ffi::c_void;
    type HPEN = *mut core::ffi::c_void;
    type HCURSOR = *mut core::ffi::c_void;
    type HFONT = *mut core::ffi::c_void;
    type HDC = *mut core::ffi::c_void;
    type HGDIOBJ = *mut core::ffi::c_void;
    type WPARAM = usize;
    type LPARAM = isize;
    type LRESULT = isize;

    const WS_OVERLAPPED: DWORD = 0x0000_0000;
    const WS_CAPTION: DWORD = 0x00C0_0000;
    const WS_SYSMENU: DWORD = 0x0008_0000;
    const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
    const WS_CHILD: DWORD = 0x4000_0000;
    const WS_VISIBLE: DWORD = 0x1000_0000;
    const WS_TABSTOP: DWORD = 0x0001_0000;
    const WS_BORDER: DWORD = 0x0080_0000;
    const WS_EX_TOPMOST: DWORD = 0x0000_0008;
    const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;

    const BS_AUTOCHECKBOX: DWORD = 0x0003;
    const BS_PUSHBUTTON: DWORD = 0x0000;
    const ES_AUTOHSCROLL: DWORD = 0x0080;
    const ES_READONLY: DWORD = 0x0800;
    const CBS_DROPDOWNLIST: DWORD = 0x0003;
    const CB_ADDSTRING: UINT = 0x0143;
    const CB_SETCURSEL: UINT = 0x014E;
    const CB_GETCURSEL: UINT = 0x0147;
    const BM_GETCHECK: UINT = 0x00F0;
    const BM_SETCHECK: UINT = 0x00F1;
    const BST_CHECKED: WPARAM = 1;
    const BST_UNCHECKED: WPARAM = 0;

    const WM_DESTROY: UINT = 0x0002;
    const WM_CLOSE: UINT = 0x0010;
    const WM_PAINT: UINT = 0x000F;
    const WM_ERASEBKGND: UINT = 0x0014;
    const WM_SETFONT: UINT = 0x0030;
    const WM_COMMAND: UINT = 0x0111;
    const WM_TIMER: UINT = 0x0113;
    const WM_CTLCOLORSTATIC: UINT = 0x0138;
    const WM_CTLCOLOREDIT: UINT = 0x0133;
    const WM_CTLCOLORBTN: UINT = 0x0135;
    const WM_CTLCOLORLISTBOX: UINT = 0x0134;

    const SW_SHOW: i32 = 5;
    const SW_HIDE: i32 = 0;
    const PM_REMOVE: UINT = 0x0001;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const TRANSPARENT: i32 = 1;
    const OPAQUE: i32 = 2;
    const DEFAULT_CHARSET: DWORD = 1;
    const FW_NORMAL: i32 = 400;
    const FW_BOLD: i32 = 700;
    const PS_SOLID: i32 = 0;
    const MB_OK: UINT = 0x0000_0000;
    const MB_ICONINFORMATION: UINT = 0x0000_0040;
    const MB_ICONQUESTION: UINT = 0x0000_0020;
    const MB_YESNO: UINT = 0x0000_0004;
    const IDYES: i32 = 6;
    const GWLP_USERDATA: i32 = -21;

    fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    #[derive(Clone, Copy)]
    struct Palette {
        bg: COLORREF,
        card: COLORREF,
        input_bg: COLORREF,
        fg: COLORREF,
        muted: COLORREF,
        accent: COLORREF,
        track: COLORREF,
    }

    fn palette_for(theme: &str) -> Palette {
        match theme.to_lowercase().as_str() {
            "light" => Palette {
                bg: rgb(243, 244, 246),
                card: rgb(255, 255, 255),
                input_bg: rgb(249, 250, 251),
                fg: rgb(17, 24, 39),
                muted: rgb(107, 114, 128),
                accent: rgb(37, 99, 235),
                track: rgb(229, 231, 235),
            },
            "midnight" => Palette {
                bg: rgb(10, 14, 26),
                card: rgb(17, 24, 42),
                input_bg: rgb(12, 18, 34),
                fg: rgb(226, 232, 240),
                muted: rgb(148, 163, 184),
                accent: rgb(99, 102, 241),
                track: rgb(30, 41, 59),
            },
            "dark" => Palette {
                bg: rgb(24, 24, 27),
                card: rgb(39, 39, 42),
                input_bg: rgb(24, 24, 27),
                fg: rgb(244, 244, 245),
                muted: rgb(161, 161, 170),
                accent: rgb(249, 115, 22),
                track: rgb(63, 63, 70),
            },
            _ => Palette {
                bg: rgb(23, 33, 43),
                card: rgb(32, 43, 54),
                input_bg: rgb(14, 22, 33),
                fg: rgb(245, 245, 245),
                muted: rgb(142, 158, 174),
                accent: rgb(51, 144, 236),
                track: rgb(43, 58, 72),
            },
        }
    }

    #[repr(C)]
    struct POINT { x: i32, y: i32 }

    #[repr(C)]
    struct RECT { left: i32, top: i32, right: i32, bottom: i32 }

    #[repr(C)]
    struct PAINTSTRUCT {
        hdc: HDC,
        fErase: BOOL,
        rcPaint: RECT,
        fRestore: BOOL,
        fIncUpdate: BOOL,
        rgbReserved: [u8; 32],
    }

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
        fn PeekMessageW(lpMsg: *mut MSG, hWnd: HWND, min: UINT, max: UINT, wRemoveMsg: UINT) -> BOOL;
        fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
        fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
        fn PostQuitMessage(nExitCode: i32);
        fn DestroyWindow(hwnd: HWND) -> BOOL;
        fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL;
        fn UpdateWindow(hwnd: HWND) -> BOOL;
        fn InvalidateRect(hwnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
        fn SetWindowTextW(hwnd: HWND, lpString: *const WCHAR) -> BOOL;
        fn GetWindowTextW(hwnd: HWND, lpString: *mut WCHAR, nMaxCount: i32) -> i32;
        fn SendMessageW(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
        fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const WCHAR) -> HCURSOR;
        fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const WCHAR) -> HICON;
        fn LoadImageW(hInst: HINSTANCE, name: *const WCHAR, imgType: UINT, cx: i32, cy: i32, fuLoad: UINT) -> HICON;
        fn GetSystemMetrics(nIndex: i32) -> i32;
        fn BeginPaint(hwnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
        fn EndPaint(hwnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
        fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
        fn MessageBoxW(hwnd: HWND, text: *const WCHAR, caption: *const WCHAR, uType: UINT) -> i32;
        fn GetClientRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
        fn SetWindowLongPtrW(hwnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: HWND, nIndex: i32) -> isize;
        fn SetTimer(hwnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const core::ffi::c_void) -> usize;
        fn KillTimer(hwnd: HWND, uIDEvent: usize) -> BOOL;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
        fn CreatePen(iStyle: i32, cWidth: i32, color: COLORREF) -> HPEN;
        fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
        fn DeleteObject(ho: HGDIOBJ) -> BOOL;
        fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
        fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
        fn SetBkMode(hdc: HDC, mode: i32) -> i32;
        fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> BOOL;
        fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
        fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
        fn CreateFontW(
            cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32,
            cWeight: i32, bItalic: DWORD, bUnderline: DWORD, bStrikeOut: DWORD,
            iCharSet: DWORD, iOutPrecision: DWORD, iClipPrecision: DWORD,
            iQuality: DWORD, iPitchAndFamily: DWORD, pszFaceName: *const WCHAR,
        ) -> HFONT;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lpModuleName: *const WCHAR) -> HINSTANCE;
    }

    fn to_wide(s: &str) -> Vec<WCHAR> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    fn get_text(hwnd: HWND) -> String {
        if hwnd.is_null() { return String::new(); }
        let mut buf = vec![0u16; 1024];
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 { return String::new(); }
        String::from_utf16_lossy(&buf[..len as usize]).trim().to_string()
    }

    fn set_text(hwnd: HWND, s: &str) {
        if hwnd.is_null() { return; }
        let w = to_wide(s);
        unsafe { SetWindowTextW(hwnd, w.as_ptr()); }
    }

    fn make_font(face: &str, size_pt: i32, bold: bool) -> HFONT {
        let w_face = to_wide(face);
        let height = -((size_pt.max(7) * 96) / 72);
        unsafe {
            CreateFontW(
                height, 0, 0, 0,
                if bold { FW_BOLD } else { FW_NORMAL },
                0, 0, 0, DEFAULT_CHARSET, 0, 0, 0, 0, w_face.as_ptr(),
            )
        }
    }

    fn set_font(hwnd: HWND, font: HFONT) {
        if !hwnd.is_null() && !font.is_null() {
            unsafe { SendMessageW(hwnd, WM_SETFONT, font as WPARAM, 1); }
        }
    }

    fn msg_box(hwnd: HWND, title: &str, text: &str) {
        let wt = to_wide(title);
        let wx = to_wide(text);
        unsafe { MessageBoxW(hwnd, wx.as_ptr(), wt.as_ptr(), MB_OK | MB_ICONINFORMATION); }
    }

    fn ask_yes_no(hwnd: HWND, title: &str, text: &str) -> bool {
        let wt = to_wide(title);
        let wx = to_wide(text);
        unsafe { MessageBoxW(hwnd, wx.as_ptr(), wt.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES }
    }

    fn open_path(path: &Path) {
        let _ = Command::new("explorer.exe").arg(path).spawn();
    }

    fn create_child(
        class: &str, text: &str, style: DWORD, ex_style: DWORD,
        x: i32, y: i32, w: i32, h: i32,
        parent: HWND, id: usize, h_inst: HINSTANCE, font: HFONT,
    ) -> HWND {
        let wc = to_wide(class);
        let wt = to_wide(text);
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style, wc.as_ptr(), wt.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                x, y, w, h, parent, id as HMENU, h_inst, null_mut(),
            )
        };
        set_font(hwnd, font);
        hwnd
    }

    fn is_checked(hwnd: HWND) -> bool {
        unsafe { SendMessageW(hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED as isize }
    }

    fn set_checked(hwnd: HWND, val: bool) {
        unsafe { SendMessageW(hwnd, BM_SETCHECK, if val { BST_CHECKED } else { BST_UNCHECKED }, 0); }
    }

    fn reg_set_autostart(enabled: bool) {
        let mut c = Command::new("reg");
        if enabled {
            let tray = install_dir().join("tele2runner_tray.exe");
            let val = format!("\"{}\"", tray.display());
            c.args(["add", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Tele2Runner", "/t", "REG_SZ", "/d", &val, "/f"]);
        } else {
            c.args(["delete", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Tele2Runner", "/f"]);
        }
        let _ = crate::hide_console(&mut c).status();
    }

    fn steam_launch_cmd() -> String {
        format!("\"{}\" --wait %command%", install_dir().join("tele2runner_core.exe").display())
    }

    // -----------------------------------------------------------------------
    // 1. Нативное окно прогресса (с троттлингом перерисовки ~50 мс)
    // -----------------------------------------------------------------------
    static PROG_CANCELLED: AtomicBool = AtomicBool::new(false);
    static mut PROG_QUOTE_HWND: HWND = null_mut();
    static mut PROG_BAR_HWND: HWND = null_mut();
    static mut PROG_PCT: u32 = 0;
    static mut PROG_PAL: Palette = Palette {
        bg: 0x002B2117, card: 0x00362B20, input_bg: 0x0021160E,
        fg: 0x00F5F5F5, muted: 0x00AE9E8E, accent: 0x00EC9033, track: 0x00483A2B,
    };
    static mut PROG_BG_BRUSH: HBRUSH = null_mut();
    static mut PROG_ACCENT_BRUSH: HBRUSH = null_mut();
    static mut PROG_TRACK_BRUSH: HBRUSH = null_mut();

    const ID_PROG_CANCEL: usize = 9001;
    const ID_PROG_QUOTE: usize = 9002;

    unsafe extern "system" fn bar_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
        match msg {
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetClientRect(hwnd, &mut rc);
                FillRect(hdc, &rc, PROG_TRACK_BRUSH);
                let w = ((rc.right - rc.left) as u64 * (PROG_PCT.min(100) as u64) / 100) as i32;
                if w > 0 {
                    let fill_rc = RECT { left: 0, top: 0, right: w, bottom: rc.bottom };
                    FillRect(hdc, &fill_rc, PROG_ACCENT_BRUSH);
                }
                EndPaint(hwnd, &ps);
                0
            }
            WM_ERASEBKGND => 1,
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    unsafe extern "system" fn prog_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w_param as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, PROG_PAL.fg);
                SetBkColor(hdc, PROG_PAL.bg);
                PROG_BG_BRUSH as LRESULT
            }
            WM_COMMAND => {
                let id = w_param & 0xFFFF;
                if id == ID_PROG_CANCEL {
                    PROG_CANCELLED.store(true, Ordering::SeqCst);
                } else if id == ID_PROG_QUOTE {
                    let (q, is_rare) = roll_quote();
                    let label = if is_rare { format!("✨ {}", q) } else { q };
                    set_text(PROG_QUOTE_HWND, &label);
                }
                0
            }
            WM_CLOSE => {
                PROG_CANCELLED.store(true, Ordering::SeqCst);
                0
            }
            WM_DESTROY => 0,
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub struct ProgressWin {
        hwnd: HWND,
        lbl_file: HWND,
        lbl_detail: HWND,
        last_paint: Instant,
        last_pct: u32,
    }

    impl ProgressWin {
        pub fn create(title_exe: &str, cfg: &Config, initial_quote: &str) -> Self {
            PROG_CANCELLED.store(false, Ordering::SeqCst);
            let pal = palette_for(&cfg.theme);
            unsafe {
                PROG_PAL = pal;
                PROG_PCT = 0;
                PROG_BG_BRUSH = CreateSolidBrush(pal.bg);
                PROG_ACCENT_BRUSH = CreateSolidBrush(pal.accent);
                PROG_TRACK_BRUSH = CreateSolidBrush(pal.track);

                let h_inst = GetModuleHandleW(null());
                let cls_main = to_wide("Tele2RunnerProgressWin");
                let wc_main = WNDCLASSW {
                    style: 0,
                    lpfn_wnd_proc: Some(prog_wnd_proc),
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance: h_inst,
                    h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                    h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR),
                    hbr_background: PROG_BG_BRUSH,
                    lpsz_menu_name: null(),
                    lpsz_class_name: cls_main.as_ptr(),
                };
                RegisterClassW(&wc_main);

                let cls_bar = to_wide("Tele2RunnerProgressBar");
                let wc_bar = WNDCLASSW {
                    style: 0,
                    lpfn_wnd_proc: Some(bar_wnd_proc),
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance: h_inst,
                    h_icon: null_mut(),
                    h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR),
                    hbr_background: PROG_TRACK_BRUSH,
                    lpsz_menu_name: null(),
                    lpsz_class_name: cls_bar.as_ptr(),
                };
                RegisterClassW(&wc_bar);

                let w = 520;
                let h = 220;
                let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
                let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
                let ex_style = if cfg.window_topmost { WS_EX_TOPMOST } else { 0 };
                let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
                let title = to_wide(&cfg.wait_title);
                let hwnd = CreateWindowExW(
                    ex_style, cls_main.as_ptr(), title.as_ptr(),
                    style, x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
                );

                let f_title = make_font("Segoe UI", 11, true);
                let f_body = make_font("Segoe UI", 9, false);

                let _hdr = create_child("STATIC", &format!("Кэширование: {}", title_exe), 0, 0, 20, 14, 470, 24, hwnd, 10, h_inst, f_title);
                let lbl_file = create_child("STATIC", "Подготовка файлов…", 0, 0, 20, 42, 470, 20, hwnd, 11, h_inst, f_body);
                let bar = CreateWindowExW(
                    0, cls_bar.as_ptr(), to_wide("").as_ptr(),
                    WS_CHILD | WS_VISIBLE, 20, 68, 466, 20, hwnd, 12 as HMENU, h_inst, null_mut(),
                );
                PROG_BAR_HWND = bar;
                let lbl_detail = create_child("STATIC", "0%", 0, 0, 20, 94, 470, 20, hwnd, 13, h_inst, f_body);
                let lbl_quote = create_child("STATIC", initial_quote, 0, 0, 20, 118, 466, 36, hwnd, 14, h_inst, f_body);
                PROG_QUOTE_HWND = lbl_quote;

                let _btn_q = create_child("BUTTON", "Другая шутка", BS_PUSHBUTTON | WS_TABSTOP, 0, 20, 158, 120, 26, hwnd, ID_PROG_QUOTE, h_inst, f_body);
                let _btn_c = create_child("BUTTON", "Отмена", BS_PUSHBUTTON | WS_TABSTOP, 0, 396, 158, 90, 26, hwnd, ID_PROG_CANCEL, h_inst, f_body);

                ShowWindow(hwnd, SW_SHOW);
                UpdateWindow(hwnd);
                Self {
                    hwnd,
                    lbl_file,
                    lbl_detail,
                    last_paint: Instant::now() - Duration::from_secs(1),
                    last_pct: 999,
                }
            }
        }

        pub fn pump(&self) {
            unsafe {
                let mut msg: MSG = zeroed();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }

        pub fn update(&mut self, pct: u32, file_label: &str, detail_label: &str, show_pct_in_title: bool, wait_title: &str) {
            self.pump();
            let now = Instant::now();
            let p = pct.min(100);
            if p != self.last_pct && p < 100 && now.duration_since(self.last_paint) < Duration::from_millis(50) {
                return;
            }
            self.last_paint = now;
            self.last_pct = p;
            unsafe {
                PROG_PCT = p;
                InvalidateRect(PROG_BAR_HWND, null(), 0);
            }
            set_text(self.lbl_file, file_label);
            set_text(self.lbl_detail, detail_label);
            if show_pct_in_title {
                set_text(self.hwnd, &format!("{}% — {}", p, wait_title));
            }
        }

        pub fn is_cancelled(&self) -> bool {
            PROG_CANCELLED.load(Ordering::SeqCst)
        }

        pub fn destroy(self) {
            unsafe {
                if !self.hwnd.is_null() { DestroyWindow(self.hwnd); }
                if !PROG_BG_BRUSH.is_null() { DeleteObject(PROG_BG_BRUSH as HGDIOBJ); PROG_BG_BRUSH = null_mut(); }
                if !PROG_ACCENT_BRUSH.is_null() { DeleteObject(PROG_ACCENT_BRUSH as HGDIOBJ); PROG_ACCENT_BRUSH = null_mut(); }
                if !PROG_TRACK_BRUSH.is_null() { DeleteObject(PROG_TRACK_BRUSH as HGDIOBJ); PROG_TRACK_BRUSH = null_mut(); }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 2. Нативное анимированное «Видео-обучение (6 роликов)» (--tutorial)
    //    GDI-анимация 30 FPS + звук через winmm.dll (mciSendStringW)
    // -----------------------------------------------------------------------
    const ID_TUT_PREV: usize = 7001;
    const ID_TUT_NEXT: usize = 7002;
    const ID_TUT_PLAY: usize = 7003;
    const ID_TUT_VIDEOS: usize = 7004;
    const ID_TUT_CONFIG: usize = 7005;
    const ID_TUT_CLOSE: usize = 7006;
    const TIMER_TUT: usize = 77;

    #[link(name = "winmm")]
    extern "system" {
        fn mciSendStringW(
            lpszCommand: *const WCHAR,
            lpszReturnString: *mut WCHAR,
            cchReturn: UINT,
            hwndCallback: HWND,
        ) -> u32;
    }

    static mut TUT_PAL: Palette = Palette {
        bg: 0x002B2117, card: 0x00362B20, input_bg: 0x0021160E,
        fg: 0x00F5F5F5, muted: 0x00AE9E8E, accent: 0x00EC9033, track: 0x00483A2B,
    };
    static mut TUT_BG: HBRUSH = null_mut();
    static mut TUT_STEP: usize = 0;
    static mut TUT_FRAME: i32 = 0;
    static mut TUT_PLAYING: bool = true;
    static mut TUT_TITLE_HWND: HWND = null_mut();
    static mut TUT_DESC_HWND: HWND = null_mut();
    static mut TUT_PLAY_BTN: HWND = null_mut();

    const TUT_STEPS: &[(&str, &str)] = &[
        ("Шаг 1/6 — Виртуальный диск Z: и локальный кэш D:",
         "Tele2Runner копирует нужные файлы игры с медленного облачного диска Z: на быстрый локальный D:\\Tele2Runner\\Cache и запускает её уже оттуда."),
        ("Шаг 2/6 — Умная сортировка (.t2bin и гиганты)",
         "Мелкие файлы упаковываются в компактные архивы .t2bin (с опцией .xz), а большие файлы свыше лимита идут напрямую в Cache без лишней задержки."),
        ("Шаг 3/6 — Запуск через Steam (--wait)",
         "Вставьте команду запуска в свойства игры в Steam: Tele2Runner сам закэширует файлы, свернёт окно Steam в трей и дождётся выхода из игры."),
        ("Шаг 4/6 — Нативное окно прогресса и скорость",
         "Нативный GDI-индикатор показывает % готовности, скорость в МБ/с, ETA и цитату дня — с троттлингом ~50 мс, чтобы не тормозить копирование."),
        ("Шаг 5/6 — Автоочистка TTL и pinned_games",
         "Старые архивы .t2bin автоматически удаляются через TTL (по умолчанию 8 ч). Любимые игры можно закрепить булавкой 📌 в Менеджере игр Steam."),
        ("Шаг 6/6 — Возврат сейвов на Z: и аварийные утилиты",
         "После выхода из игры свежие сохранения возвращаются обратно на Z:. А если Steam или Проводник зависли — в трее есть кнопки быстрого рестарта."),
    ];

    unsafe fn tut_mci(cmd: &str) {
        let w = to_wide(cmd);
        let mut buf = [0u16; 128];
        let _ = mciSendStringW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as UINT, null_mut());
    }

    unsafe fn tut_stop_audio() {
        tut_mci("stop t2tut");
        tut_mci("close t2tut");
    }

    unsafe fn tut_try_play_step_audio(step_idx: usize) {
        tut_stop_audio();
        let vdir = install_dir().join("tutorial_videos");
        let n = step_idx + 1;
        let candidates = [
            format!("step{}.mp3", n),
            format!("step{}.wav", n),
            format!("0{}.mp3", n),
            format!("0{}.wav", n),
            format!("tutorial_{}.mp3", n),
            format!("tutorial_{}.wav", n),
        ];
        for name in candidates {
            let p = vdir.join(name);
            if p.is_file() {
                let ps = p.to_string_lossy().to_string();
                tut_mci(&format!("open \"{}\" alias t2tut", ps));
                tut_mci("play t2tut");
                break;
            }
        }
    }

    unsafe fn tut_update_labels() {
        let (t, d) = TUT_STEPS[TUT_STEP.min(TUT_STEPS.len() - 1)];
        set_text(TUT_TITLE_HWND, t);
        set_text(TUT_DESC_HWND, d);
        set_text(TUT_PLAY_BTN, if TUT_PLAYING { "Пауза" } else { "Воспроизвести" });
    }

    unsafe extern "system" fn tut_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w_param as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, TUT_PAL.fg);
                SetBkColor(hdc, TUT_PAL.bg);
                TUT_BG as LRESULT
            }
            WM_TIMER => {
                if w_param == TIMER_TUT && TUT_PLAYING {
                    TUT_FRAME = (TUT_FRAME + 2) % 360;
                    let rc = RECT { left: 20, top: 44, right: 600, bottom: 264 };
                    InvalidateRect(hwnd, &rc, 1);
                }
                0
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);

                // Холст «видеоплеера»
                let screen = RECT { left: 20, top: 44, right: 600, bottom: 264 };
                let br_bg = CreateSolidBrush(TUT_PAL.input_bg);
                let br_ac = CreateSolidBrush(TUT_PAL.accent);
                let br_tr = CreateSolidBrush(TUT_PAL.track);
                let br_ok = CreateSolidBrush(rgb(34, 197, 94));
                let br_warn = CreateSolidBrush(rgb(234, 179, 8));
                FillRect(hdc, &screen, br_bg);

                let t = (TUT_FRAME % 180) as i32;
                let progress = (t * 100) / 180;

                // Левый и правый узлы (Z: и D:)
                let box_l = RECT { left: 56, top: 108, right: 156, bottom: 196 };
                let box_r = RECT { left: 464, top: 108, right: 564, bottom: 196 };
                FillRect(hdc, &box_l, br_tr);
                FillRect(hdc, &box_r, br_ac);

                match TUT_STEP {
                    0 => {
                        // Перелёт блоков Z: -> D:
                        for i in 0..3 {
                            let off = (t * 2 + i * 95) % 280;
                            let bx = 166 + off;
                            let pkt = RECT { left: bx, top: 136, right: bx + 34, bottom: 168 };
                            FillRect(hdc, &pkt, br_ok);
                        }
                    }
                    1 => {
                        // Умная сортировка: мелкие в .t2bin (верх), крупные в Cache (низ)
                        let off = (t * 2) % 270;
                        let sm = RECT { left: 166 + off, top: 112, right: 188 + off, bottom: 134 };
                        let lg = RECT { left: 166 + off, top: 162, right: 224 + off, bottom: 194 };
                        FillRect(hdc, &sm, br_warn);
                        FillRect(hdc, &lg, br_ok);
                    }
                    2 => {
                        // Steam + кэширование полосой
                        let w = (progress * 280) / 100;
                        let bar_bg = RECT { left: 170, top: 138, right: 450, bottom: 166 };
                        let bar_fg = RECT { left: 170, top: 138, right: 170 + w, bottom: 166 };
                        FillRect(hdc, &bar_bg, br_tr);
                        FillRect(hdc, &bar_fg, br_ac);
                    }
                    3 => {
                        // Плавный прогресс-бар в стиле Telegram/Rust GUI
                        let w = (progress * 280) / 100;
                        let bar_bg = RECT { left: 170, top: 132, right: 450, bottom: 158 };
                        let bar_fg = RECT { left: 170, top: 132, right: 170 + w, bottom: 158 };
                        FillRect(hdc, &bar_bg, br_tr);
                        FillRect(hdc, &bar_fg, br_ok);
                        let sub_w = ((progress * 180) / 100).max(20);
                        let sub = RECT { left: 170, top: 170, right: 170 + sub_w, bottom: 180 };
                        FillRect(hdc, &sub, br_warn);
                    }
                    4 => {
                        // TTL таймер и щит pinned_games
                        let rem = (280 - (progress * 280) / 100).max(16);
                        let ttl_rc = RECT { left: 170, top: 120, right: 170 + rem, bottom: 144 };
                        FillRect(hdc, &ttl_rc, br_warn);
                        let pin_rc = RECT { left: 170, top: 164, right: 450, bottom: 188 };
                        FillRect(hdc, &pin_rc, br_ok);
                    }
                    _ => {
                        // Обратный поток сейвов D: -> Z:
                        for i in 0..3 {
                            let off = (t * 2 + i * 95) % 280;
                            let bx = 426 - off;
                            let pkt = RECT { left: bx, top: 136, right: bx + 34, bottom: 168 };
                            FillRect(hdc, &pkt, br_warn);
                        }
                    }
                }

                // Нижняя шкала воспроизведения ролика
                let pb_bg = RECT { left: 20, top: 256, right: 600, bottom: 264 };
                let pb_w = (progress * 580) / 100;
                let pb_fg = RECT { left: 20, top: 256, right: 20 + pb_w, bottom: 264 };
                FillRect(hdc, &pb_bg, br_tr);
                FillRect(hdc, &pb_fg, br_ac);

                DeleteObject(br_bg as HGDIOBJ);
                DeleteObject(br_ac as HGDIOBJ);
                DeleteObject(br_tr as HGDIOBJ);
                DeleteObject(br_ok as HGDIOBJ);
                DeleteObject(br_warn as HGDIOBJ);
                EndPaint(hwnd, &ps);
                0
            }
            WM_COMMAND => {
                match w_param & 0xFFFF {
                    ID_TUT_PREV => {
                        TUT_STEP = if TUT_STEP == 0 { TUT_STEPS.len() - 1 } else { TUT_STEP - 1 };
                        TUT_FRAME = 0;
                        tut_update_labels();
                        if TUT_PLAYING { tut_try_play_step_audio(TUT_STEP); }
                        InvalidateRect(hwnd, null(), 1);
                    }
                    ID_TUT_NEXT => {
                        TUT_STEP = (TUT_STEP + 1) % TUT_STEPS.len();
                        TUT_FRAME = 0;
                        tut_update_labels();
                        if TUT_PLAYING { tut_try_play_step_audio(TUT_STEP); }
                        InvalidateRect(hwnd, null(), 1);
                    }
                    ID_TUT_PLAY => {
                        TUT_PLAYING = !TUT_PLAYING;
                        tut_update_labels();
                        if TUT_PLAYING { tut_try_play_step_audio(TUT_STEP); } else { tut_stop_audio(); }
                    }
                    ID_TUT_VIDEOS => {
                        let vids = install_dir().join("tutorial_videos");
                        let _ = fs::create_dir_all(&vids);
                        let mp4 = vids.join(format!("step{}.mp4", TUT_STEP + 1));
                        if mp4.is_file() { open_path(&mp4); } else { open_path(&vids); }
                    }
                    ID_TUT_CONFIG => open_path(&config_path()),
                    ID_TUT_CLOSE => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_TUT);
                tut_stop_audio();
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub fn run_tutorial_window() {
        let cfg = load_config();
        let pal = palette_for(&cfg.theme);
        unsafe {
            TUT_PAL = pal;
            TUT_BG = CreateSolidBrush(pal.bg);
            TUT_STEP = 0;
            TUT_FRAME = 0;
            TUT_PLAYING = true;

            let h_inst = GetModuleHandleW(null());
            let cls = to_wide("Tele2RunnerTutorialWinV12");
            let wc = WNDCLASSW {
                style: 0,
                lpfn_wnd_proc: Some(tut_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: h_inst,
                h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR),
                hbr_background: TUT_BG,
                lpsz_menu_name: null(),
                lpsz_class_name: cls.as_ptr(),
            };
            RegisterClassW(&wc);

            let w = 636;
            let h = 424;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("Tele2Runner 1.2.0 — Видео-обучение (6 роликов)").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );

            let f_h = make_font("Segoe UI", 11, true);
            let f_b = make_font("Segoe UI", 9, false);

            TUT_TITLE_HWND = create_child("STATIC", "", 0, 0, 20, 12, 580, 24, hwnd, 1, h_inst, f_h);
            TUT_DESC_HWND = create_child("STATIC", "", 0, 0, 20, 276, 580, 52, hwnd, 2, h_inst, f_b);

            create_child("BUTTON", "← Назад", BS_PUSHBUTTON | WS_TABSTOP, 0, 20, 340, 88, 30, hwnd, ID_TUT_PREV, h_inst, f_b);
            TUT_PLAY_BTN = create_child("BUTTON", "Пауза", BS_PUSHBUTTON | WS_TABSTOP, 0, 114, 340, 108, 30, hwnd, ID_TUT_PLAY, h_inst, f_b);
            create_child("BUTTON", "Далее →", BS_PUSHBUTTON | WS_TABSTOP, 0, 228, 340, 88, 30, hwnd, ID_TUT_NEXT, h_inst, f_b);
            create_child("BUTTON", "Открыть видео", BS_PUSHBUTTON | WS_TABSTOP, 0, 324, 340, 120, 30, hwnd, ID_TUT_VIDEOS, h_inst, f_b);
            create_child("BUTTON", "config.json", BS_PUSHBUTTON | WS_TABSTOP, 0, 450, 340, 76, 30, hwnd, ID_TUT_CONFIG, h_inst, f_b);
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 532, 340, 68, 30, hwnd, ID_TUT_CLOSE, h_inst, f_b);

            tut_update_labels();
            tut_try_play_step_audio(0);
            SetTimer(hwnd, TIMER_TUT, 33, null());

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            DeleteObject(TUT_BG as HGDIOBJ);
            TUT_BG = null_mut();
        }
    }

    // -----------------------------------------------------------------------
    // 3. Мини-игра «Бутылка удачи» (--bottle) с анимацией GDI
    // -----------------------------------------------------------------------
    const ID_BOT_SPIN: usize = 8001;
    const ID_BOT_CLOSE: usize = 8002;
    const TIMER_BOTTLE: usize = 1;

    static mut BOT_PAL: Palette = Palette {
        bg: 0x002B2117, card: 0x00362B20, input_bg: 0x0021160E,
        fg: 0x00F5F5F5, muted: 0x00AE9E8E, accent: 0x00EC9033, track: 0x00483A2B,
    };
    static mut BOT_BG: HBRUSH = null_mut();
    static mut BOT_ANGLE: f64 = 0.0;
    static mut BOT_SPEED: f64 = 0.0;
    static mut BOT_LBL: HWND = null_mut();

    fn pseudo_rand() -> u64 {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1234567);
        nanos.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
    }

    unsafe extern "system" fn bot_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w_param as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, BOT_PAL.fg);
                SetBkColor(hdc, BOT_PAL.bg);
                BOT_BG as LRESULT
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                let cx = 210;
                let cy = 140;
                let r = 82;

                let pen_ring = CreatePen(PS_SOLID, 2, BOT_PAL.track);
                let old_pen = SelectObject(hdc, pen_ring as HGDIOBJ);
                let old_br = SelectObject(hdc, BOT_BG as HGDIOBJ);
                Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);

                // Рисуем стилизованную бутылку (корпус + горлышко)
                let cos = BOT_ANGLE.cos();
                let sin = BOT_ANGLE.sin();
                let bx1 = cx - (cos * 54.0) as i32;
                let by1 = cy - (sin * 54.0) as i32;
                let bx2 = cx + (cos * 24.0) as i32;
                let by2 = cy + (sin * 24.0) as i32;
                let nx2 = cx + (cos * 68.0) as i32;
                let ny2 = cy + (sin * 68.0) as i32;

                let pen_body = CreatePen(PS_SOLID, 16, BOT_PAL.accent);
                SelectObject(hdc, pen_body as HGDIOBJ);
                let mut pt = POINT { x: 0, y: 0 };
                MoveToEx(hdc, bx1, by1, &mut pt);
                LineTo(hdc, bx2, by2);

                let pen_neck = CreatePen(PS_SOLID, 6, BOT_PAL.fg);
                SelectObject(hdc, pen_neck as HGDIOBJ);
                MoveToEx(hdc, bx2, by2, &mut pt);
                LineTo(hdc, nx2, ny2);

                SelectObject(hdc, old_pen);
                SelectObject(hdc, old_br);
                DeleteObject(pen_ring as HGDIOBJ);
                DeleteObject(pen_body as HGDIOBJ);
                DeleteObject(pen_neck as HGDIOBJ);
                EndPaint(hwnd, &ps);
                0
            }
            WM_TIMER => {
                if w_param == TIMER_BOTTLE {
                    BOT_ANGLE += BOT_SPEED;
                    BOT_SPEED *= 0.94;
                    let rc = RECT { left: 100, top: 45, right: 320, bottom: 240 };
                    InvalidateRect(hwnd, &rc, 1);
                    if BOT_SPEED < 0.02 {
                        KillTimer(hwnd, TIMER_BOTTLE);
                        BOT_SPEED = 0.0;
                        let verdicts = [
                            "Бутылка указывает: запусти бенчмарк D:!",
                            "Бутылка указывает: самое время очистить старый кэш.",
                            "Бутылка указывает: добавь любимую игру в pinned_games!",
                            "Бутылка указывает: попробуй тему Midnight.",
                            "Бутылка указывает: сыграй в игру с Z: прямо сейчас!",
                        ];
                        let pick = verdicts[(pseudo_rand() as usize) % verdicts.len()];
                        let (q, is_rare) = roll_quote();
                        let prefix = if is_rare { "✨ РЕДКИЙ ДРОП! " } else { "" };
                        set_text(BOT_LBL, &format!("{}\n{}{}", pick, prefix, q));
                    }
                }
                0
            }
            WM_COMMAND => {
                match w_param & 0xFFFF {
                    ID_BOT_SPIN => {
                        let extra = ((pseudo_rand() % 100) as f64) / 100.0;
                        BOT_SPEED = 0.55 + extra * 0.45;
                        set_text(BOT_LBL, "Крутится… посмотрим, что выпадет!");
                        SetTimer(hwnd, TIMER_BOTTLE, 24, null());
                    }
                    ID_BOT_CLOSE => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_BOTTLE);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub fn run_bottle_window() {
        let cfg = load_config();
        let pal = palette_for(&cfg.theme);
        unsafe {
            BOT_PAL = pal;
            BOT_BG = CreateSolidBrush(pal.bg);
            BOT_ANGLE = 0.3;
            BOT_SPEED = 0.0;

            let h_inst = GetModuleHandleW(null());
            let cls = to_wide("Tele2RunnerBottleWin");
            let wc = WNDCLASSW {
                style: 0,
                lpfn_wnd_proc: Some(bot_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: h_inst,
                h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR),
                hbr_background: BOT_BG,
                lpsz_menu_name: null(),
                lpsz_class_name: cls.as_ptr(),
            };
            RegisterClassW(&wc);

            let w = 440;
            let h = 380;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("Бутылка удачи — Tele2Runner").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );

            let f_h = make_font("Segoe UI", 11, true);
            let f_b = make_font("Segoe UI", 9, false);
            create_child("STATIC", "Крути бутылку удачи!", 0, 0, 20, 12, 390, 24, hwnd, 1, h_inst, f_h);
            BOT_LBL = create_child("STATIC", "Нажми «Крутить!», чтобы получить совет и шанс на редкую цитату.", 0, 0, 20, 244, 390, 56, hwnd, 2, h_inst, f_b);
            create_child("BUTTON", "Крутить!", BS_PUSHBUTTON | WS_TABSTOP, 0, 20, 306, 130, 30, hwnd, ID_BOT_SPIN, h_inst, f_h);
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 310, 306, 100, 30, hwnd, ID_BOT_CLOSE, h_inst, f_b);

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            DeleteObject(BOT_BG as HGDIOBJ);
            BOT_BG = null_mut();
        }
    }

    // -----------------------------------------------------------------------
    // 4. Полное 5-вкладочное окно настроек (чистый Rust + Win32)
    // -----------------------------------------------------------------------
    const ID_TAB0: usize = 2000;
    const ID_TAB1: usize = 2001;
    const ID_TAB2: usize = 2002;
    const ID_TAB3: usize = 2003;
    const ID_TAB4: usize = 2004;

    const ID_BTN_SAVE: usize = 2100;
    const ID_BTN_CHECK_UPDATES: usize = 2199;
    const ID_BTN_CLOSE: usize = 2101;
    const ID_BTN_ARCHIVE: usize = 2102;
    const ID_BTN_CLEAN_TTL: usize = 2103;
    const ID_BTN_BENCH: usize = 2104;
    const ID_BTN_CLEAN_CACHE: usize = 2105;
    const ID_BTN_CLEAN_BINS: usize = 2106;
    const ID_BTN_STATS: usize = 2107;

    const ID_BTN_COPY_STEAM: usize = 2110;
    const ID_BTN_OPEN_Z: usize = 2111;
    const ID_BTN_OPEN_D: usize = 2112;

    const ID_BTN_OPEN_LOG: usize = 2120;
    const ID_BTN_CLEAR_LOG: usize = 2121;
    const ID_BTN_OPEN_QUOTES: usize = 2122;
    const ID_BTN_OPEN_STATS_FILE: usize = 2123;

    const ID_BTN_PROF_TURBO: usize = 2130;
    const ID_BTN_PROF_SPACE: usize = 2131;
    const ID_BTN_PROF_SAFE: usize = 2132;
    const ID_BTN_PROF_RESET: usize = 2133;

    const ID_BTN_TUTORIAL: usize = 2140;
    const ID_BTN_BOTTLE: usize = 2141;
    const ID_BTN_CHECK_DRIVES: usize = 2142;
    const ID_BTN_DAILY_QUOTE: usize = 2143;
    const ID_BTN_RANDOM_QUOTE: usize = 2144;
    const ID_BTN_OPEN_CONFIG: usize = 2145;
    const ID_BTN_ACH: usize = 2146;
    const ID_BTN_MINIGAME: usize = 2147;
    const ID_BTN_STEAM_MGR: usize = 2148;
    const ID_BTN_LIVE_LOGS: usize = 2149;
    const ID_BTN_DEEP_CLEAN: usize = 2150;
    const ID_BTN_BACKUP: usize = 2151;
    const ID_BTN_RESTORE: usize = 2152;
    const ID_BTN_KILL_STEAM: usize = 2153;
    const ID_BTN_RESTART_EXP: usize = 2154;

    const THEMES: &[&str] = &["Telegram", "Dark", "Midnight", "Light"];
    const LANG_CODES: &[&str] = &["ru", "en", "it", "ja", "zh", "de", "fr", "es", "uk", "pl", "pt", "tr", "ko", "nl", "sv", "cs", "ro", "kk"];
    const LANG_LABELS: &[&str] = &[
        "Русский (ru)",
        "English (en)",
        "Italiano (it)",
        "日本語 (ja)",
        "中文 (简体) (zh)",
        "Deutsch (de)",
        "Français (fr)",
        "Español (es)",
        "Українська (uk)",
        "Polski (pl)",
        "Português (pt)",
        "Türkçe (tr)",
        "한국어 (ko)",
        "Nederlands (nl)",
        "Svenska (sv)",
        "Čeština (cs)",
        "Română (ro)",
        "Қазақша (kk)",
    ];

    struct SettingsState {
        pal: Palette,
        bg_brush: HBRUSH,
        input_brush: HBRUSH,
        tab_groups: [Vec<HWND>; 5],
        // Tab 0: Основные
        ed_vdrive: HWND,
        ed_cache: HWND,
        ed_bin: HWND,
        cb_compressed: HWND,
        cb_skip_unity: HWND,
        cb_sync_back: HWND,
        cb_ignore_temp: HWND,
        cb_cleanup: HWND,
        cb_archive_exit: HWND,
        cb_skip_ui: HWND,
        cb_pct_title: HWND,
        cb_beep: HWND,
        // Tab 1: Кэш и скорость
        ed_ttl: HWND,
        ed_chunk: HWND,
        ed_max_bin: HWND,
        ed_workers: HWND,
        ed_min_free: HWND,
        ed_pinned: HWND,
        // Tab 2: Steam
        cb_close_steam: HWND,
        cb_workshop_dlls: HWND,
        cb_auto_updates: HWND,
        ed_delay: HWND,
        ed_steam_cmd: HWND,
        // Tab 3: Темы и логи
        cmb_theme: HWND,
        cmb_lang: HWND,
        ed_wait_title: HWND,
        ed_font_size: HWND,
        ed_log_max: HWND,
        cb_topmost: HWND,
        cb_show_speed: HWND,
        cb_show_eta: HWND,
        cb_logging: HWND,
        cb_verbose: HWND,
        // Tab 4: Профили и ещё
        cb_autostart: HWND,
    }

    impl SettingsState {
        fn show_tab(&self, idx: usize) {
            for (i, grp) in self.tab_groups.iter().enumerate() {
                let cmd = if i == idx { SW_SHOW } else { SW_HIDE };
                for &h in grp {
                    unsafe { ShowWindow(h, cmd); }
                }
            }
        }

        fn apply_config(&self, cfg: &Config) {
            set_text(self.ed_vdrive, &cfg.virtual_drive);
            set_text(self.ed_cache, &cfg.cache_dir.to_string_lossy());
            set_text(self.ed_bin, &cfg.bin_dir.to_string_lossy());
            set_checked(self.cb_compressed, cfg.use_compressed_bin);
            set_checked(self.cb_skip_unity, cfg.smart_skip_unity);
            set_checked(self.cb_sync_back, cfg.sync_back_to_vdrive);
            set_checked(self.cb_ignore_temp, cfg.ignore_temp_sync_back);
            set_checked(self.cb_cleanup, cfg.cleanup_on_exit);
            set_checked(self.cb_archive_exit, cfg.archive_bin_after_exit);
            set_checked(self.cb_skip_ui, cfg.skip_ui_if_cached);
            set_checked(self.cb_pct_title, cfg.show_percent_in_title);
            set_checked(self.cb_beep, cfg.beep_on_done);

            set_text(self.ed_ttl, &cfg.bin_ttl_hours.to_string());
            set_text(self.ed_chunk, &cfg.chunk_mb.to_string());
            set_text(self.ed_max_bin, &cfg.max_bin_file_mb.to_string());
            set_text(self.ed_workers, &cfg.worker_threads.to_string());
            set_text(self.ed_min_free, &cfg.min_free_gb.to_string());
            set_text(self.ed_pinned, &cfg.pinned_games.join(", "));

            set_checked(self.cb_close_steam, cfg.close_steam_window);
            set_checked(self.cb_workshop_dlls, cfg.copy_workshop_dlls);
            set_checked(self.cb_auto_updates, cfg.auto_check_updates);
            set_text(self.ed_delay, &cfg.launch_delay_sec.to_string());

            let t_idx = THEMES.iter().position(|t| t.eq_ignore_ascii_case(&cfg.theme)).unwrap_or(0);
            unsafe { SendMessageW(self.cmb_theme, CB_SETCURSEL, t_idx, 0); }
            let l_idx = LANG_CODES.iter().position(|c| *c == cfg.language.as_str()).unwrap_or(0);
            unsafe { SendMessageW(self.cmb_lang, CB_SETCURSEL, l_idx, 0); }
            set_text(self.ed_wait_title, &cfg.wait_title);
            set_text(self.ed_font_size, &cfg.font_size.to_string());
            set_text(self.ed_log_max, &cfg.log_max_mb.to_string());
            set_checked(self.cb_topmost, cfg.window_topmost);
            set_checked(self.cb_show_speed, cfg.show_speed);
            set_checked(self.cb_show_eta, cfg.show_eta);
            set_checked(self.cb_logging, cfg.enable_logging);
            set_checked(self.cb_verbose, cfg.verbose_logging);

            set_checked(self.cb_autostart, cfg.autostart);
        }

        fn read_config(&self) -> Config {
            let mut cfg = load_config();
            let v = get_text(self.ed_vdrive);
            if !v.is_empty() { cfg.virtual_drive = v; }
            let c = get_text(self.ed_cache);
            if !c.is_empty() { cfg.cache_dir = PathBuf::from(c); }
            let b = get_text(self.ed_bin);
            if !b.is_empty() { cfg.bin_dir = PathBuf::from(b); }
            cfg.use_compressed_bin = is_checked(self.cb_compressed);
            cfg.smart_skip_unity = is_checked(self.cb_skip_unity);
            cfg.sync_back_to_vdrive = is_checked(self.cb_sync_back);
            cfg.ignore_temp_sync_back = is_checked(self.cb_ignore_temp);
            cfg.cleanup_on_exit = is_checked(self.cb_cleanup);
            cfg.archive_bin_after_exit = is_checked(self.cb_archive_exit);
            cfg.skip_ui_if_cached = is_checked(self.cb_skip_ui);
            cfg.show_percent_in_title = is_checked(self.cb_pct_title);
            cfg.beep_on_done = is_checked(self.cb_beep);

            if let Ok(x) = get_text(self.ed_ttl).parse::<u64>() { cfg.bin_ttl_hours = x; }
            if let Ok(x) = get_text(self.ed_chunk).parse::<usize>() { cfg.chunk_mb = x.max(1); }
            if let Ok(x) = get_text(self.ed_max_bin).parse::<u64>() { cfg.max_bin_file_mb = x.max(1); }
            if let Ok(x) = get_text(self.ed_workers).parse::<u32>() { cfg.worker_threads = x; }
            if let Ok(x) = get_text(self.ed_min_free).parse::<u64>() { cfg.min_free_gb = x; }
            cfg.pinned_games = get_text(self.ed_pinned)
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            cfg.close_steam_window = is_checked(self.cb_close_steam);
            cfg.copy_workshop_dlls = is_checked(self.cb_workshop_dlls);
            cfg.auto_check_updates = is_checked(self.cb_auto_updates);
            if let Ok(x) = get_text(self.ed_delay).parse::<u64>() { cfg.launch_delay_sec = x; }

            let sel = unsafe { SendMessageW(self.cmb_theme, CB_GETCURSEL, 0, 0) } as usize;
            if sel < THEMES.len() { cfg.theme = THEMES[sel].to_string(); }
            let old_lang = cfg.language.clone();
            let l_sel = unsafe { SendMessageW(self.cmb_lang, CB_GETCURSEL, 0, 0) } as usize;
            if l_sel < LANG_CODES.len() {
                cfg.language = LANG_CODES[l_sel].to_string();
                if cfg.language != old_lang {
                    let wt_cur = get_text(self.ed_wait_title);
                    if wt_cur == default_wait_title(&old_lang) {
                        cfg.wait_title = default_wait_title(&cfg.language).to_string();
                    }
                }
            }
            let wt = get_text(self.ed_wait_title);
            if !wt.is_empty() && cfg.language == old_lang { cfg.wait_title = wt; }
            if let Ok(x) = get_text(self.ed_font_size).parse::<i32>() { cfg.font_size = x.clamp(7, 16); }
            if let Ok(x) = get_text(self.ed_log_max).parse::<u64>() { cfg.log_max_mb = x.max(1); }
            cfg.window_topmost = is_checked(self.cb_topmost);
            cfg.show_speed = is_checked(self.cb_show_speed);
            cfg.show_eta = is_checked(self.cb_show_eta);
            cfg.enable_logging = is_checked(self.cb_logging);
            cfg.verbose_logging = is_checked(self.cb_verbose);

            cfg.autostart = is_checked(self.cb_autostart);
            cfg
        }
    }

    unsafe extern "system" fn settings_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsState;
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                if !ptr.is_null() {
                    let st = &*ptr;
                    let hdc = w_param as HDC;
                    SetBkMode(hdc, TRANSPARENT);
                    SetTextColor(hdc, st.pal.fg);
                    SetBkColor(hdc, st.pal.bg);
                    return st.bg_brush as LRESULT;
                }
                DefWindowProcW(hwnd, msg, w_param, l_param)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                if !ptr.is_null() {
                    let st = &*ptr;
                    let hdc = w_param as HDC;
                    SetBkMode(hdc, OPAQUE);
                    SetTextColor(hdc, st.pal.fg);
                    SetBkColor(hdc, st.pal.input_bg);
                    return st.input_brush as LRESULT;
                }
                DefWindowProcW(hwnd, msg, w_param, l_param)
            }
            WM_COMMAND => {
                if ptr.is_null() { return 0; }
                let st = &*ptr;
                let id = w_param & 0xFFFF;
                match id {
                    ID_TAB0 => st.show_tab(0),
                    ID_TAB1 => st.show_tab(1),
                    ID_TAB2 => st.show_tab(2),
                    ID_TAB3 => st.show_tab(3),
                    ID_TAB4 => st.show_tab(4),
                    ID_BTN_SAVE => {
                        let cfg = st.read_config();
                        reg_set_autostart(cfg.autostart);
                        match save_config(&cfg) {
                            Ok(()) => {
                                // Restart tray & reopen settings window with new language/theme/font immediately
                                #[cfg(target_os = "windows")]
                                {
                                    use std::os::windows::process::CommandExt;
                                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                                    if let Ok(exe) = std::env::current_exe() {
                                        if let Some(dir) = exe.parent() {
                                            let tray = dir.join("tele2runner_tray.exe");
                                            if tray.exists() {
                                                let _ = std::process::Command::new("taskkill")
                                                    .args(["/F", "/IM", "tele2runner_tray.exe"])
                                                    .creation_flags(CREATE_NO_WINDOW)
                                                    .status();
                                                let _ = std::process::Command::new(&tray)
                                                    .creation_flags(CREATE_NO_WINDOW)
                                                    .spawn();
                                            }
                                        }
                                        let _ = std::process::Command::new(&exe)
                                            .arg("--settings")
                                            .creation_flags(CREATE_NO_WINDOW)
                                            .spawn();
                                    }
                                }
                                DestroyWindow(hwnd);
                            }
                            Err(e) => msg_box(hwnd, "Tele2Runner", &format!("Failed to save config.json:\n{}", e)),
                        }
                    }
                    ID_BTN_CLOSE => { DestroyWindow(hwnd); }
                    ID_BTN_CHECK_UPDATES => {
                        let cfg = st.read_config();
                        let l = cfg.language.as_str();
                        match check_github_updates(true) {
                            Ok(info) => {
                                let text = format_update_message(&info, l);
                                if info.has_update {
                                    let ans = MessageBoxW(
                                        hwnd,
                                        to_wide(&text).as_ptr(),
                                        to_wide(tr_update(l, "title")).as_ptr(),
                                        0x0000_0004 | 0x0000_0040, // MB_YESNO | MB_ICONINFORMATION
                                    );
                                    if ans == 6 { // IDYES
                                        open_url_in_browser(&info.html_url);
                                    }
                                } else {
                                    msg_box(hwnd, tr_update(l, "title"), &text);
                                }
                            }
                            Err(e) if e == "NONE" => msg_box(hwnd, tr_update(l, "title"), tr_update(l, "no_rel")),
                            Err(e) => msg_box(hwnd, tr_update(l, "title"), &format!("{}:\n{}", tr_update(l, "err_net"), e)),
                        }
                    }
                    ID_BTN_ARCHIVE => {
                        let cfg = st.read_config();
                        let n = archive_all_bins(&cfg);
                        msg_box(hwnd, "Архивация .t2bin", &format!("Сжато файлов в .xz: {}", n));
                    }
                    ID_BTN_CLEAN_TTL => {
                        let cfg = st.read_config();
                        let n = cleanup_expired_bins(&cfg);
                        msg_box(hwnd, "Очистка TTL", &format!("Удалено устаревших архивов: {}", n));
                    }
                    ID_BTN_BENCH => {
                        let cfg = st.read_config();
                        let res = benchmark_cache_disk(&cfg);
                        msg_box(hwnd, "Бенчмарк диска", &res);
                    }
                    ID_BTN_CLEAN_CACHE => {
                        let cfg = st.read_config();
                        if ask_yes_no(hwnd, "Очистить Cache", &format!("Удалить всё содержимое папки?\n{}", cfg.cache_dir.display())) {
                            let _ = fs::remove_dir_all(&cfg.cache_dir);
                            let _ = fs::create_dir_all(&cfg.cache_dir);
                            msg_box(hwnd, "Tele2Runner", "Папка Cache очищена.");
                        }
                    }
                    ID_BTN_CLEAN_BINS => {
                        let cfg = st.read_config();
                        if ask_yes_no(hwnd, "Очистить .t2bin", "Удалить все файлы .t2bin и .t2bin.xz в BinCache?") {
                            let n = clear_all_bins(&cfg);
                            msg_box(hwnd, "Очистка .t2bin", &format!("Удалено файлов: {}", n));
                        }
                    }
                    ID_BTN_STATS => {
                        let cfg = st.read_config();
                        msg_box(hwnd, "Статистика Tele2Runner", &format_stats_summary(&cfg));
                    }
                    ID_BTN_COPY_STEAM => {
                        let cmd = get_text(st.ed_steam_cmd);
                        if copy_text_to_clipboard(&cmd) {
                            msg_box(hwnd, "Steam", "Команда запуска скопирована в буфер обмена!");
                        } else {
                            msg_box(hwnd, "Steam", "Не удалось скопировать в буфер обмена.");
                        }
                    }
                    ID_BTN_OPEN_Z => {
                        let cfg = st.read_config();
                        let z = format!("{}\\", cfg.virtual_drive.trim().trim_end_matches('\\'));
                        open_path(Path::new(&z));
                    }
                    ID_BTN_OPEN_D => {
                        let cfg = st.read_config();
                        open_path(&cfg.cache_dir);
                    }
                    ID_BTN_OPEN_LOG => open_path(&log_path()),
                    ID_BTN_CLEAR_LOG => {
                        if clear_log_file() {
                            msg_box(hwnd, "Логи", "Файл tele2runner.log очищен.");
                        } else {
                            msg_box(hwnd, "Логи", "Не удалось очистить файл логов.");
                        }
                    }
                    ID_BTN_OPEN_QUOTES => open_path(&quotes_path()),
                    ID_BTN_OPEN_STATS_FILE => open_path(&stats_path()),
                    ID_BTN_PROF_TURBO => {
                        let mut cfg = st.read_config();
                        cfg.use_compressed_bin = false;
                        cfg.smart_skip_unity = true;
                        cfg.chunk_mb = 8;
                        cfg.skip_ui_if_cached = true;
                        cfg.archive_bin_after_exit = false;
                        cfg.cleanup_on_exit = false;
                        st.apply_config(&cfg);
                        msg_box(hwnd, "Профиль", "Применён профиль «Турбо-режим (скорость)». Нажмите «Сохранить».");
                    }
                    ID_BTN_PROF_SPACE => {
                        let mut cfg = st.read_config();
                        cfg.use_compressed_bin = true;
                        cfg.archive_bin_after_exit = true;
                        cfg.cleanup_on_exit = true;
                        cfg.bin_ttl_hours = 4;
                        cfg.max_bin_file_mb = 120;
                        st.apply_config(&cfg);
                        msg_box(hwnd, "Профиль", "Применён профиль «Экономия места». Нажмите «Сохранить».");
                    }
                    ID_BTN_PROF_SAFE => {
                        let mut cfg = st.read_config();
                        cfg.sync_back_to_vdrive = true;
                        cfg.ignore_temp_sync_back = true;
                        cfg.auto_check_updates = true;
                        cfg.cleanup_on_exit = false;
                        cfg.enable_logging = true;
                        cfg.verbose_logging = true;
                        st.apply_config(&cfg);
                        msg_box(hwnd, "Профиль", "Применён профиль «Безопасный режим». Нажмите «Сохранить».");
                    }
                    ID_BTN_PROF_RESET => {
                        let cfg = Config::default();
                        st.apply_config(&cfg);
                        msg_box(hwnd, "Профиль", "Поля сброшены по умолчанию. Нажмите «Сохранить».");
                    }
                    ID_BTN_TUTORIAL => {
                        let exe = install_dir().join("tele2runner_core.exe");
                        let _ = Command::new(exe).arg("--tutorial").spawn();
                    }
                    ID_BTN_BOTTLE => {
                        let exe = install_dir().join("tele2runner_core.exe");
                        let _ = Command::new(exe).arg("--bottle").spawn();
                    }
                    ID_BTN_CHECK_DRIVES => {
                        let cfg = st.read_config();
                        msg_box(hwnd, "Проверка дисков", &check_drives_status(&cfg));
                    }
                    ID_BTN_DAILY_QUOTE => msg_box(hwnd, "Цитата дня", &get_daily_quote()),
                    ID_BTN_RANDOM_QUOTE => {
                        let (q, is_rare) = roll_quote();
                        let t = if is_rare { "✨ РЕДКАЯ ЦИТАТА — Tele2Runner" } else { "Игровая шутка — Tele2Runner" };
                        msg_box(hwnd, t, &q);
                    }
                    ID_BTN_OPEN_CONFIG => open_path(&config_path()),
                    ID_BTN_ACH => { let _ = Command::new(install_dir().join("tele2runner_core.exe")).arg("--achievements").spawn(); }
                    ID_BTN_MINIGAME => { let _ = Command::new(install_dir().join("tele2runner_core.exe")).arg("--minigame").spawn(); }
                    ID_BTN_STEAM_MGR => { let _ = Command::new(install_dir().join("tele2runner_core.exe")).arg("--steam-manager").spawn(); }
                    ID_BTN_LIVE_LOGS => { let _ = Command::new(install_dir().join("tele2runner_core.exe")).arg("--logs").spawn(); }
                    ID_BTN_DEEP_CLEAN => { let cfg = st.read_config(); let (n, b) = deep_clean_cache(&cfg); msg_box(hwnd, "Глубокая очистка", &format!("Удалено мусорных файлов: {}\nОсвобождено: {}", n, crate::human_size(b))); }
                    ID_BTN_BACKUP => { match backup_config_file() { Ok(p) => msg_box(hwnd, "Бэкап конфига", &format!("Сохранено:\n{}", p.display())), Err(e) => msg_box(hwnd, "Ошибка", &e) } }
                    ID_BTN_RESTORE => { match restore_latest_backup() { Ok(p) => { let cfg = load_config(); st.apply_config(&cfg); msg_box(hwnd, "Восстановление", &format!("Восстановлено из:\n{}", p.display())); }, Err(e) => msg_box(hwnd, "Ошибка", &e) } }
                    ID_BTN_KILL_STEAM => { kill_steam_tree(); msg_box(hwnd, "Steam", "Команда завершения дерева Steam выполнена."); }
                    ID_BTN_RESTART_EXP => { restart_explorer(); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub fn run_settings_window() {
        let cfg = load_config();
        let pal = palette_for(&cfg.theme);
        unsafe {
            let h_inst = GetModuleHandleW(null());
            let bg_brush = CreateSolidBrush(pal.bg);
            let input_brush = CreateSolidBrush(pal.input_bg);

            let cls = to_wide("Tele2RunnerSettingsWinV11");
            let wc = WNDCLASSW {
                style: 0,
                lpfn_wnd_proc: Some(settings_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: h_inst,
                h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR),
                hbr_background: bg_brush,
                lpsz_menu_name: null(),
                lpsz_class_name: cls.as_ptr(),
            };
            RegisterClassW(&wc);

            let w = 680;
            let h = 556;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let lang = cfg.language.as_str();
            let title = to_wide(tr_ui(lang, "settings_title"));
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );

            let f_h = make_font("Segoe UI", 12, true);
            let f_b = make_font("Segoe UI", 9, false);
            let f_bold = make_font("Segoe UI", 9, true);

            create_child("STATIC", "Tele2Runner 1.2.0 — Full-Rust Ultimate Edition", 0, 0, 20, 8, 620, 22, hwnd, 1, h_inst, f_h);
            create_child("STATIC", &dashboard_status_line(&cfg), 0, 0, 20, 28, 620, 16, hwnd, 2, h_inst, f_b);

            // 5 tab buttons
            create_child("BUTTON", tr_ui(lang, "tab0"), BS_PUSHBUTTON | WS_TABSTOP, 0, 20, 44, 118, 28, hwnd, ID_TAB0, h_inst, f_bold);
            create_child("BUTTON", tr_ui(lang, "tab1"), BS_PUSHBUTTON | WS_TABSTOP, 0, 144, 44, 126, 28, hwnd, ID_TAB1, h_inst, f_bold);
            create_child("BUTTON", tr_ui(lang, "tab2"), BS_PUSHBUTTON | WS_TABSTOP, 0, 276, 44, 96, 28, hwnd, ID_TAB2, h_inst, f_bold);
            create_child("BUTTON", tr_ui(lang, "tab3"), BS_PUSHBUTTON | WS_TABSTOP, 0, 378, 44, 120, 28, hwnd, ID_TAB3, h_inst, f_bold);
            create_child("BUTTON", tr_ui(lang, "tab4"), BS_PUSHBUTTON | WS_TABSTOP, 0, 504, 44, 140, 28, hwnd, ID_TAB4, h_inst, f_bold);

            // ---- Tab 0: Основные ----
            let mut g0 = Vec::new();
            g0.push(create_child("STATIC", tr_ui(lang, "lbl_vdrive"), 0, 0, 24, 90, 160, 20, hwnd, 100, h_inst, f_b));
            let ed_vdrive = create_child("EDIT", &cfg.virtual_drive, ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 190, 88, 90, 22, hwnd, 101, h_inst, f_b);
            g0.push(ed_vdrive);

            g0.push(create_child("STATIC", tr_ui(lang, "lbl_cache"), 0, 0, 24, 120, 160, 20, hwnd, 102, h_inst, f_b));
            let ed_cache = create_child("EDIT", &cfg.cache_dir.to_string_lossy(), ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 190, 118, 450, 22, hwnd, 103, h_inst, f_b);
            g0.push(ed_cache);

            g0.push(create_child("STATIC", tr_ui(lang, "lbl_bin"), 0, 0, 24, 150, 160, 20, hwnd, 104, h_inst, f_b));
            let ed_bin = create_child("EDIT", &cfg.bin_dir.to_string_lossy(), ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 190, 148, 450, 22, hwnd, 105, h_inst, f_b);
            g0.push(ed_bin);

            let cb_compressed = create_child("BUTTON", tr_ui(lang, "cb_compressed"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 188, 300, 22, hwnd, 110, h_inst, f_b);
            let cb_skip_unity = create_child("BUTTON", tr_ui(lang, "cb_skip_unity"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 336, 188, 304, 22, hwnd, 111, h_inst, f_b);
            let cb_sync_back = create_child("BUTTON", tr_ui(lang, "cb_sync_back"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 218, 300, 22, hwnd, 112, h_inst, f_b);
            let cb_ignore_temp = create_child("BUTTON", tr_ui(lang, "cb_ignore_temp"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 336, 218, 304, 22, hwnd, 113, h_inst, f_b);
            let cb_cleanup = create_child("BUTTON", tr_ui(lang, "cb_cleanup"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 248, 300, 22, hwnd, 114, h_inst, f_b);
            let cb_archive_exit = create_child("BUTTON", tr_ui(lang, "cb_archive_exit"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 336, 248, 304, 22, hwnd, 115, h_inst, f_b);
            let cb_skip_ui = create_child("BUTTON", tr_ui(lang, "cb_skip_ui"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 278, 300, 22, hwnd, 116, h_inst, f_b);
            let cb_pct_title = create_child("BUTTON", tr_ui(lang, "cb_pct_title"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 336, 278, 304, 22, hwnd, 117, h_inst, f_b);
            let cb_beep = create_child("BUTTON", tr_ui(lang, "cb_beep"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 308, 300, 22, hwnd, 118, h_inst, f_b);
            g0.extend([cb_compressed, cb_skip_unity, cb_sync_back, cb_ignore_temp, cb_cleanup, cb_archive_exit, cb_skip_ui, cb_pct_title, cb_beep]);

            // ---- Tab 1: Кэш и скорость ----
            let mut g1 = Vec::new();
            g1.push(create_child("STATIC", tr_ui(lang, "lbl_ttl"), 0, 0, 24, 92, 180, 20, hwnd, 200, h_inst, f_b));
            let ed_ttl = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 210, 90, 90, 22, hwnd, 201, h_inst, f_b);
            g1.push(ed_ttl);

            g1.push(create_child("STATIC", tr_ui(lang, "lbl_chunk"), 0, 0, 340, 92, 170, 20, hwnd, 202, h_inst, f_b));
            let ed_chunk = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 520, 90, 90, 22, hwnd, 203, h_inst, f_b);
            g1.push(ed_chunk);

            g1.push(create_child("STATIC", tr_ui(lang, "lbl_max_bin"), 0, 0, 24, 126, 180, 20, hwnd, 204, h_inst, f_b));
            let ed_max_bin = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 210, 124, 90, 22, hwnd, 205, h_inst, f_b);
            g1.push(ed_max_bin);

            g1.push(create_child("STATIC", tr_ui(lang, "lbl_workers"), 0, 0, 340, 126, 170, 20, hwnd, 206, h_inst, f_b));
            let ed_workers = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 520, 124, 90, 22, hwnd, 207, h_inst, f_b);
            g1.push(ed_workers);

            g1.push(create_child("STATIC", tr_ui(lang, "lbl_min_free"), 0, 0, 24, 160, 180, 20, hwnd, 208, h_inst, f_b));
            let ed_min_free = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 210, 158, 90, 22, hwnd, 209, h_inst, f_b);
            g1.push(ed_min_free);

            g1.push(create_child("STATIC", tr_ui(lang, "lbl_pinned"), 0, 0, 24, 198, 420, 20, hwnd, 210, h_inst, f_b));
            let ed_pinned = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 24, 220, 616, 24, hwnd, 211, h_inst, f_b);
            g1.push(ed_pinned);

            g1.push(create_child("BUTTON", tr_ui(lang, "btn_archive"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 270, 190, 30, hwnd, ID_BTN_ARCHIVE, h_inst, f_b));
            g1.push(create_child("BUTTON", tr_ui(lang, "btn_clean_ttl"), BS_PUSHBUTTON | WS_TABSTOP, 0, 228, 270, 190, 30, hwnd, ID_BTN_CLEAN_TTL, h_inst, f_b));
            g1.push(create_child("BUTTON", tr_ui(lang, "btn_bench"), BS_PUSHBUTTON | WS_TABSTOP, 0, 432, 270, 208, 30, hwnd, ID_BTN_BENCH, h_inst, f_b));
            g1.push(create_child("BUTTON", tr_ui(lang, "btn_clean_cache"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 312, 190, 30, hwnd, ID_BTN_CLEAN_CACHE, h_inst, f_b));
            g1.push(create_child("BUTTON", tr_ui(lang, "btn_clean_bins"), BS_PUSHBUTTON | WS_TABSTOP, 0, 228, 312, 190, 30, hwnd, ID_BTN_CLEAN_BINS, h_inst, f_b));
            g1.push(create_child("BUTTON", tr_ui(lang, "btn_stats"), BS_PUSHBUTTON | WS_TABSTOP, 0, 432, 312, 208, 30, hwnd, ID_BTN_STATS, h_inst, f_b));

            // ---- Tab 2: Steam ----
            let mut g2 = Vec::new();
            let cb_close_steam = create_child("BUTTON", tr_ui(lang, "cb_close_steam"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 92, 420, 22, hwnd, 300, h_inst, f_b);
            let cb_workshop_dlls = create_child("BUTTON", tr_ui(lang, "cb_workshop_dlls"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 122, 420, 22, hwnd, 301, h_inst, f_b);
            let cb_auto_updates = create_child("BUTTON", tr_ui(lang, "cb_auto_updates"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 152, 420, 22, hwnd, 302, h_inst, f_b);
            g2.extend([cb_close_steam, cb_workshop_dlls, cb_auto_updates]);

            g2.push(create_child("STATIC", tr_ui(lang, "lbl_delay"), 0, 0, 24, 188, 170, 20, hwnd, 303, h_inst, f_b));
            let ed_delay = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 200, 186, 80, 22, hwnd, 304, h_inst, f_b);
            g2.push(ed_delay);

            g2.push(create_child("STATIC", tr_ui(lang, "lbl_steam_cmd"), 0, 0, 24, 232, 350, 20, hwnd, 305, h_inst, f_b));
            let ed_steam_cmd = create_child("EDIT", &steam_launch_cmd(), ES_AUTOHSCROLL | ES_READONLY | WS_BORDER, WS_EX_CLIENTEDGE, 24, 256, 616, 24, hwnd, 306, h_inst, f_b);
            g2.push(ed_steam_cmd);

            g2.push(create_child("BUTTON", tr_ui(lang, "btn_copy_steam"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 298, 210, 30, hwnd, ID_BTN_COPY_STEAM, h_inst, f_bold));
            g2.push(create_child("BUTTON", tr_ui(lang, "btn_open_z"), BS_PUSHBUTTON | WS_TABSTOP, 0, 250, 298, 185, 30, hwnd, ID_BTN_OPEN_Z, h_inst, f_b));
            g2.push(create_child("BUTTON", tr_ui(lang, "btn_open_d"), BS_PUSHBUTTON | WS_TABSTOP, 0, 450, 298, 190, 30, hwnd, ID_BTN_OPEN_D, h_inst, f_b));

            // ---- Tab 3: Темы и логи ----
            let mut g3 = Vec::new();
            g3.push(create_child("STATIC", tr_ui(lang, "lbl_theme"), 0, 0, 24, 92, 125, 20, hwnd, 400, h_inst, f_b));
            let cmb_theme = create_child("COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 154, 88, 145, 140, hwnd, 401, h_inst, f_b);
            for t in THEMES {
                let wt = to_wide(t);
                SendMessageW(cmb_theme, CB_ADDSTRING, 0, wt.as_ptr() as LPARAM);
            }
            g3.push(cmb_theme);

            g3.push(create_child("STATIC", "Language:", 0, 0, 322, 92, 82, 20, hwnd, 408, h_inst, f_b));
            let cmb_lang = create_child("COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 410, 88, 230, 220, hwnd, 409, h_inst, f_b);
            for lb in LANG_LABELS {
                let wl = to_wide(lb);
                SendMessageW(cmb_lang, CB_ADDSTRING, 0, wl.as_ptr() as LPARAM);
            }
            g3.push(cmb_lang);

            g3.push(create_child("STATIC", tr_ui(lang, "lbl_wait_title"), 0, 0, 24, 126, 175, 20, hwnd, 402, h_inst, f_b));
            let ed_wait_title = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 205, 124, 435, 22, hwnd, 403, h_inst, f_b);
            g3.push(ed_wait_title);

            g3.push(create_child("STATIC", tr_ui(lang, "lbl_font_size"), 0, 0, 24, 160, 160, 20, hwnd, 404, h_inst, f_b));
            let ed_font_size = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 190, 158, 70, 22, hwnd, 405, h_inst, f_b);
            g3.push(ed_font_size);

            g3.push(create_child("STATIC", tr_ui(lang, "lbl_log_max"), 0, 0, 310, 160, 170, 20, hwnd, 406, h_inst, f_b));
            let ed_log_max = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 490, 158, 70, 22, hwnd, 407, h_inst, f_b);
            g3.push(ed_log_max);

            let cb_topmost = create_child("BUTTON", tr_ui(lang, "cb_topmost"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 198, 290, 22, hwnd, 410, h_inst, f_b);
            let cb_show_speed = create_child("BUTTON", tr_ui(lang, "cb_show_speed"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 336, 198, 290, 22, hwnd, 411, h_inst, f_b);
            let cb_show_eta = create_child("BUTTON", tr_ui(lang, "cb_show_eta"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 228, 290, 22, hwnd, 412, h_inst, f_b);
            let cb_logging = create_child("BUTTON", tr_ui(lang, "cb_logging"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 336, 228, 290, 22, hwnd, 413, h_inst, f_b);
            let cb_verbose = create_child("BUTTON", tr_ui(lang, "cb_verbose"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 258, 290, 22, hwnd, 414, h_inst, f_b);
            g3.extend([cb_topmost, cb_show_speed, cb_show_eta, cb_logging, cb_verbose]);

            g3.push(create_child("BUTTON", tr_ui(lang, "btn_open_log"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 304, 145, 30, hwnd, ID_BTN_OPEN_LOG, h_inst, f_b));
            g3.push(create_child("BUTTON", tr_ui(lang, "btn_clear_log"), BS_PUSHBUTTON | WS_TABSTOP, 0, 180, 304, 145, 30, hwnd, ID_BTN_CLEAR_LOG, h_inst, f_b));
            g3.push(create_child("BUTTON", "quotes.txt", BS_PUSHBUTTON | WS_TABSTOP, 0, 336, 304, 145, 30, hwnd, ID_BTN_OPEN_QUOTES, h_inst, f_b));
            g3.push(create_child("BUTTON", "stats.json", BS_PUSHBUTTON | WS_TABSTOP, 0, 492, 304, 148, 30, hwnd, ID_BTN_OPEN_STATS_FILE, h_inst, f_b));

            // ---- Tab 4: Профили и ещё ----
            let mut g4 = Vec::new();
            g4.push(create_child("STATIC", tr_ui(lang, "lbl_profiles"), 0, 0, 24, 90, 300, 20, hwnd, 500, h_inst, f_bold));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_turbo"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 118, 295, 30, hwnd, ID_BTN_PROF_TURBO, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_space"), BS_PUSHBUTTON | WS_TABSTOP, 0, 340, 118, 300, 30, hwnd, ID_BTN_PROF_SPACE, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_safe"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 158, 295, 30, hwnd, ID_BTN_PROF_SAFE, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_reset"), BS_PUSHBUTTON | WS_TABSTOP, 0, 340, 158, 300, 30, hwnd, ID_BTN_PROF_RESET, h_inst, f_b));

            let cb_autostart = create_child("BUTTON", tr_ui(lang, "cb_autostart"), BS_AUTOCHECKBOX | WS_TABSTOP, 0, 24, 206, 560, 22, hwnd, 510, h_inst, f_b);
            g4.push(cb_autostart);

            g4.push(create_child("STATIC", tr_ui(lang, "lbl_extras"), 0, 0, 24, 248, 300, 20, hwnd, 511, h_inst, f_bold));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_tutorial"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 276, 195, 30, hwnd, ID_BTN_TUTORIAL, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_bottle"), BS_PUSHBUTTON | WS_TABSTOP, 0, 232, 276, 195, 30, hwnd, ID_BTN_BOTTLE, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_check_drives"), BS_PUSHBUTTON | WS_TABSTOP, 0, 440, 276, 200, 30, hwnd, ID_BTN_CHECK_DRIVES, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_daily_quote"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 318, 195, 30, hwnd, ID_BTN_DAILY_QUOTE, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_random_quote"), BS_PUSHBUTTON | WS_TABSTOP, 0, 232, 318, 195, 30, hwnd, ID_BTN_RANDOM_QUOTE, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_open_config"), BS_PUSHBUTTON | WS_TABSTOP, 0, 440, 318, 200, 30, hwnd, ID_BTN_OPEN_CONFIG, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_ach"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 358, 145, 28, hwnd, ID_BTN_ACH, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_minigame"), BS_PUSHBUTTON | WS_TABSTOP, 0, 179, 358, 145, 28, hwnd, ID_BTN_MINIGAME, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_steam_mgr"), BS_PUSHBUTTON | WS_TABSTOP, 0, 334, 358, 150, 28, hwnd, ID_BTN_STEAM_MGR, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_live_logs"), BS_PUSHBUTTON | WS_TABSTOP, 0, 494, 358, 146, 28, hwnd, ID_BTN_LIVE_LOGS, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_deep_clean"), BS_PUSHBUTTON | WS_TABSTOP, 0, 24, 396, 118, 28, hwnd, ID_BTN_DEEP_CLEAN, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_backup"), BS_PUSHBUTTON | WS_TABSTOP, 0, 150, 396, 118, 28, hwnd, ID_BTN_BACKUP, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_restore"), BS_PUSHBUTTON | WS_TABSTOP, 0, 276, 396, 114, 28, hwnd, ID_BTN_RESTORE, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_kill_steam"), BS_PUSHBUTTON | WS_TABSTOP, 0, 398, 396, 114, 28, hwnd, ID_BTN_KILL_STEAM, h_inst, f_b));
            g4.push(create_child("BUTTON", tr_ui(lang, "btn_restart_exp"), BS_PUSHBUTTON | WS_TABSTOP, 0, 520, 396, 120, 28, hwnd, ID_BTN_RESTART_EXP, h_inst, f_b));

            // Bottom buttons (always visible)
            create_child("BUTTON", tr_update(lang, "btn_check"), BS_PUSHBUTTON | WS_TABSTOP, 0, 20, 468, 210, 32, hwnd, ID_BTN_CHECK_UPDATES, h_inst, f_b);
            create_child("BUTTON", tr_ui(lang, "btn_save"), BS_PUSHBUTTON | WS_TABSTOP, 0, 396, 468, 130, 32, hwnd, ID_BTN_SAVE, h_inst, f_bold);
            create_child("BUTTON", tr_ui(lang, "btn_close"), BS_PUSHBUTTON | WS_TABSTOP, 0, 536, 468, 104, 32, hwnd, ID_BTN_CLOSE, h_inst, f_b);

            let state = Box::new(SettingsState {
                pal, bg_brush, input_brush,
                tab_groups: [g0, g1, g2, g3, g4],
                ed_vdrive, ed_cache, ed_bin,
                cb_compressed, cb_skip_unity, cb_sync_back, cb_ignore_temp,
                cb_cleanup, cb_archive_exit, cb_skip_ui, cb_pct_title, cb_beep,
                ed_ttl, ed_chunk, ed_max_bin, ed_workers, ed_min_free, ed_pinned,
                cb_close_steam, cb_workshop_dlls, cb_auto_updates, ed_delay, ed_steam_cmd,
                cmb_theme, cmb_lang, ed_wait_title, ed_font_size, ed_log_max,
                cb_topmost, cb_show_speed, cb_show_eta, cb_logging, cb_verbose,
                cb_autostart,
            });
            state.apply_config(&cfg);
            state.show_tab(0);

            let st_ptr = Box::into_raw(state);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, st_ptr as isize);

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let st = Box::from_raw(st_ptr);
            DeleteObject(st.bg_brush as HGDIOBJ);
            DeleteObject(st.input_brush as HGDIOBJ);
        }
    }
}
