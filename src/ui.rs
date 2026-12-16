//! Native Win32 Dashboard & Settings window for Watts (created on demand -> 0 RAM when closed).
//! Compact 740x478 2-column layout (fits both landscape 1366x768 and portrait 768x1366 tablets!).

use crate::config::{ColorTheme, Config, FormatMode, PosMode, is_autostart_enabled, set_autostart};
use crate::power::{
    BatteryHardware, PowerHistory, PowerMode, PowerReading, get_active_power_mode,
    set_active_power_mode,
};
use crate::win32::*;
use crate::AppState;
use std::ptr;

pub const SETTINGS_CLASS_NAME: &str = "WattsSettingsWindowClass";
pub const GRAPH_CLASS_NAME: &str = "WattsGraphControlClass";

pub const FONT_CHOICES: [u32; 8] = [0, 10, 11, 12, 13, 14, 16, 18];
pub const INTERVAL_CHOICES: [u32; 4] = [1000, 2000, 3000, 5000];

/* Control IDs */
const IDC_LBL_BAT1: i32 = 2001;
const IDC_LBL_BAT2: i32 = 2002;
const IDC_LBL_BAT3: i32 = 2003;
const IDC_LBL_BAT4: i32 = 2004;
const IDC_GRAPH: i32 = 2005;
const IDC_LBL_GRAPH_STATS: i32 = 2006;

const IDC_BTN_PWR_SAVER: i32 = 2010;
const IDC_BTN_PWR_BAL: i32 = 2011;
const IDC_BTN_PWR_PERF: i32 = 2012;

const IDC_CHK_ALERT80: i32 = 2020;
const IDC_CHK_ALERT_HIGH: i32 = 2021;
const IDC_CHK_ALERT_LOW: i32 = 2022;

const IDC_CMB_FORMAT: i32 = 2030;
const IDC_CMB_COLOR: i32 = 2031;
const IDC_CMB_FONT: i32 = 2032;
const IDC_CMB_INTERVAL: i32 = 2033;
const IDC_CHK_BOLD: i32 = 2034;
const IDC_CHK_SHADOW: i32 = 2035;

const IDC_LBL_PROFILE: i32 = 2040;
const IDC_CMB_POS: i32 = 2041;
const IDC_BTN_XM10: i32 = 2042;
const IDC_BTN_XM2: i32 = 2043;
const IDC_LBL_XVAL: i32 = 2044;
const IDC_BTN_XP2: i32 = 2045;
const IDC_BTN_XP10: i32 = 2046;
const IDC_BTN_YM5: i32 = 2047;
const IDC_BTN_YM1: i32 = 2048;
const IDC_LBL_YVAL: i32 = 2049;
const IDC_BTN_YP1: i32 = 2050;
const IDC_BTN_YP5: i32 = 2051;
const IDC_BTN_DRAG: i32 = 2052;

const IDC_CHK_CLICKTHROUGH: i32 = 2060;
const IDC_CHK_AUTOSTART: i32 = 2061;

const IDC_BTN_RESET: i32 = 2070;
const IDC_BTN_QUIT: i32 = 2071;
const IDC_BTN_CLOSE: i32 = 2072;

#[inline]
unsafe fn sx(dip: i32, dpi: u32) -> i32 {
    MulDiv(dip, dpi as i32, 96)
}

unsafe fn set_item_text(hwnd: HWND, id: i32, text: &str) {
    let w = to_wide(text);
    SetDlgItemTextW(hwnd, id, w.as_ptr());
}

#[allow(clippy::too_many_arguments)]
unsafe fn make_ctrl(
    parent: HWND,
    hinst: HINSTANCE,
    cls: &str,
    text: &str,
    style: DWORD,
    ex_style: DWORD,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
    font: HFONT,
    dpi: u32,
) -> HWND {
    let c = CreateWindowExW(
        ex_style,
        to_wide(cls).as_ptr(),
        to_wide(text).as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        sx(x, dpi),
        sx(y, dpi),
        sx(w, dpi),
        sx(h, dpi),
        parent,
        id as isize as HMENU,
        hinst,
        ptr::null_mut(),
    );
    if !c.is_null() && !font.is_null() {
        SendMessageW(c, WM_SETFONT, font as WPARAM, 0);
    }
    c
}

