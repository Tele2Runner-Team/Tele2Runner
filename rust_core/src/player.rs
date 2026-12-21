#![allow(non_snake_case, non_camel_case_types, dead_code, static_mut_refs)]

pub fn open_media_player_window() {
    #[cfg(target_os = "windows")]
    { win::run_player(); }
    #[cfg(not(target_os = "windows"))]
    { println!("Нативный медиа-плеер доступен на Windows."); }
}

#[cfg(target_os = "windows")]
mod win {
    use std::ffi::OsStr;
    use std::fs;
    use std::mem::zeroed;
    use std::os::windows::ffi::OsStrExt;
    use std::process::Command;
    use std::ptr::{null, null_mut};

    use crate::{install_dir, load_config};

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
    const LBS_NOTIFY: DWORD = 0x0001;
    const LB_ADDSTRING: UINT = 0x0180;
    const LB_SETCURSEL: UINT = 0x0186;
    const LB_GETCURSEL: UINT = 0x0188;
    const LBN_SELCHANGE: usize = 1;

    const WM_DESTROY: UINT = 0x0002;
    const WM_CLOSE: UINT = 0x0010;
    const WM_PAINT: UINT = 0x000F;
    const WM_SETFONT: UINT = 0x0030;
    const WM_SETICON: UINT = 0x0080;
    const WM_COMMAND: UINT = 0x0111;
    const WM_TIMER: UINT = 0x0113;
    const WM_CTLCOLORSTATIC: UINT = 0x0138;
    const WM_CTLCOLORBTN: UINT = 0x0135;
    const WM_CTLCOLORLISTBOX: UINT = 0x0134;

    const SW_SHOW: i32 = 5;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const TRANSPARENT: i32 = 1;
    const OPAQUE: i32 = 2;
    const DEFAULT_CHARSET: DWORD = 1;
    const FW_NORMAL: i32 = 400;
    const FW_BOLD: i32 = 700;
    const IMAGE_ICON: UINT = 1;
    const LR_LOADFROMFILE: UINT = 0x0010;
    const LR_DEFAULTSIZE: UINT = 0x0040;

    const TIMER_PL: usize = 33;
    const ID_PL_LIST: usize = 500;
    const ID_PL_PREV: usize = 501;
    const ID_PL_PLAY: usize = 502;
    const ID_PL_NEXT: usize = 503;
    const ID_PL_LOOP: usize = 504;
    const ID_PL_MP4: usize = 505;
    const ID_PL_DIR: usize = 506;
    const ID_PL_CLOSE: usize = 507;

    fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    #[repr(C)]
    struct POINT { x: i32, y: i32 }
    #[repr(C)]
    struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
    #[repr(C)]
    struct PAINTSTRUCT {
        hdc: HDC, fErase: BOOL, rcPaint: RECT, fRestore: BOOL, fIncUpdate: BOOL, rgbReserved: [u8; 32],
    }
    #[repr(C)]
    struct MSG {
        hwnd: HWND, message: UINT, w_param: WPARAM, l_param: LPARAM, time: DWORD, pt: POINT,
    }
    #[repr(C)]
    struct WNDCLASSW {
        style: UINT,
        lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
        cb_cls_extra: i32, cb_wnd_extra: i32, h_instance: HINSTANCE,
        h_icon: HICON, h_cursor: HCURSOR, hbr_background: HBRUSH,
        lpsz_menu_name: *const WCHAR, lpsz_class_name: *const WCHAR,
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
        fn SendMessageW(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
        fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const WCHAR) -> HCURSOR;
        fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const WCHAR) -> HICON;
        fn LoadImageW(hInst: HINSTANCE, name: *const WCHAR, imgType: UINT, cx: i32, cy: i32, fuLoad: UINT) -> HICON;
        fn GetSystemMetrics(nIndex: i32) -> i32;
        fn BeginPaint(hwnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
        fn EndPaint(hwnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
        fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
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

    fn set_text(hwnd: HWND, s: &str) {
        if !hwnd.is_null() {
            let w = to_wide(s);
            unsafe { SetWindowTextW(hwnd, w.as_ptr()); }
        }
    }

    fn load_app_icon() -> HICON {
        let p = install_dir().join("tele2runner.ico");
        if p.is_file() {
            let w = to_wide(&p.to_string_lossy());
            let ic = unsafe { LoadImageW(null_mut(), w.as_ptr(), IMAGE_ICON, 0, 0, LR_LOADFROMFILE | LR_DEFAULTSIZE) };
            if !ic.is_null() { return ic; }
        }
        unsafe { LoadIconW(null_mut(), 32512 as *const WCHAR) }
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

    const PLAYLIST: &[(&str, &str, &str, &str, COLORREF)] = &[
        ("01. Z: -> D: Cache", "01_speed_cache.mp4", "01_speed_cache.mp3", "Кэширование с облачного Z: (~4-8 МБ/с) на быстрый D: (60-90 МБ/с).", 0x00EC9033),
        ("02. .t2bin и гиганты", "02_t2bin_skip.mp4", "02_t2bin_skip.mp3", "Умная сортировка: мелкие файлы в .t2bin, гиганты >250 МБ — прямо в Cache.", 0x001673F9),
        ("03. Steam --wait", "03_steam_magic.mp4", "03_steam_magic.mp3", "Авто-сворачивание Steam в трей, запуск игры и ожидание выхода.", 0x00F16663),
        ("04. TTL и Pin Games", "04_ttl_pin.mp4", "04_ttl_pin.mp3", "8-часовая автоочистка старых .t2bin и вечная защита любимых игр булавкой.", 0x0008B3EA),
        ("05. Возврат сейвов", "05_sync_saves.mp4", "05_sync_saves.mp3", "Свежие сохранения возвращаются на Z:, а .tmp / .log игнорируются.", 0x005EC522),
    ];

    #[link(name = "winmm")]
    extern "system" {
        fn mciSendStringW(cmd: *const WCHAR, ret: *mut WCHAR, cch: UINT, cb: HWND) -> u32;
    }

    unsafe fn pl_mci(cmd: &str) {
        let w = to_wide(cmd);
        let mut buf = [0u16; 128];
        let _ = mciSendStringW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as UINT, null_mut());
    }

    unsafe fn pl_stop_audio() {
        pl_mci("stop t2pl");
        pl_mci("close t2pl");
    }

    unsafe fn pl_play_audio(idx: usize) {
        pl_stop_audio();
        let mp4 = PLAYLIST[idx.min(PLAYLIST.len() - 1)].1;
        let path = install_dir().join("tutorial_videos").join(mp4);
        if path.is_file() {
            pl_mci(&format!("open \"{}\" type mpegvideo alias t2pl", path.to_string_lossy()));
            pl_mci("play t2pl");
        }
    }

    static mut PL_BG: COLORREF = 0x002B2117;
    static mut PL_IN: COLORREF = 0x0021160E;
    static mut PL_FG: COLORREF = 0x00F5F5F5;
    static mut PL_BG_BR: HBRUSH = null_mut();
    static mut PL_IN_BR: HBRUSH = null_mut();
    static mut PL_IDX: usize = 0;
    static mut PL_FRAME: i32 = 0;
    static mut PL_PLAYING: bool = true;
    static mut PL_LOOP: bool = true;
    static mut PL_LIST: HWND = null_mut();
    static mut PL_TITLE: HWND = null_mut();
    static mut PL_DESC: HWND = null_mut();
    static mut PL_PLAY_BTN: HWND = null_mut();
    static mut PL_LOOP_BTN: HWND = null_mut();

    unsafe fn refresh_labels() {
        let (title, file, _, desc, _) = PLAYLIST[PL_IDX.min(PLAYLIST.len() - 1)];
        set_text(PL_TITLE, &format!("{}   [{}]", title, file));
        set_text(PL_DESC, desc);
        set_text(PL_PLAY_BTN, if PL_PLAYING { "Пауза" } else { "Старт" });
        set_text(PL_LOOP_BTN, if PL_LOOP { "Повтор: ВКЛ" } else { "Повтор: ВЫКЛ" });
        SendMessageW(PL_LIST, LB_SETCURSEL, PL_IDX, 0);
    }

    unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            WM_CTLCOLORLISTBOX => {
                let hdc = w as HDC;
                SetBkMode(hdc, OPAQUE);
                SetTextColor(hdc, PL_FG);
                SetBkColor(hdc, PL_IN);
                PL_IN_BR as LRESULT
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let hdc = w as HDC;
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, PL_FG);
                SetBkColor(hdc, PL_BG);
                PL_BG_BR as LRESULT
            }
            WM_TIMER => {
                if w == TIMER_PL && PL_PLAYING {
                    PL_FRAME += 2;
                    if PL_FRAME >= 180 {
                        PL_FRAME = 0;
                        if !PL_LOOP {
                            PL_IDX = (PL_IDX + 1) % PLAYLIST.len();
                            refresh_labels();
                        }
                    }
                    let rc = RECT { left: 230, top: 44, right: 740, bottom: 300 };
                    InvalidateRect(hwnd, &rc, 1);
                }
                0
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                let accent = PLAYLIST[PL_IDX.min(PLAYLIST.len() - 1)].4;

                let br_screen = CreateSolidBrush(PL_IN);
                let br_track = CreateSolidBrush(rgb(45, 58, 74));
                let br_ac = CreateSolidBrush(accent);
                let br_ok = CreateSolidBrush(rgb(34, 197, 94));

                let screen = RECT { left: 230, top: 44, right: 740, bottom: 292 };
                FillRect(hdc, &screen, br_screen);

                // Анимированные узлы Z: -> D:
                let z_box = RECT { left: 256, top: 122, right: 340, bottom: 204 };
                let d_box = RECT { left: 628, top: 122, right: 712, bottom: 204 };
                FillRect(hdc, &z_box, br_track);
                FillRect(hdc, &d_box, br_ac);

                let prog = (PL_FRAME as i32 * 100) / 180;
                for i in 0..3 {
                    let off = (PL_FRAME * 2 + i * 90) % 256;
                    let pkt = RECT { left: 350 + off, top: 148, right: 380 + off, bottom: 178 };
                    FillRect(hdc, &pkt, if i == 1 { br_ok } else { br_ac });
                }

                // Нижняя шкала прогресса
                let bar_bg = RECT { left: 230, top: 282, right: 740, bottom: 292 };
                let bar_w = (prog * 510) / 100;
                let bar_fg = RECT { left: 230, top: 282, right: 230 + bar_w, bottom: 292 };
                FillRect(hdc, &bar_bg, br_track);
                FillRect(hdc, &bar_fg, br_ac);

                DeleteObject(br_screen as HGDIOBJ);
                DeleteObject(br_track as HGDIOBJ);
                DeleteObject(br_ac as HGDIOBJ);
                DeleteObject(br_ok as HGDIOBJ);
                EndPaint(hwnd, &ps);
                0
            }
            WM_COMMAND => {
                let id = w & 0xFFFF;
                let code = (w >> 16) & 0xFFFF;
                match id {
                    ID_PL_LIST if code == LBN_SELCHANGE => {
                        let sel = SendMessageW(PL_LIST, LB_GETCURSEL, 0, 0) as isize;
                        if sel >= 0 && (sel as usize) < PLAYLIST.len() {
                            PL_IDX = sel as usize;
                            PL_FRAME = 0;
                            refresh_labels();
                            if PL_PLAYING { pl_play_audio(PL_IDX); }
                            InvalidateRect(hwnd, null(), 1);
                        }
                    }
                    ID_PL_PREV => {
                        PL_IDX = if PL_IDX == 0 { PLAYLIST.len() - 1 } else { PL_IDX - 1 };
                        PL_FRAME = 0;
                        refresh_labels();
                        if PL_PLAYING { pl_play_audio(PL_IDX); }
                        InvalidateRect(hwnd, null(), 1);
                    }
                    ID_PL_NEXT => {
                        PL_IDX = (PL_IDX + 1) % PLAYLIST.len();
                        PL_FRAME = 0;
                        refresh_labels();
                        if PL_PLAYING { pl_play_audio(PL_IDX); }
                        InvalidateRect(hwnd, null(), 1);
                    }
                    ID_PL_PLAY => { PL_PLAYING = !PL_PLAYING; refresh_labels(); if PL_PLAYING { pl_play_audio(PL_IDX); } else { pl_stop_audio(); } }
                    ID_PL_LOOP => { PL_LOOP = !PL_LOOP; refresh_labels(); }
                    ID_PL_MP4 => {
                        let file = PLAYLIST[PL_IDX.min(PLAYLIST.len() - 1)].1;
                        let p = install_dir().join("tutorial_videos").join(file);
                        let _ = Command::new("explorer.exe").arg(p).spawn();
                    }
                    ID_PL_DIR => {
                        let dir = install_dir().join("tutorial_videos");
                        let _ = fs::create_dir_all(&dir);
                        let _ = Command::new("explorer.exe").arg(dir).spawn();
                    }
                    ID_PL_CLOSE => { DestroyWindow(hwnd); }
                    _ => {}
                }
                0
            }
            WM_CLOSE => { DestroyWindow(hwnd); 0 }
            WM_DESTROY => { KillTimer(hwnd, TIMER_PL); pl_stop_audio(); PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    pub fn run_player() {
        let cfg = load_config();
        let (bg, inp, fg) = match cfg.theme.to_lowercase().as_str() {
            "light" => (rgb(243, 244, 246), rgb(255, 255, 255), rgb(17, 24, 39)),
            "midnight" => (rgb(10, 14, 26), rgb(12, 18, 34), rgb(226, 232, 240)),
            "dark" => (rgb(24, 24, 27), rgb(39, 39, 42), rgb(244, 244, 245)),
            _ => (rgb(23, 33, 43), rgb(14, 22, 33), rgb(245, 245, 245)),
        };
        unsafe {
            PL_BG = bg; PL_IN = inp; PL_FG = fg;
            PL_BG_BR = CreateSolidBrush(bg);
            PL_IN_BR = CreateSolidBrush(inp);
            PL_IDX = 0; PL_FRAME = 0; PL_PLAYING = true; PL_LOOP = true;

            let h_inst = GetModuleHandleW(null());
            let icon = load_app_icon();
            let cls = to_wide("Tele2RunnerMediaPlayerV13");
            RegisterClassW(&WNDCLASSW {
                style: 0, lpfn_wnd_proc: Some(wnd_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
                h_instance: h_inst, h_icon: icon,
                h_cursor: LoadCursorW(null_mut(), 32512 as *const WCHAR), hbr_background: PL_BG_BR,
                lpsz_menu_name: null(), lpsz_class_name: cls.as_ptr(),
            });

            let w = 776; let h = 446;
            let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), to_wide("Tele2Runner 1.0 beta 2 — Нативный медиа-плеер (5 уроков)").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                x, y, w, h, null_mut(), null_mut(), h_inst, null_mut(),
            );
            SendMessageW(hwnd, WM_SETICON, 0, icon as LPARAM);
            SendMessageW(hwnd, WM_SETICON, 1, icon as LPARAM);

            let f_h = make_font("Segoe UI", 11, true);
            let f_b = make_font("Segoe UI", 9, false);

            create_child("STATIC", "Плейлист уроков 1.0 beta 2:", 0, 0, 16, 14, 200, 22, hwnd, 1, h_inst, f_b);
            PL_LIST = create_child("LISTBOX", "", LBS_NOTIFY | WS_VSCROLL | WS_BORDER | WS_TABSTOP, WS_EX_CLIENTEDGE, 16, 44, 200, 248, hwnd, ID_PL_LIST, h_inst, f_b);
            for (title, _, _, _, _) in PLAYLIST {
                let wt = to_wide(title);
                SendMessageW(PL_LIST, LB_ADDSTRING, 0, wt.as_ptr() as LPARAM);
            }

            PL_TITLE = create_child("STATIC", "", 0, 0, 230, 14, 510, 22, hwnd, 2, h_inst, f_h);
            PL_DESC = create_child("STATIC", "", 0, 0, 230, 304, 510, 40, hwnd, 3, h_inst, f_b);

            create_child("BUTTON", "← Пред.", BS_PUSHBUTTON | WS_TABSTOP, 0, 16, 356, 86, 30, hwnd, ID_PL_PREV, h_inst, f_b);
            PL_PLAY_BTN = create_child("BUTTON", "Пауза", BS_PUSHBUTTON | WS_TABSTOP, 0, 108, 356, 90, 30, hwnd, ID_PL_PLAY, h_inst, f_b);
            create_child("BUTTON", "След. →", BS_PUSHBUTTON | WS_TABSTOP, 0, 204, 356, 86, 30, hwnd, ID_PL_NEXT, h_inst, f_b);
            PL_LOOP_BTN = create_child("BUTTON", "Повтор: ВКЛ", BS_PUSHBUTTON | WS_TABSTOP, 0, 296, 356, 114, 30, hwnd, ID_PL_LOOP, h_inst, f_b);
            create_child("BUTTON", "Открыть MP4", BS_PUSHBUTTON | WS_TABSTOP, 0, 418, 356, 118, 30, hwnd, ID_PL_MP4, h_inst, f_b);
            create_child("BUTTON", "Папка видео", BS_PUSHBUTTON | WS_TABSTOP, 0, 542, 356, 108, 30, hwnd, ID_PL_DIR, h_inst, f_b);
            create_child("BUTTON", "Закрыть", BS_PUSHBUTTON | WS_TABSTOP, 0, 656, 356, 84, 30, hwnd, ID_PL_CLOSE, h_inst, f_b);

            refresh_labels();
            pl_play_audio(0);
            SetTimer(hwnd, TIMER_PL, 33, null());
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);

            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            DeleteObject(PL_BG_BR as HGDIOBJ);
            DeleteObject(PL_IN_BR as HGDIOBJ);
        }
    }
}
