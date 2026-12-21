#![allow(non_snake_case, non_camel_case_types, dead_code, static_mut_refs)]

pub fn open_achievements_window() {
    #[cfg(target_os = "windows")]
    { win::run_achievements_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Окно достижений доступно на Windows."); }
}

pub fn open_minigame_window() {
    #[cfg(target_os = "windows")]
    { win::run_minigame_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Мини-игра доступна на Windows."); }
}

pub fn open_log_viewer_window() {
    #[cfg(target_os = "windows")]
    { win::run_log_viewer_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Просмотрщик логов доступен на Windows."); }
}

pub fn open_steam_manager_window() {
    #[cfg(target_os = "windows")]
    { win::run_steam_manager_window(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Менеджер игр Steam доступен на Windows."); }
}

#[cfg(target_os = "windows")]
mod win {
    use std::ffi::OsStr;
    use std::fs;
    use std::mem::zeroed;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::process::Command;
    use std::ptr::{null, null_mut};
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::{
        clear_log_file, dir_size, human_size, load_config, log_path, read_log_tail,
        read_quote_clicks, save_config,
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
    const WS_VSCROLL: DWORD = 0x0020_0000;
    const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;

    const BS_PUSHBUTTON: DWORD = 0x0000;
    const ES_MULTILINE: DWORD = 0x0004;
    const ES_AUTOVSCROLL: DWORD = 0x0040;
    const ES_AUTOHSCROLL: DWORD = 0x0080;
    const ES_READONLY: DWORD = 0x0800;
    const LBS_NOTIFY: DWORD = 0x0001;
    const LB_ADDSTRING: UINT = 0x0180;
    const LB_RESETCONTENT: UINT = 0x0184;
    const LB_GETCURSEL: UINT = 0x0188;

    const WM_DESTROY: UINT = 0x0002;
    const WM_CLOSE: UINT = 0x0010;
    const WM_PAINT: UINT = 0x000F;
    const WM_SETFONT: UINT = 0x0030;
    const WM_KEYDOWN: UINT = 0x0100;
    const WM_COMMAND: UINT = 0x0111;
    const WM_TIMER: UINT = 0x0113;
    const WM_CTLCOLORSTATIC: UINT = 0x0138;
    const WM_CTLCOLOREDIT: UINT = 0x0133;
    const WM_CTLCOLORBTN: UINT = 0x0135;
    const WM_CTLCOLORLISTBOX: UINT = 0x0134;

    const VK_LEFT: usize = 0x25;
    const VK_RIGHT: usize = 0x27;

    const SW_SHOW: i32 = 5;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const TRANSPARENT: i32 = 1;
    const OPAQUE: i32 = 2;
    const DEFAULT_CHARSET: DWORD = 1;
    const FW_NORMAL: i32 = 400;
    const FW_BOLD: i32 = 700;
    const MB_OK: UINT = 0x0000_0000;
    const MB_ICONINFORMATION: UINT = 0x0000_0040;

    fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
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
        fn GetSystemMetrics(nIndex: i32) -> i32;
        fn BeginPaint(hwnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
        fn EndPaint(hwnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
        fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
        fn MessageBoxW(hwnd: HWND, text: *const WCHAR, caption: *const WCHAR, uType: UINT) -> i32;
        fn SetTimer(hwnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const core::ffi::c_void) -> usize;
        fn KillTimer(hwnd: HWND, uIDEvent: usize) -> BOOL;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
        fn DeleteObject(ho: HGDIOBJ) -> BOOL;
        fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
        fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
        fn SetBkMode(hdc: HDC, mode: i32) -> i32;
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
        let wf = to_wide(face);
        let h = -((size_pt.max(7) * 96) / 72);
        unsafe {
            CreateFontW(h, 0, 0, 0, if bold { FW_BOLD } else { FW_NORMAL }, 0, 0, 0, DEFAULT_CHARSET, 0, 0, 0, 0, wf.as_ptr())
        }
    }

    fn create_child(
        cls: &str, text: &str, style: DWORD, ex: DWORD,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, id: usize, h_inst: HINSTANCE, font: HFONT,
    ) -> HWND {
        let wc = to_wide(cls);
        let wt = to_wide(text);
        let hw = unsafe {
            CreateWindowExW(ex, wc.as_ptr(), wt.as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y, w, h, parent, id as HMENU, h_inst, null_mut())
        };
        if !hw.is_null() && !font.is_null() {
            unsafe { SendMessageW(hw, WM_SETFONT, font as WPARAM, 1); }
        }
        hw
    }

    fn msg_box(hwnd: HWND, title: &str, text: &str) {
        let wt = to_wide(title);
        let wx = to_wide(text);
        unsafe { MessageBoxW(hwnd, wx.as_ptr(), wt.as_ptr(), MB_OK | MB_ICONINFORMATION); }
    }

    fn colors() -> (COLORREF, COLORREF, COLORREF, COLORREF) {
        let cfg = load_config();
        match cfg.theme.to_lowercase().as_str() {
            "light" => (rgb(243, 244, 246), rgb(255, 255, 255), rgb(17, 24, 39), rgb(37, 99, 235)),
            "midnight" => (rgb(10, 14, 26), rgb(12, 18, 34), rgb(226, 232, 240), rgb(99, 102, 241)),
            "dark" => (rgb(24, 24, 27), rgb(39, 39, 42), rgb(244, 244, 245), rgb(249, 115, 22)),
            _ => (rgb(23, 33, 43), rgb(14, 22, 33), rgb(245, 245, 245), rgb(51, 144, 236)),
        }
    }

    static mut EX_BG: COLORREF = 0x002B2117;
    static mut EX_IN: COLORREF = 0x0021160E;
    static mut EX_FG: COLORREF = 0x00F5F5F5;
    static mut EX_AC: COLORREF = 0x00EC9033;
    static mut EX_BG_BR: HBRUSH = null_mut();
    static mut EX_IN_BR: HBRUSH = null_mut();

    unsafe fn init_brushes() {
        let (bg, inp, fg, ac) = colors();
        EX_BG = bg; EX_IN = inp; EX_FG = fg; EX_AC = ac;
        EX_BG_BR = CreateSolidBrush(bg);
        EX_IN_BR = CreateSolidBrush(inp);
    }

    unsafe fn free_brushes() {
        if !EX_BG_BR.is_null() { DeleteObject(EX_BG_BR as HGDIOBJ); EX_BG_BR = null_mut(); }
        if !EX_IN_BR.is_null() { DeleteObject(EX_IN_BR as HGDIOBJ); EX_IN_BR = null_mut(); }
    }

    // -----------------------------------------------------------------------
    // 1. 🏆 Статистика и достижения (--achievements)
    // -----------------------------------------------------------------------
    unsafe extern "system" fn ach_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, EX_FG);
                SetBkColor(hdc, EX_BG);
                EX_BG_BR as LRESULT
            }
            WM_COMMAND => { if (w & 0xFFFF) == 99 { DestroyWindow(hwnd); } 0 }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    pub fn run_achievements_window() {
        let cfg = load_config();
        let (clicks, rares) = read_quote_clicks();
        let cache_sz = dir_size(&cfg.cache_dir);
        let bin_sz = dir_size(&cfg.bin_dir);
        let pinned_cnt = cfg.pinned_games.len();

        let ach = [
            (true, "🚀 Инженер Чёрной Мезы — переехал на чистый Rust 1.0 beta 2"),
            (clicks >= 1, "🎲 Первый клик — покрутил цитату дня или шутку"),
            (clicks >= 10, "📚 Коллекционер — 10+ кликов по цитатам"),
            (rares >= 1, "✨ Ловец удачи — поймал редкую цитату!"),
            (cache_sz > 0, "⚡ Быстрый старт — кэш на D: уже работает"),
            (bin_sz > 0, "🗜️ Архивариус — создан хотя бы один .t2bin"),
            (pinned_cnt >= 1, "📌 Избранное — закреплена игра от TTL-очистки"),
            (cfg.autostart, "🛡️ Страж в трее — включён автозапуск с Windows"),
        ];

        unsafe {
            init_brushes();
            let h_inst = GetModuleHandleW(null());
            let cls = to_wide("Tele2RunnerAchWin");
            RegisterClassW(&WNDCLASSW {
                style: 0, lpfn_wnd_proc: Some(ach_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
                h_instance: h_inst, h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR), hbr_background: EX_BG_BR,
                lpsz_menu_name: null(), lpsz_class_name: cls.as_ptr(),
            });
            let w = 560; let h = 410;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("🏆 Достижения и статистика — Tele2Runner 1.0 beta 2").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );
            let f_h = make_font("Segoe UI", 12, true);
            let f_b = make_font("Segoe UI", 9, false);

            let unlocked = ach.iter().filter(|a| a.0).count();
            create_child("STATIC", &format!("Открыто достижений: {} / {}", unlocked, ach.len()), 0, 0, 20, 14, 510, 26, hwnd, 1, h_inst, f_h);
            create_child("STATIC", &format!("Cache: {}  |  BinCache: {}  |  Цитат: {}  |  Редких: {}", human_size(cache_sz), human_size(bin_sz), clicks, rares), 0, 0, 20, 44, 510, 20, hwnd, 2, h_inst, f_b);

            let mut sy = 76;
            for (i, (ok, text)) in ach.iter().enumerate() {
                let line = format!("{} {}", if *ok { "[✓]" } else { "[  ]" }, text);
                create_child("STATIC", &line, 0, 0, 24, sy, 500, 24, hwnd, 10 + i, h_inst, f_b);
                sy += 30;
            }
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 420, 330, 110, 30, hwnd, 99, h_inst, f_b);

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            free_brushes();
        }
    }

    // -----------------------------------------------------------------------
    // 2. 📦 Мини-игра «Поймай пакет (+50 МБ)» (--minigame)
    // -----------------------------------------------------------------------
    const MG_TIMER: usize = 1;
    static mut MG_PADDLE_X: i32 = 190;
    static mut MG_PKT_X: i32 = 120;
    static mut MG_PKT_Y: i32 = 10;
    static mut MG_PKT_BAD: bool = false;
    static mut MG_SCORE_MB: i32 = 0;
    static mut MG_LIVES: i32 = 3;
    static mut MG_LBL: HWND = null_mut();
    static mut MG_RUNNING: bool = true;

    fn mg_rand() -> u64 {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(99);
        nanos.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
    }

    unsafe extern "system" fn mg_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, EX_FG);
                SetBkColor(hdc, EX_BG);
                EX_BG_BR as LRESULT
            }
            WM_KEYDOWN => {
                if w == VK_LEFT { MG_PADDLE_X = (MG_PADDLE_X - 28).max(16); }
                if w == VK_RIGHT { MG_PADDLE_X = (MG_PADDLE_X + 28).min(380); }
                0
            }
            WM_COMMAND => {
                match w & 0xFFFF {
                    10 => MG_PADDLE_X = (MG_PADDLE_X - 36).max(16),
                    11 => MG_PADDLE_X = (MG_PADDLE_X + 36).min(380),
                    12 => {
                        MG_SCORE_MB = 0;
                        MG_LIVES = 3;
                        MG_PKT_Y = 48;
                        MG_RUNNING = true;
                        SetTimer(hwnd, MG_TIMER, 35, null());
                    }
                    99 => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_TIMER => {
                if w == MG_TIMER && MG_RUNNING {
                    MG_PKT_Y += 8 + (MG_SCORE_MB / 400).min(10);
                    if MG_PKT_Y >= 246 {
                        let hit = MG_PKT_X + 24 >= MG_PADDLE_X && MG_PKT_X <= MG_PADDLE_X + 76;
                        if hit {
                            if MG_PKT_BAD {
                                MG_LIVES -= 1;
                            } else {
                                MG_SCORE_MB += 50;
                            }
                        } else if !MG_PKT_BAD {
                            MG_LIVES -= 1;
                        }
                        if MG_LIVES <= 0 {
                            MG_RUNNING = false;
                            KillTimer(hwnd, MG_TIMER);
                        }
                        MG_PKT_Y = 48;
                        MG_PKT_X = 24 + ((mg_rand() % 380) as i32);
                        MG_PKT_BAD = (mg_rand() % 4) == 0;
                        set_text(MG_LBL, &format!(
                            "Закэшировано: {} МБ   |   Жизни: {}   {}",
                            MG_SCORE_MB, MG_LIVES,
                            if MG_RUNNING { "(стрелки ← → или кнопки)" } else { "— ИГРА ОКОНЧЕНА!" }
                        ));
                    }
                    let rc = RECT { left: 10, top: 44, right: 470, bottom: 280 };
                    InvalidateRect(hwnd, &rc, 1);
                }
                0
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                let field = RECT { left: 16, top: 44, right: 464, bottom: 274 };
                FillRect(hdc, &field, EX_IN_BR);

                let pkt_br = CreateSolidBrush(if MG_PKT_BAD { rgb(239, 68, 68) } else { rgb(34, 197, 94) });
                let pkt = RECT { left: MG_PKT_X, top: MG_PKT_Y, right: MG_PKT_X + 24, bottom: MG_PKT_Y + 24 };
                FillRect(hdc, &pkt, pkt_br);
                DeleteObject(pkt_br as HGDIOBJ);

                let pad_br = CreateSolidBrush(EX_AC);
                let pad = RECT { left: MG_PADDLE_X, top: 252, right: MG_PADDLE_X + 76, bottom: 266 };
                FillRect(hdc, &pad, pad_br);
                DeleteObject(pad_br as HGDIOBJ);

                EndPaint(hwnd, &ps);
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { KillTimer(hwnd, MG_TIMER); PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    pub fn run_minigame_window() {
        unsafe {
            init_brushes();
            MG_PADDLE_X = 190;
            MG_PKT_X = 150;
            MG_PKT_Y = 50;
            MG_PKT_BAD = false;
            MG_SCORE_MB = 0;
            MG_LIVES = 3;
            MG_RUNNING = true;

            let h_inst = GetModuleHandleW(null());
            let cls = to_wide("Tele2RunnerMinigameWin");
            RegisterClassW(&WNDCLASSW {
                style: 0, lpfn_wnd_proc: Some(mg_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
                h_instance: h_inst, h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR), hbr_background: EX_BG_BR,
                lpsz_menu_name: null(), lpsz_class_name: cls.as_ptr(),
            });
            let w = 496; let h = 365;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("📦 Поймай пакет (+50 МБ) — Tele2Runner").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );
            let f_b = make_font("Segoe UI", 9, true);
            MG_LBL = create_child("STATIC", "Закэшировано: 0 МБ   |   Жизни: 3   (стрелки ← → или кнопки)", 0, 0, 16, 14, 448, 22, hwnd, 1, h_inst, f_b);
            create_child("BUTTON", "← Влево", BS_PUSHBUTTON | WS_TABSTOP, 0, 16, 286, 100, 30, hwnd, 10, h_inst, f_b);
            create_child("BUTTON", "Вправо →", BS_PUSHBUTTON | WS_TABSTOP, 0, 124, 286, 100, 30, hwnd, 11, h_inst, f_b);
            create_child("BUTTON", "Заново", BS_PUSHBUTTON | WS_TABSTOP, 0, 232, 286, 110, 30, hwnd, 12, h_inst, f_b);
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 354, 286, 110, 30, hwnd, 99, h_inst, f_b);

            SetTimer(hwnd, MG_TIMER, 35, null());
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            free_brushes();
        }
    }

    // -----------------------------------------------------------------------
    // 3. 📜 Живой просмотрщик логов (--logs)
    // -----------------------------------------------------------------------
    const LOG_TIMER: usize = 2;
    static mut LOG_EDIT: HWND = null_mut();

    unsafe extern "system" fn log_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLOREDIT => {
                let hdc = w as HDC;
                SetBkMode(hdc, OPAQUE);
                SetTextColor(hdc, EX_FG);
                SetBkColor(hdc, EX_IN);
                EX_IN_BR as LRESULT
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, EX_FG);
                SetBkColor(hdc, EX_BG);
                EX_BG_BR as LRESULT
            }
            WM_TIMER => {
                if w == LOG_TIMER { set_text(LOG_EDIT, &read_log_tail(120)); }
                0
            }
            WM_COMMAND => {
                match w & 0xFFFF {
                    10 => set_text(LOG_EDIT, &read_log_tail(120)),
                    11 => { let _ = clear_log_file(); set_text(LOG_EDIT, "Лог очищен."); }
                    12 => { let _ = Command::new("explorer.exe").arg(log_path()).spawn(); }
                    99 => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { KillTimer(hwnd, LOG_TIMER); PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    pub fn run_log_viewer_window() {
        unsafe {
            init_brushes();
            let h_inst = GetModuleHandleW(null());
            let cls = to_wide("Tele2RunnerLogWin");
            RegisterClassW(&WNDCLASSW {
                style: 0, lpfn_wnd_proc: Some(log_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
                h_instance: h_inst, h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR), hbr_background: EX_BG_BR,
                lpsz_menu_name: null(), lpsz_class_name: cls.as_ptr(),
            });
            let w = 700; let h = 440;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("📜 Живые логи — Tele2Runner 1.0 beta 2").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );
            let f_mono = make_font("Consolas", 9, false);
            let f_b = make_font("Segoe UI", 9, false);
            LOG_EDIT = create_child(
                "EDIT", &read_log_tail(120),
                ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY | WS_VSCROLL | WS_BORDER,
                WS_EX_CLIENTEDGE, 16, 14, 652, 336, hwnd, 1, h_inst, f_mono,
            );
            create_child("BUTTON", "Обновить", BS_PUSHBUTTON | WS_TABSTOP, 0, 16, 360, 110, 30, hwnd, 10, h_inst, f_b);
            create_child("BUTTON", "Очистить", BS_PUSHBUTTON | WS_TABSTOP, 0, 134, 360, 110, 30, hwnd, 11, h_inst, f_b);
            create_child("BUTTON", "Открыть файл", BS_PUSHBUTTON | WS_TABSTOP, 0, 252, 360, 130, 30, hwnd, 12, h_inst, f_b);
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 558, 360, 110, 30, hwnd, 99, h_inst, f_b);

            SetTimer(hwnd, LOG_TIMER, 2000, null());
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            free_brushes();
        }
    }

    // -----------------------------------------------------------------------
    // 4. 🚀 Менеджер игр Steam (--steam-manager)
    // -----------------------------------------------------------------------
    static mut SM_LIST: HWND = null_mut();
    static mut SM_FILTER: HWND = null_mut();
    static mut SM_GAMES: Vec<(String, PathBuf)> = Vec::new();

    fn scan_steam_games(filter: &str) -> Vec<(String, PathBuf)> {
        let cfg = load_config();
        let v = cfg.virtual_drive.trim().trim_end_matches('\\');
        let roots = [
            PathBuf::from(format!("{}\\SteamLibrary\\steamapps\\common", v)),
            cfg.cache_dir.clone(),
        ];
        let mut out = Vec::new();
        let f_low = filter.to_lowercase();
        for root in roots {
            if let Ok(rd) = fs::read_dir(&root) {
                for ent in rd.filter_map(|e| e.ok()) {
                    let p = ent.path();
                    if p.is_dir() {
                        let name = ent.file_name().to_string_lossy().to_string();
                        if f_low.is_empty() || name.to_lowercase().contains(&f_low) {
                            let pinned = cfg.pinned_games.iter().any(|g| g.eq_ignore_ascii_case(&name));
                            let tag = if p.starts_with(&cfg.cache_dir) { "[D:]" } else { "[Z:]" };
                            let label = format!("{} {}{}", tag, if pinned { "📌 " } else { "" }, name);
                            out.push((label, p));
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    unsafe fn sm_reload() {
        let q = get_text(SM_FILTER);
        let list = scan_steam_games(&q);
        SendMessageW(SM_LIST, LB_RESETCONTENT, 0, 0);
        for (label, _) in &list {
            let w = to_wide(label);
            SendMessageW(SM_LIST, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
        }
        SM_GAMES = list;
    }

    unsafe extern "system" fn sm_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORLISTBOX | WM_CTLCOLOREDIT => {
                let hdc = w as HDC;
                SetBkMode(hdc, OPAQUE);
                SetTextColor(hdc, EX_FG);
                SetBkColor(hdc, EX_IN);
                EX_IN_BR as LRESULT
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, EX_FG);
                SetBkColor(hdc, EX_BG);
                EX_BG_BR as LRESULT
            }
            WM_COMMAND => {
                match w & 0xFFFF {
                    10 => sm_reload(),
                    11 => {
                        let sel = SendMessageW(SM_LIST, LB_GETCURSEL, 0, 0) as isize;
                        if sel >= 0 && (sel as usize) < SM_GAMES.len() {
                            let p = &SM_GAMES[sel as usize].1;
                            let _ = Command::new("explorer.exe").arg(p).spawn();
                        }
                    }
                    12 => {
                        let sel = SendMessageW(SM_LIST, LB_GETCURSEL, 0, 0) as isize;
                        if sel >= 0 && (sel as usize) < SM_GAMES.len() {
                            let p = &SM_GAMES[sel as usize].1;
                            let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                            let mut cfg = load_config();
                            if let Some(pos) = cfg.pinned_games.iter().position(|g| g.eq_ignore_ascii_case(&name)) {
                                cfg.pinned_games.remove(pos);
                                let _ = save_config(&cfg);
                                msg_box(hwnd, "Менеджер игр", &format!("Откреплено от TTL: {}", name));
                            } else {
                                cfg.pinned_games.push(name.clone());
                                let _ = save_config(&cfg);
                                msg_box(hwnd, "Менеджер игр", &format!("Закреплено от TTL: {}", name));
                            }
                            sm_reload();
                        }
                    }
                    99 => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    pub fn run_steam_manager_window() {
        unsafe {
            init_brushes();
            let h_inst = GetModuleHandleW(null());
            let cls = to_wide("Tele2RunnerSteamMgrWin");
            RegisterClassW(&WNDCLASSW {
                style: 0, lpfn_wnd_proc: Some(sm_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
                h_instance: h_inst, h_icon: LoadIconW(null_mut(), 32512 as *const WCHAR),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR), hbr_background: EX_BG_BR,
                lpsz_menu_name: null(), lpsz_class_name: cls.as_ptr(),
            });
            let w = 620; let h = 440;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("🚀 Менеджер игр Steam — Tele2Runner 1.0 beta 2").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );
            let f_b = make_font("Segoe UI", 9, false);
            create_child("STATIC", "Поиск:", 0, 0, 16, 16, 54, 20, hwnd, 1, h_inst, f_b);
            SM_FILTER = create_child("EDIT", "", ES_AUTOHSCROLL | WS_TABSTOP | WS_BORDER, WS_EX_CLIENTEDGE, 74, 14, 380, 24, hwnd, 2, h_inst, f_b);
            create_child("BUTTON", "Обновить / Найти", BS_PUSHBUTTON | WS_TABSTOP, 0, 464, 14, 128, 24, hwnd, 10, h_inst, f_b);

            SM_LIST = create_child("LISTBOX", "", LBS_NOTIFY | WS_VSCROLL | WS_BORDER | WS_TABSTOP, WS_EX_CLIENTEDGE, 16, 48, 576, 300, hwnd, 3, h_inst, f_b);
            create_child("BUTTON", "Открыть папку", BS_PUSHBUTTON | WS_TABSTOP, 0, 16, 360, 140, 30, hwnd, 11, h_inst, f_b);
            create_child("BUTTON", "Закрепить / Открепить", BS_PUSHBUTTON | WS_TABSTOP, 0, 166, 360, 180, 30, hwnd, 12, h_inst, f_b);
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 482, 360, 110, 30, hwnd, 99, h_inst, f_b);

            sm_reload();
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            free_brushes();
        }
    }
}