unsafe fn add_combo_items(cmb: HWND, items: &[&str]) {
    for &item in items {
        let w = to_wide(item);
        SendMessageW(cmb, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
    }
}

pub unsafe fn register_ui_classes(hinst: HINSTANCE, icon_large: HICON, icon_small: HICON) {
    let settings_cls = to_wide(SETTINGS_CLASS_NAME);
    let swc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: 0,
        lpfnWndProc: Some(settings_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: icon_large,
        hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpszMenuName: ptr::null(),
        lpszClassName: settings_cls.as_ptr(),
        hIconSm: icon_small,
    };
    RegisterClassExW(&swc);

    let graph_cls = to_wide(GRAPH_CLASS_NAME);
    let gwc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(graph_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: ptr::null_mut(),
        hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
        hbrBackground: ptr::null_mut(),
        lpszMenuName: ptr::null(),
        lpszClassName: graph_cls.as_ptr(),
        hIconSm: ptr::null_mut(),
    };
    RegisterClassExW(&gwc);
}

pub unsafe fn open_settings_window(st: &mut AppState) {
    if !st.settings_hwnd.is_null() && IsWindow(st.settings_hwnd) != 0 {
        ShowWindow(st.settings_hwnd, SW_RESTORE);
        SetForegroundWindow(st.settings_hwnd);
        st.hardware = BatteryHardware::query();
        st.last_hw_refresh_ms = GetTickCount64();
        sync_settings_controls(st);
        return;
    }

    st.hardware = BatteryHardware::query();
    st.last_hw_refresh_ms = GetTickCount64();

    let dpi = st.apis.effective_dpi(st.hwnd);
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: sx(740, dpi),
        bottom: sx(478, dpi),
    };
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    AdjustWindowRectEx(&mut rc, style, 0, 0);
    let win_w = rc.right - rc.left;
    let win_h = rc.bottom - rc.top;

    let mut wa = RECT::default();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0);
    let x = wa.left + ((wa.right - wa.left) - win_w) / 2;
    let y = wa.top + ((wa.bottom - wa.top) - win_h) / 2;

    let cls = to_wide(SETTINGS_CLASS_NAME);
    let title = to_wide("Watts \u{2014} Statystyki i Ustawienia");
    let h = CreateWindowExW(
        0,
        cls.as_ptr(),
        title.as_ptr(),
        style,
        x.max(wa.left),
        y.max(wa.top),
        win_w,
        win_h,
        ptr::null_mut(),
        ptr::null_mut(),
        st.hinst,
        ptr::null_mut(),
    );
    if !h.is_null() {
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
    }
}

pub unsafe fn refresh_live_dashboard(st: &AppState) {
    let hwnd = st.settings_hwnd;
    if hwnd.is_null() || IsWindow(hwnd) == 0 {
        return;
    }

    let r: &PowerReading = &st.reading;
    let hw: &BatteryHardware = &st.hardware;

    let state_pl = if r.charging {
        "\u{0142}adowanie"
    } else if r.discharging {
        "pob\u{00F3}r z baterii"
    } else if r.ac_online {
        "zasilacz (pe\u{0142}na)"
    } else {
        "zasilacz"
    };

    let line1 = if r.present {
        format!(
            "Moc: {} ({})  |  Bateria: {}% ({:.1} / {:.1} Wh)",
            r.display_text.split("  ").next().unwrap_or(&r.display_text),
            state_pl,
            r.pct.max(0),
            r.rem_wh,
            r.max_wh
        )
    } else {
        "Brak wykrytej baterii".to_string()
    };

    let line2 = if let Some(health) = hw.health_pct() {
        let wear = (100.0 - health).max(0.0);
        format!(
            "Kondycja: {:.1}% (zu\u{017C}ycie {:.1}%)  |  {:.1} / {:.1} Wh fabr.",
            health,
            wear,
            hw.full_charged_mwh as f64 / 1000.0,
            hw.designed_mwh as f64 / 1000.0
        )
    } else {
        "Kondycja: odczyt niedost\u{0119}pny".to_string()
    };

    let line3 = if hw.valid {
        let v_str = if hw.voltage_mv > 0 {
            format!("{:.2} V", hw.voltage_mv as f64 / 1000.0)
        } else {
            "-- V".to_string()
        };
        let a_str = if hw.voltage_mv > 0 && r.rate_known {
            let amps = (r.watts.abs() * 1000.0) / hw.voltage_mv as f64;
            format!("{:.2} A", amps)
        } else {
            "-- A".to_string()
        };
        let cyc_str = if hw.cycle_count > 0 {
            format!("{}", hw.cycle_count)
        } else {
            "--".to_string()
        };
        format!("Cykle: {}  |  Napi\u{0119}cie: {}  |  Pr\u{0105}d: {}", cyc_str, v_str, a_str)
    } else {
        "Cykle: --  |  Napi\u{0119}cie: --  |  Pr\u{0105}d: --".to_string()
    };

    let line4 = match (r.est_minutes, r.charging) {
        (Some(m), false) if m >= 60 => format!("Szacowany czas na baterii: ~{}h {:02}m", m / 60, m % 60),
        (Some(m), false) => format!("Szacowany czas na baterii: ~{} min", m),
        (Some(m), true) if m >= 60 => format!("Szacowany czas do pe\u{0142}na: ~{}h {:02}m", m / 60, m % 60),
        (Some(m), true) => format!("Szacowany czas do pe\u{0142}na: ~{} min", m),
        _ if r.ac_online && !r.charging && !r.discharging => "Zasilacz sieciowy (bateria na\u{0142}adowana)".to_string(),
        _ => "Szacowany czas: obliczanie...".to_string(),
    };

    set_item_text(hwnd, IDC_LBL_BAT1, &line1);
    set_item_text(hwnd, IDC_LBL_BAT2, &line2);
    set_item_text(hwnd, IDC_LBL_BAT3, &line3);
    set_item_text(hwnd, IDC_LBL_BAT4, &line4);

    let (avg, min_w, max_w) = st.history.stats();
    let window_mins = ((st.history.len() as u64 * st.cfg.interval_ms as u64) / 60_000).max(1);
    let stats_line = if st.history.len() > 0 {
        format!(
            "\u{015A}r.: {:.1} W  |  Min: {:.1} W  |  Maks: {:.1} W  ({} min)",
            avg, min_w, max_w, window_mins
        )
    } else {
        "Zbieranie pr\u{00F3}bek mocy...".to_string()
    };
    set_item_text(hwnd, IDC_LBL_GRAPH_STATS, &stats_line);

    let graph = GetDlgItem(hwnd, IDC_GRAPH);
    if !graph.is_null() {
        InvalidateRect(graph, ptr::null(), 0);
    }
}

pub unsafe fn sync_settings_controls(st: &AppState) {
    let hwnd = st.settings_hwnd;
    if hwnd.is_null() || IsWindow(hwnd) == 0 {
        return;
    }

    refresh_live_dashboard(st);

    let prof = st.cfg.active_profile(st.is_collapsed_tablet);
    let prof_label = if st.is_collapsed_tablet {
        "Aktywny profil: Tryb tabletu (pasek 24 px)"
    } else {
        "Aktywny profil: Tryb laptopa (pasek 48 px)"
    };
    set_item_text(hwnd, IDC_LBL_PROFILE, prof_label);

    SendDlgItemMessageW(hwnd, IDC_CMB_FORMAT, CB_SETCURSEL, st.cfg.format_mode as WPARAM, 0);
    SendDlgItemMessageW(hwnd, IDC_CMB_COLOR, CB_SETCURSEL, st.cfg.color_theme as WPARAM, 0);

    let font_idx = FONT_CHOICES.iter().position(|&v| v == prof.font_size_dip).unwrap_or(0);
    SendDlgItemMessageW(hwnd, IDC_CMB_FONT, CB_SETCURSEL, font_idx, 0);

    let int_idx = INTERVAL_CHOICES.iter().position(|&v| v == st.cfg.interval_ms).unwrap_or(1);
    SendDlgItemMessageW(hwnd, IDC_CMB_INTERVAL, CB_SETCURSEL, int_idx, 0);

    CheckDlgButton(hwnd, IDC_CHK_BOLD, if st.cfg.bold_text { BST_CHECKED } else { BST_UNCHECKED });
    CheckDlgButton(hwnd, IDC_CHK_SHADOW, if st.cfg.drop_shadow { BST_CHECKED } else { BST_UNCHECKED });

    SendDlgItemMessageW(hwnd, IDC_CMB_POS, CB_SETCURSEL, prof.pos_mode as WPARAM, 0);

    let x_txt = if prof.pos_mode == PosMode::Custom {
        format!("{} px", prof.custom_right_offset_dip)
    } else {
        format!("{:+} px", prof.offset_x_dip)
    };
    set_item_text(hwnd, IDC_LBL_XVAL, &x_txt);
    set_item_text(hwnd, IDC_LBL_YVAL, &format!("{:+} px", prof.offset_y_dip));

    let drag_txt = if st.drag_mode {
        "Zako\u{0144}cz przesuwanie (zablokuj)"
    } else {
        "Przesu\u{0144} r\u{0119}cznie na pasku (palcem / myszk\u{0105})"
    };
    set_item_text(hwnd, IDC_BTN_DRAG, drag_txt);

    CheckDlgButton(hwnd, IDC_CHK_CLICKTHROUGH, if st.cfg.click_through { BST_CHECKED } else { BST_UNCHECKED });
    CheckDlgButton(hwnd, IDC_CHK_AUTOSTART, if is_autostart_enabled() { BST_CHECKED } else { BST_UNCHECKED });

    CheckDlgButton(hwnd, IDC_CHK_ALERT80, if st.cfg.alert_charge_80 { BST_CHECKED } else { BST_UNCHECKED });
    CheckDlgButton(hwnd, IDC_CHK_ALERT_HIGH, if st.cfg.alert_high_drain { BST_CHECKED } else { BST_UNCHECKED });
    CheckDlgButton(hwnd, IDC_CHK_ALERT_LOW, if st.cfg.alert_low_battery { BST_CHECKED } else { BST_UNCHECKED });

    // Highlight active Windows 11 Power Mode
    let pm = get_active_power_mode(&st.apis);
    set_item_text(hwnd, IDC_BTN_PWR_SAVER, if pm == PowerMode::Saver { "\u{25CF} Oszcz\u{0119}dzanie" } else { "Oszcz\u{0119}dzanie" });
    set_item_text(hwnd, IDC_BTN_PWR_BAL, if pm == PowerMode::Balanced { "\u{25CF} Zr\u{00F3}wnowa\u{017C}ony" } else { "Zr\u{00F3}wnowa\u{017C}ony" });
    set_item_text(hwnd, IDC_BTN_PWR_PERF, if pm == PowerMode::Performance { "\u{25CF} Wydajno\u{015B}\u{0107}" } else { "Wydajno\u{015B}\u{0107}" });
}

/* -------------------------------------------------------------------------- */
/* Custom Lightweight GDI Power History Graph Control                         */
/* -------------------------------------------------------------------------- */

unsafe extern "system" fn graph_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !hdc.is_null() {
                if let Some(st) = crate::app_state() {
                    paint_history_graph(hwnd, hdc, &st.history, st.settings_small_font);
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint_history_graph(hwnd: HWND, hdc: HDC, history: &PowerHistory, font: HFONT) {
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    // Double-buffer in memory DC for zero flicker
    let mem_dc = CreateCompatibleDC(hdc);
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut std::ffi::c_void = ptr::null_mut();
    let bmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
    if mem_dc.is_null() || bmp.is_null() {
        if !bmp.is_null() { DeleteObject(bmp); }
        if !mem_dc.is_null() { DeleteDC(mem_dc); }
        return;
    }
    let old_bmp = SelectObject(mem_dc, bmp);

    // Sleek dark slate canvas
    let bg_br = CreateSolidBrush(rgb(24, 28, 34));
    FillRect(mem_dc, &rc, bg_br);
    DeleteObject(bg_br);

    let pad_l = 34;
    let pad_r = 8;
    let pad_t = 10;
    let pad_b = 10;
    let plot_w = (w - pad_l - pad_r).max(10);
    let plot_h = (h - pad_t - pad_b).max(10);

    // Determine Y-axis scale (rounded nicely to 10/15/20/30/45/60/90 W)
    let (_, _, raw_max) = history.stats();
    let max_scale: f64 = if raw_max <= 10.0 {
        10.0
    } else if raw_max <= 15.0 {
        15.0
    } else if raw_max <= 25.0 {
        25.0
    } else if raw_max <= 40.0 {
        40.0
    } else if raw_max <= 65.0 {
        65.0
    } else {
        ((raw_max / 10.0).ceil() * 10.0).max(100.0)
    };

    // Gridlines + Y-axis labels
    let grid_pen = CreatePen(PS_DOT, 1, rgb(52, 58, 68));
    let old_pen = SelectObject(mem_dc, grid_pen);
    let old_font = if !font.is_null() { SelectObject(mem_dc, font) } else { ptr::null_mut() };
    SetBkMode(mem_dc, TRANSPARENT);
    SetTextColor(mem_dc, rgb(148, 163, 184));

    for step in 0..=2 {
        let frac = step as f64 / 2.0; // 0.0 (top), 0.5 (mid), 1.0 (bottom)
        let y = pad_t + (plot_h as f64 * frac) as i32;
        MoveToEx(mem_dc, pad_l, y, ptr::null_mut());
        LineTo(mem_dc, w - pad_r, y);

        let val_w = max_scale * (1.0 - frac);
        let lbl = to_wide(&format!("{:.0}W", val_w));
        let mut tr = RECT { left: 2, top: y - 7, right: pad_l - 4, bottom: y + 8 };
        DrawTextW(mem_dc, lbl.as_ptr(), -1, &mut tr, DT_SINGLELINE | DT_RIGHT | DT_VCENTER | DT_NOPREFIX);
    }

    let n = history.len();
    if n >= 2 {
        let last = history.get(n - 1);
        let line_color = if last.charging {
            rgb(74, 222, 128) // Emerald green when charging
        } else if last.abs_watts_tenths >= 250 {
            rgb(251, 191, 36) // Amber for high drain
        } else {
            rgb(56, 189, 248) // Crisp sky cyan for normal discharge
        };

        let fill_color = if last.charging {
            rgb(26, 62, 46)
        } else if last.abs_watts_tenths >= 250 {
            rgb(64, 52, 26)
        } else {
            rgb(26, 52, 70)
        };

        // Build filled polygon points + curve points
        let mut pts: Vec<POINT> = Vec::with_capacity(n + 2);
        let denom = (n - 1).max(1) as f64;
        for i in 0..n {
            let s = history.get(i);
            let wv = s.abs_watts_tenths as f64 / 10.0;
            let px = pad_l + ((i as f64 / denom) * plot_w as f64) as i32;
            let py = pad_t + plot_h - ((wv / max_scale).clamp(0.0, 1.0) * plot_h as f64) as i32;
            pts.push(POINT { x: px, y: py });
        }

        // Subtle filled area under the curve
        let mut poly = pts.clone();
        poly.push(POINT { x: pts[n - 1].x, y: pad_t + plot_h });
        poly.push(POINT { x: pts[0].x, y: pad_t + plot_h });
        let fill_br = CreateSolidBrush(fill_color);
        let null_pen = CreatePen(PS_SOLID, 0, fill_color);
        let old_br = SelectObject(mem_dc, fill_br);
        SelectObject(mem_dc, null_pen);
        Polygon(mem_dc, poly.as_ptr(), poly.len() as i32);
        SelectObject(mem_dc, old_br);
        DeleteObject(fill_br);
        DeleteObject(null_pen);

        // Crisp 2px polyline on top
        let curve_pen = CreatePen(PS_SOLID, 2, line_color);
        SelectObject(mem_dc, curve_pen);
        MoveToEx(mem_dc, pts[0].x, pts[0].y, ptr::null_mut());
        for p in pts.iter().skip(1) {
            LineTo(mem_dc, p.x, p.y);
        }
        DeleteObject(curve_pen);
    } else {
        let msg = to_wide("Zbieranie historii mocy...");
        let mut tr = RECT { left: pad_l, top: pad_t, right: w - pad_r, bottom: h - pad_b };
        DrawTextW(mem_dc, msg.as_ptr(), -1, &mut tr, DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX);
    }

    // Subtle border frame
    let brd_pen = CreatePen(PS_SOLID, 1, rgb(65, 74, 88));
    SelectObject(mem_dc, brd_pen);
    MoveToEx(mem_dc, 0, 0, ptr::null_mut());
    LineTo(mem_dc, w - 1, 0);
    LineTo(mem_dc, w - 1, h - 1);
    LineTo(mem_dc, 0, h - 1);
    LineTo(mem_dc, 0, 0);

    if !old_font.is_null() { SelectObject(mem_dc, old_font); }
    SelectObject(mem_dc, old_pen);
    DeleteObject(brd_pen);
    DeleteObject(grid_pen);

    // Copy memory DC onto window DC via BitBlt
    extern "system" {
        fn BitBlt(hdc: HDC, x: INT, y: INT, cx: INT, cy: INT, hdcSrc: HDC, x1: INT, y1: INT, rop: DWORD) -> BOOL;
    }
    BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, 0x00CC_0020 /* SRCCOPY */);

    SelectObject(mem_dc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem_dc);
}

/* -------------------------------------------------------------------------- */
/* Settings & Dashboard Window Procedure                                      */
/* -------------------------------------------------------------------------- */

unsafe extern "system" fn settings_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            if let Some(st) = crate::app_state() {
                let dpi = st.apis.effective_dpi(hwnd);
                let hinst = st.hinst;

                let mut lf: LOGFONTW = std::mem::zeroed();
                lf.lfHeight = -MulDiv(9, dpi as i32, 72);
                lf.lfWeight = FW_NORMAL;
                lf.lfCharSet = DEFAULT_CHARSET;
                lf.lfQuality = CLEARTYPE_QUALITY;
                copy_wide_into(&mut lf.lfFaceName, "Segoe UI");
                st.settings_font = CreateFontIndirectW(&lf);

                lf.lfWeight = FW_SEMIBOLD;
                st.settings_bold_font = CreateFontIndirectW(&lf);

                lf.lfHeight = -MulDiv(8, dpi as i32, 72);
                lf.lfWeight = FW_NORMAL;
                st.settings_small_font = CreateFontIndirectW(&lf);

                let f = st.settings_font;
                let fb = st.settings_bold_font;

                /* ==================== LEFT COLUMN ==================== */
                // Box 1: Hardware & Battery Health
                make_ctrl(hwnd, hinst, "BUTTON", "Bateria i parametry sprz\u{0119}towe", BS_GROUPBOX, 0, 12, 10, 350, 108, 0, f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "", SS_LEFT | SS_NOPREFIX, 0, 22, 30, 330, 18, IDC_LBL_BAT1, fb, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "", SS_LEFT | SS_NOPREFIX, 0, 22, 50, 330, 18, IDC_LBL_BAT2, f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "", SS_LEFT | SS_NOPREFIX, 0, 22, 70, 330, 18, IDC_LBL_BAT3, f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "", SS_LEFT | SS_NOPREFIX, 0, 22, 90, 330, 18, IDC_LBL_BAT4, f, dpi);

                // Box 2: Real-Time Power History Graph
                make_ctrl(hwnd, hinst, "BUTTON", "Historia poboru mocy (na \u{017C}ywo)", BS_GROUPBOX, 0, 12, 126, 350, 166, 0, f, dpi);
                make_ctrl(hwnd, hinst, GRAPH_CLASS_NAME, "", 0, 0, 22, 148, 330, 114, IDC_GRAPH, f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "", SS_CENTER | SS_NOPREFIX, 0, 22, 267, 330, 18, IDC_LBL_GRAPH_STATS, f, dpi);

                // Box 3: Windows 11 Power Mode Switcher
                make_ctrl(hwnd, hinst, "BUTTON", "Tryb zasilania Windows 11", BS_GROUPBOX, 0, 12, 300, 350, 66, 0, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Oszcz\u{0119}dzanie", BS_PUSHBUTTON | WS_TABSTOP, 0, 22, 324, 106, 30, IDC_BTN_PWR_SAVER, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Zr\u{00F3}wnowa\u{017C}ony", BS_PUSHBUTTON | WS_TABSTOP, 0, 134, 324, 106, 30, IDC_BTN_PWR_BAL, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Wydajno\u{015B}\u{0107}", BS_PUSHBUTTON | WS_TABSTOP, 0, 246, 324, 106, 30, IDC_BTN_PWR_PERF, f, dpi);

                // Box 4: Smart Battery Alerts
                make_ctrl(hwnd, hinst, "BUTTON", "Alerty baterii", BS_GROUPBOX, 0, 12, 374, 350, 92, 0, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Alert \u{0142}adowania przy 80% (ochrona ogniw)", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 22, 396, 330, 20, IDC_CHK_ALERT80, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Alert wysokiego poboru (>= 25 W przez 30 s)", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 22, 418, 330, 20, IDC_CHK_ALERT_HIGH, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Alert niskiego poziomu baterii (<= 15%)", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 22, 440, 330, 20, IDC_CHK_ALERT_LOW, f, dpi);

                /* ==================== RIGHT COLUMN ==================== */
                // Box 5: Appearance & Formats
                make_ctrl(hwnd, hinst, "BUTTON", "Wygl\u{0105}d na pasku zada\u{0144}", BS_GROUPBOX, 0, 374, 10, 354, 176, 0, f, dpi);

                make_ctrl(hwnd, hinst, "STATIC", "Format:", SS_LEFT, 0, 386, 36, 94, 20, 0, f, dpi);
                let cmb_fmt = make_ctrl(hwnd, hinst, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 482, 32, 234, 150, IDC_CMB_FORMAT, f, dpi);
                add_combo_items(cmb_fmt, &[
                    "Ze znakiem (-8.4 W / +15.2 W)",
                    "Tylko waty (8.4 W)",
                    "Waty i procent (-8.4 W  75%)",
                    "Waty i czas (-8.4 W \u{00B7} 3h20m)",
                ]);

                make_ctrl(hwnd, hinst, "STATIC", "Kolor tekstu:", SS_LEFT, 0, 386, 66, 94, 20, 0, f, dpi);
                let cmb_col = make_ctrl(hwnd, hinst, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 482, 62, 234, 180, IDC_CMB_COLOR, f, dpi);
                add_combo_items(cmb_col, &[
                    "Auto (status: zielony / bia\u{0142}y / \u{017C}\u{00F3}\u{0142}ty)",
                    "Monochromatyczny (jak zegar)",
                    "W\u{0142}asny: Bia\u{0142}y",
                    "W\u{0142}asny: Zielony (Emerald)",
                    "W\u{0142}asny: B\u{0142}\u{0119}kitny (Cyan)",
                    "W\u{0142}asny: Bursztynowy (Amber)",
                    "W\u{0142}asny: Koralowy (Coral)",
                ]);

                make_ctrl(hwnd, hinst, "STATIC", "Czcionka:", SS_LEFT, 0, 386, 96, 94, 20, 0, f, dpi);
                let cmb_fnt = make_ctrl(hwnd, hinst, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 482, 92, 234, 180, IDC_CMB_FONT, f, dpi);
                add_combo_items(cmb_fnt, &[
                    "Auto (dopasowana do profilu)",
                    "10 px", "11 px", "12 px", "13 px", "14 px", "16 px", "18 px",
                ]);

                make_ctrl(hwnd, hinst, "STATIC", "Od\u{015B}wie\u{017C}anie:", SS_LEFT, 0, 386, 126, 94, 20, 0, f, dpi);
                let cmb_int = make_ctrl(hwnd, hinst, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 482, 122, 234, 150, IDC_CMB_INTERVAL, f, dpi);
                add_combo_items(cmb_int, &[
                    "Co 1 sekund\u{0119}",
                    "Co 2 sekundy (zalecane)",
                    "Co 3 sekundy",
                    "Co 5 sekund (ultra-eko)",
                ]);

                make_ctrl(hwnd, hinst, "BUTTON", "Pogrubienie tekstu", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 386, 156, 152, 20, IDC_CHK_BOLD, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Delikatny cie\u{0144} (czytelno\u{015B}\u{0107})", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 544, 156, 174, 20, IDC_CHK_SHADOW, f, dpi);

                // Box 6: Position (Separate Tablet & Laptop Profiles)
                make_ctrl(hwnd, hinst, "BUTTON", "Pozycja (osobne profile: tablet i laptop)", BS_GROUPBOX, 0, 374, 194, 354, 172, 0, f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "", SS_LEFT | SS_NOPREFIX, 0, 386, 214, 330, 18, IDC_LBL_PROFILE, fb, dpi);

                make_ctrl(hwnd, hinst, "STATIC", "Po\u{0142}o\u{017C}enie:", SS_LEFT, 0, 386, 240, 94, 20, 0, f, dpi);
                let cmb_pos = make_ctrl(hwnd, hinst, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 0, 482, 236, 234, 140, IDC_CMB_POS, f, dpi);
                add_combo_items(cmb_pos, &[
                    "Obok ikon po prawej (Wi-Fi / zegar)",
                    "Lewa strona paska",
                    "W\u{0142}asna pozycja (przeci\u{0105}ganie)",
                ]);

                // X offset row
                make_ctrl(hwnd, hinst, "STATIC", "Korekta X:", SS_LEFT, 0, 386, 270, 92, 20, 0, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "-10", BS_PUSHBUTTON | WS_TABSTOP, 0, 482, 266, 40, 24, IDC_BTN_XM10, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "-2",  BS_PUSHBUTTON | WS_TABSTOP, 0, 526, 266, 36, 24, IDC_BTN_XM2,  f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "0 px", SS_CENTER | SS_CENTERIMAGE, 0, 566, 266, 66, 24, IDC_LBL_XVAL, fb, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "+2",  BS_PUSHBUTTON | WS_TABSTOP, 0, 636, 266, 36, 24, IDC_BTN_XP2,  f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "+10", BS_PUSHBUTTON | WS_TABSTOP, 0, 676, 266, 40, 24, IDC_BTN_XP10, f, dpi);

                // Y offset row
                make_ctrl(hwnd, hinst, "STATIC", "Korekta Y:", SS_LEFT, 0, 386, 300, 92, 20, 0, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "-5", BS_PUSHBUTTON | WS_TABSTOP, 0, 482, 296, 40, 24, IDC_BTN_YM5, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "-1", BS_PUSHBUTTON | WS_TABSTOP, 0, 526, 296, 36, 24, IDC_BTN_YM1, f, dpi);
                make_ctrl(hwnd, hinst, "STATIC", "0 px", SS_CENTER | SS_CENTERIMAGE, 0, 566, 296, 66, 24, IDC_LBL_YVAL, fb, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "+1", BS_PUSHBUTTON | WS_TABSTOP, 0, 636, 296, 36, 24, IDC_BTN_YP1, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "+5", BS_PUSHBUTTON | WS_TABSTOP, 0, 676, 296, 40, 24, IDC_BTN_YP5, f, dpi);

                make_ctrl(hwnd, hinst, "BUTTON", "Przesu\u{0144} r\u{0119}cznie na pasku (palcem / myszk\u{0105})", BS_PUSHBUTTON | WS_TABSTOP, 0, 386, 330, 330, 26, IDC_BTN_DRAG, f, dpi);

                // Box 7: System & Tablet
                make_ctrl(hwnd, hinst, "BUTTON", "System i tryb tabletu", BS_GROUPBOX, 0, 374, 374, 354, 58, 0, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Przepuszczaj dotyk i klikni\u{0119}cia (gest wysuwania)", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 386, 392, 334, 18, IDC_CHK_CLICKTHROUGH, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Uruchamiaj automatycznie z Windows", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 386, 411, 334, 18, IDC_CHK_AUTOSTART, f, dpi);

                // Bottom row buttons
                make_ctrl(hwnd, hinst, "BUTTON", "Resetuj domy\u{015B}lne", BS_PUSHBUTTON | WS_TABSTOP, 0, 374, 439, 114, 28, IDC_BTN_RESET, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Zako\u{0144}cz Watts", BS_PUSHBUTTON | WS_TABSTOP, 0, 494, 439, 122, 28, IDC_BTN_QUIT, f, dpi);
                make_ctrl(hwnd, hinst, "BUTTON", "Zamknij", BS_DEFPUSHBUTTON | WS_TABSTOP, 0, 622, 439, 106, 28, IDC_BTN_CLOSE, f, dpi);

                st.settings_hwnd = hwnd;
                sync_settings_controls(st);
            }
            0
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as WORD;
            if let Some(st) = crate::app_state() {
                match (id, code) {
                    (IDC_CMB_FORMAT, CBN_SELCHANGE) => {
                        let sel = SendDlgItemMessageW(hwnd, IDC_CMB_FORMAT, CB_GETCURSEL, 0, 0) as u32;
                        st.cfg.format_mode = FormatMode::from_u32(sel);
                        st.cfg.save();
                        st.update_all(true);
                    }
                    (IDC_CMB_COLOR, CBN_SELCHANGE) => {
                        let sel = SendDlgItemMessageW(hwnd, IDC_CMB_COLOR, CB_GETCURSEL, 0, 0) as u32;
                        st.cfg.color_theme = ColorTheme::from_u32(sel);
                        st.cfg.save();
                        st.update_all(true);
                    }
                    (IDC_CMB_FONT, CBN_SELCHANGE) => {
                        let sel = SendDlgItemMessageW(hwnd, IDC_CMB_FONT, CB_GETCURSEL, 0, 0) as usize;
                        if sel < FONT_CHOICES.len() {
                            let is_tab = st.is_collapsed_tablet;
                            st.cfg.active_profile_mut(is_tab).font_size_dip = FONT_CHOICES[sel];
                            st.cfg.save();
                            st.update_layout_and_render(true);
                        }
                    }
                    (IDC_CMB_INTERVAL, CBN_SELCHANGE) => {
                        let sel = SendDlgItemMessageW(hwnd, IDC_CMB_INTERVAL, CB_GETCURSEL, 0, 0) as usize;
                        if sel < INTERVAL_CHOICES.len() {
                            st.cfg.interval_ms = INTERVAL_CHOICES[sel];
                            st.cfg.save();
                            st.start_update_timer();
                        }
                    }
                    (IDC_CHK_BOLD, BN_CLICKED) => {
                        st.cfg.bold_text = IsDlgButtonChecked(hwnd, IDC_CHK_BOLD) == BST_CHECKED;
                        st.cfg.save();
                        st.update_layout_and_render(true);
                    }
                    (IDC_CHK_SHADOW, BN_CLICKED) => {
                        st.cfg.drop_shadow = IsDlgButtonChecked(hwnd, IDC_CHK_SHADOW) == BST_CHECKED;
                        st.cfg.save();
                        st.update_layout_and_render(true);
                    }
                    (IDC_CMB_POS, CBN_SELCHANGE) => {
                        let sel = SendDlgItemMessageW(hwnd, IDC_CMB_POS, CB_GETCURSEL, 0, 0) as u32;
                        let is_tab = st.is_collapsed_tablet;
                        let mode = PosMode::from_u32(sel);
                        st.cfg.active_profile_mut(is_tab).pos_mode = mode;
                        if mode != PosMode::Custom {
                            st.drag_mode = false;
                            st.apply_click_through();
                        }
                        st.cfg.save();
                        st.update_layout_and_render(true);
                        sync_settings_controls(st);
                    }
                    (IDC_BTN_XM10, _) => st.adjust_x(-10),
                    (IDC_BTN_XM2, _) => st.adjust_x(-2),
                    (IDC_BTN_XP2, _) => st.adjust_x(2),
                    (IDC_BTN_XP10, _) => st.adjust_x(10),
                    (IDC_BTN_YM5, _) => st.adjust_y(-5),
                    (IDC_BTN_YM1, _) => st.adjust_y(-1),
                    (IDC_BTN_YP1, _) => st.adjust_y(1),
                    (IDC_BTN_YP5, _) => st.adjust_y(5),
                    (IDC_BTN_DRAG, _) => st.toggle_drag_mode(),
                    (IDC_BTN_PWR_SAVER, _) => {
                        set_active_power_mode(&st.apis, PowerMode::Saver);
                        sync_settings_controls(st);
                    }
                    (IDC_BTN_PWR_BAL, _) => {
                        set_active_power_mode(&st.apis, PowerMode::Balanced);
                        sync_settings_controls(st);
                    }
                    (IDC_BTN_PWR_PERF, _) => {
                        set_active_power_mode(&st.apis, PowerMode::Performance);
                        sync_settings_controls(st);
                    }
                    (IDC_CHK_ALERT80, BN_CLICKED) => {
                        st.cfg.alert_charge_80 = IsDlgButtonChecked(hwnd, IDC_CHK_ALERT80) == BST_CHECKED;
                        st.cfg.save();
                    }
                    (IDC_CHK_ALERT_HIGH, BN_CLICKED) => {
                        st.cfg.alert_high_drain = IsDlgButtonChecked(hwnd, IDC_CHK_ALERT_HIGH) == BST_CHECKED;
                        st.cfg.save();
                    }
                    (IDC_CHK_ALERT_LOW, BN_CLICKED) => {
                        st.cfg.alert_low_battery = IsDlgButtonChecked(hwnd, IDC_CHK_ALERT_LOW) == BST_CHECKED;
                        st.cfg.save();
                    }
                    (IDC_CHK_CLICKTHROUGH, BN_CLICKED) => {
                        st.cfg.click_through = IsDlgButtonChecked(hwnd, IDC_CHK_CLICKTHROUGH) == BST_CHECKED;
                        st.apply_click_through();
                        st.cfg.save();
                    }
                    (IDC_CHK_AUTOSTART, BN_CLICKED) => {
                        set_autostart(IsDlgButtonChecked(hwnd, IDC_CHK_AUTOSTART) == BST_CHECKED);
                    }
                    (IDC_BTN_RESET, _) => {
                        st.cfg = Config::default();
                        st.drag_mode = false;
                        st.apply_click_through();
                        st.cfg.save();
                        st.start_update_timer();
                        st.update_all(true);
                        sync_settings_controls(st);
                    }
                    (IDC_BTN_QUIT, _) => {
                        let main_hwnd = st.hwnd;
                        DestroyWindow(hwnd);
                        DestroyWindow(main_hwnd);
                    }
                    (IDC_BTN_CLOSE, _) | (2 /* IDCANCEL */, _) => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }

        WM_DESTROY => {
            if let Some(st) = crate::app_state() {
                st.settings_hwnd = ptr::null_mut();
                if !st.settings_font.is_null() {
                    DeleteObject(st.settings_font);
                    st.settings_font = ptr::null_mut();
                }
                if !st.settings_bold_font.is_null() {
                    DeleteObject(st.settings_bold_font);
                    st.settings_bold_font = ptr::null_mut();
                }
                if !st.settings_small_font.is_null() {
                    DeleteObject(st.settings_small_font);
                    st.settings_small_font = ptr::null_mut();
                }
                // Trim RAM right back down to ~1.3 MB after closing Dashboard!
                SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
            }
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
