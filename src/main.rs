//! Watts — Ultra-lightweight native Rust Windows 11 Taskbar Power Monitor
//! Supports standard desktop taskbar (48px), expanded tablet taskbar, and
//! Windows 11 2-in-1 collapsed tablet taskbar (24px strip).

#![windows_subsystem = "windows"]

mod config;
mod power;
mod render;
mod ui;
mod win32;

use config::{Config, FormatMode, PosMode, is_autostart_enabled, read_system_light_theme, set_autostart};
use power::{
    AlertTracker, BatteryHardware, PowerHistory, PowerMode, PowerReading, get_active_power_mode,
    set_active_power_mode,
};
use render::OverlayRenderer;
use ui::{open_settings_window, refresh_live_dashboard, register_ui_classes, sync_settings_controls};
use win32::*;

use std::mem::size_of;
use std::ptr;

const APP_CLASS_NAME: &str = "WattsOverlayWindowClass";
const APP_MUTEX_NAME: &str = "Local\\Watts_SingleInstance_Mutex_v1";

const IDI_APP_ICON: usize = 101;

const WM_TRAYICON: UINT = WM_APP + 1;
const WM_RESYNC_TASKBAR: UINT = WM_APP + 2;

const TIMER_UPDATE: usize = 1;
const TIMER_RESYNC: usize = 2;

/* Tray Context Menu IDs */
const IDM_INFO_LINE: usize = 1000;
const IDM_OPEN_SETTINGS: usize = 1001;
const IDM_POS_RIGHT_TRAY: usize = 1002;
const IDM_POS_LEFT: usize = 1003;
const IDM_POS_CUSTOM_DRAG: usize = 1004;

const IDM_FMT_SIGNED: usize = 1010;
const IDM_FMT_UNSIGNED: usize = 1011;
const IDM_FMT_WITH_PCT: usize = 1012;
const IDM_FMT_WITH_TIME: usize = 1013;

const IDM_INT_1S: usize = 1020;
const IDM_INT_2S: usize = 1021;
const IDM_INT_3S: usize = 1022;
const IDM_INT_5S: usize = 1023;

const IDM_PWR_SAVER: usize = 1030;
const IDM_PWR_BALANCED: usize = 1031;
const IDM_PWR_PERF: usize = 1032;

const IDM_OPT_CLICKTHROUGH: usize = 1040;
const IDM_OPT_AUTOSTART: usize = 1041;
const IDM_EXIT: usize = 1099;

/* GUID_CONSOLE_DISPLAY_STATE: {6FE69556-704A-47A0-8F24-C28D936FDA47} */
const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID {
    data1: 0x6FE6_9556,
    data2: 0x704A,
    data3: 0x47A0,
    data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
};

pub struct AppState {
    pub hinst: HINSTANCE,
    pub hwnd: HWND,
    pub settings_hwnd: HWND,
    pub settings_font: HFONT,
    pub settings_bold_font: HFONT,
    pub settings_small_font: HFONT,
    pub hicon_small: HICON,
    pub hicon_large: HICON,

    pub wm_taskbar_created: UINT,
    pub wm_open_settings: UINT,

    pub apis: DynApis,
    pub cfg: Config,

    pub power_notify: HPOWERNOTIFY,
    pub hook_loc: HWINEVENTHOOK,
    pub hook_fg: HWINEVENTHOOK,
    pub tray_pid: DWORD,

    pub nid: NOTIFYICONDATAW,
    pub tray_added: bool,
    pub last_tip: String,

    pub display_off: bool,
    pub light_theme: bool,
    pub is_visible: bool,
    pub is_collapsed_tablet: bool,

    pub drag_mode: bool,
    pub dragging: bool,
    pub drag_start_cursor_x: i32,
    pub drag_start_win_x: i32,

    pub reading: PowerReading,
    pub hardware: BatteryHardware,
    pub last_hw_refresh_ms: u64,
    pub history: PowerHistory,
    pub alerts: AlertTracker,
    pub renderer: OverlayRenderer,
}

static mut APP: *mut AppState = ptr::null_mut();

pub unsafe fn app_state() -> Option<&'static mut AppState> {
    if APP.is_null() { None } else { Some(&mut *APP) }
}

impl AppState {
    pub unsafe fn start_update_timer(&self) {
        if self.hwnd.is_null() || self.display_off {
            return;
        }
        if let Some(f) = self.apis.set_coalescable_timer {
            f(self.hwnd, TIMER_UPDATE, self.cfg.interval_ms, ptr::null(), TIMERV_DEFAULT_COALESCING);
        } else {
            SetTimer(self.hwnd, TIMER_UPDATE, self.cfg.interval_ms, ptr::null());
        }
    }

    pub unsafe fn stop_update_timer(&self) {
        if !self.hwnd.is_null() {
            KillTimer(self.hwnd, TIMER_UPDATE);
        }
    }

    pub unsafe fn apply_click_through(&self) {
        if self.hwnd.is_null() {
            return;
        }
        let mut ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
        if self.cfg.click_through && !self.drag_mode {
            ex |= WS_EX_TRANSPARENT as isize;
        } else {
            ex &= !(WS_EX_TRANSPARENT as isize);
        }
        SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex);
        SetWindowPos(
            self.hwnd,
            ptr::null_mut(),
            0, 0, 0, 0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }

    pub unsafe fn add_tray_icon(&mut self) {
        self.nid = std::mem::zeroed();
        self.nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
        self.nid.hWnd = self.hwnd;
        self.nid.uID = 1;
        self.nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        self.nid.uCallbackMessage = WM_TRAYICON;
        self.nid.hIcon = self.hicon_small;
        copy_wide_into(&mut self.nid.szTip, "Watts \u{2014} Monitor mocy");
        self.tray_added = Shell_NotifyIconW(NIM_ADD, &mut self.nid) != 0;
        self.last_tip.clear();
    }

    pub unsafe fn remove_tray_icon(&mut self) {
        if self.tray_added {
            Shell_NotifyIconW(NIM_DELETE, &mut self.nid);
            self.tray_added = false;
        }
    }

    unsafe fn update_tray_tooltip(&mut self, tip: &str) {
        if !self.tray_added || self.last_tip == tip {
            return;
        }
        self.last_tip.clear();
        self.last_tip.push_str(tip);
        copy_wide_into(&mut self.nid.szTip, tip);
        self.nid.uFlags = NIF_TIP;
        Shell_NotifyIconW(NIM_MODIFY, &mut self.nid);
    }

    unsafe fn show_tray_balloon(&mut self, title: &str, body: &str, warning: bool) {
        if !self.tray_added {
            return;
        }
        copy_wide_into(&mut self.nid.szInfoTitle, title);
        copy_wide_into(&mut self.nid.szInfo, body);
        self.nid.dwInfoFlags = if warning { NIIF_WARNING } else { NIIF_INFO } | NIIF_NOSOUND;
        self.nid.uFlags = NIF_INFO;
        Shell_NotifyIconW(NIM_MODIFY, &mut self.nid);
    }

    pub unsafe fn ensure_win_event_hooks(&mut self, tray_hwnd: HWND) {
        let mut pid: DWORD = 0;
        if !tray_hwnd.is_null() {
            GetWindowThreadProcessId(tray_hwnd, &mut pid);
        }

        if pid != 0 && (pid != self.tray_pid || self.hook_loc.is_null()) {
            if !self.hook_loc.is_null() {
                UnhookWinEvent(self.hook_loc);
                self.hook_loc = ptr::null_mut();
            }
            self.hook_loc = SetWinEventHook(
                EVENT_OBJECT_LOCATIONCHANGE,
                EVENT_OBJECT_LOCATIONCHANGE,
                ptr::null_mut(),
                win_event_proc,
                pid,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            self.tray_pid = pid;
        }

        if self.hook_fg.is_null() {
            self.hook_fg = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                ptr::null_mut(),
                win_event_proc,
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
        }
    }

    pub unsafe fn remove_win_event_hooks(&mut self) {
        if !self.hook_loc.is_null() {
            UnhookWinEvent(self.hook_loc);
            self.hook_loc = ptr::null_mut();
        }
        if !self.hook_fg.is_null() {
            UnhookWinEvent(self.hook_fg);
            self.hook_fg = ptr::null_mut();
        }
        self.tray_pid = 0;
    }

    unsafe fn hide_overlay(&mut self) {
        if self.is_visible && !self.hwnd.is_null() {
            ShowWindow(self.hwnd, SW_HIDE);
            self.is_visible = false;
        }
    }

    unsafe fn is_fullscreen_covering(&self, hmon: HMONITOR, tray_hwnd: HWND) -> bool {
        if let Some(f) = self.apis.query_user_notification_state {
            let mut state: INT = 0;
            if f(&mut state) >= 0 && state == 3 /* QUNS_RUNNING_D3D_FULL_SCREEN */ {
                return true;
            }
        }

        let fg = GetForegroundWindow();
        if fg.is_null() || fg == tray_hwnd || fg == self.hwnd || fg == self.settings_hwnd {
            return false;
        }
        if IsWindowVisible(fg) == 0 || IsIconic(fg) != 0 {
            return false;
        }
        if MonitorFromWindow(fg, MONITOR_DEFAULTTONULL) != hmon {
            return false;
        }
        let ex = GetWindowLongPtrW(fg, GWL_EXSTYLE) as DWORD;
        if (ex & WS_EX_TOOLWINDOW) != 0 {
            return false;
        }

        let mut cls_buf = [0u16; 64];
        let len = GetClassNameW(fg, cls_buf.as_mut_ptr(), 64) as usize;
        if len > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..len]);
            if matches!(
                cls.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow"
            ) {
                return false;
            }
        }

        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as DWORD,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if GetMonitorInfoW(hmon, &mut mi) == 0 {
            return false;
        }
        let mut fg_rect = RECT::default();
        if GetWindowRect(fg, &mut fg_rect) == 0 {
            return false;
        }

        fg_rect.left <= mi.rcMonitor.left
            && fg_rect.top <= mi.rcMonitor.top
            && fg_rect.right >= mi.rcMonitor.right
            && fg_rect.bottom >= mi.rcMonitor.bottom
    }

    unsafe fn is_above_tray(&self, tray: HWND) -> bool {
        let mut cur = GetWindow(self.hwnd, GW_HWNDNEXT);
        for _ in 0..32 {
            if cur.is_null() {
                break;
            }
            if cur == tray {
                return true;
            }
            cur = GetWindow(cur, GW_HWNDNEXT);
        }
        false
    }

    pub unsafe fn update_layout_and_render(&mut self, force_redraw: bool) {
        if self.hwnd.is_null() || self.display_off {
            return;
        }

        let tray_cls = to_wide("Shell_TrayWnd");
        let tray = FindWindowW(tray_cls.as_ptr(), ptr::null());
        if tray.is_null() || IsWindowVisible(tray) == 0 {
            self.hide_overlay();
            return;
        }

        self.ensure_win_event_hooks(tray);

        let mut tray_rect = RECT::default();
        if GetWindowRect(tray, &mut tray_rect) == 0 {
            self.hide_overlay();
            return;
        }

        let hmon = MonitorFromWindow(tray, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as DWORD,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if GetMonitorInfoW(hmon, &mut mi) == 0 {
            self.hide_overlay();
            return;
        }

        let dpi = self.apis.effective_dpi(tray);

        let vis_top = tray_rect.top.max(mi.rcMonitor.top);
        let vis_bot = tray_rect.bottom.min(mi.rcMonitor.bottom);
        let tray_h = vis_bot - vis_top;
        let tray_dip_h = MulDiv(tray_h, 96, dpi as i32);

        // Windows 11 2-in-1 collapsed tablet taskbar detection via WorkArea gap (~24 DIP)
        let work_gap = mi.rcMonitor.bottom - mi.rcWork.bottom;
        let work_gap_dip = MulDiv(work_gap, 96, dpi as i32);

        let (bar_top, bar_h, is_collapsed) = if (16..=34).contains(&work_gap_dip) {
            (mi.rcMonitor.bottom - work_gap, work_gap, true)
        } else if tray_dip_h < 14 {
            self.hide_overlay();
            return;
        } else if tray_dip_h < 36 {
            (vis_top, tray_h, true)
        } else {
            (vis_top, tray_h, false)
        };

        let profile_changed = self.is_collapsed_tablet != is_collapsed;
        self.is_collapsed_tablet = is_collapsed;
        if profile_changed && !self.settings_hwnd.is_null() {
            sync_settings_controls(self);
        }

        if !self.drag_mode && self.is_fullscreen_covering(hmon, tray) {
            self.hide_overlay();
            return;
        }

        let prof = *self.cfg.active_profile(is_collapsed);

        let mut target_font_px = if prof.font_size_dip > 0 {
            MulDiv(prof.font_size_dip as i32, dpi as i32, 96)
        } else if is_collapsed {
            MulDiv(12, dpi as i32, 96)
        } else {
            MulDiv(14, dpi as i32, 96)
        };
        if target_font_px > bar_h - 2 {
            target_font_px = bar_h - 2;
        }
        if target_font_px < 9 {
            target_font_px = 9;
        }

        self.renderer.ensure_font(target_font_px, self.cfg.bold_text);
        let (text_w, text_h) = self.renderer.measure_text(&self.reading.display_text);

        let pad_x = MulDiv(if is_collapsed { 5 } else { 8 }, dpi as i32, 96);
        let pad_y = MulDiv(if is_collapsed { 1 } else { 3 }, dpi as i32, 96);
        let shadow_extra = if self.cfg.drop_shadow { 2 } else { 0 };

        let ov_w = (text_w + pad_x * 2 + shadow_extra).max(MulDiv(38, dpi as i32, 96));
        let ov_h = (text_h + pad_y * 2 + shadow_extra).min(bar_h).max(12);

        let margin = MulDiv(8, dpi as i32, 96);
        let mut x = match prof.pos_mode {
            PosMode::Left => tray_rect.left + MulDiv(12, dpi as i32, 96),
            PosMode::Custom => {
                let off_px = MulDiv(prof.custom_right_offset_dip as i32, dpi as i32, 96);
                tray_rect.right - off_px - ov_w
            }
            PosMode::RightTray => {
                if is_collapsed {
                    // Collapsed Win11 2-in-1 taskbar: right side Wi-Fi/Vol/Bat/Clock is ~121 DIP wide
                    tray_rect.right - MulDiv(134, dpi as i32, 96) - ov_w
                } else {
                    let notify_cls = to_wide("TrayNotifyWnd");
                    let notify = FindWindowExW(tray, ptr::null_mut(), notify_cls.as_ptr(), ptr::null());
                    let mut nr = RECT::default();
                    let mut anchor = None;
                    if !notify.is_null() && IsWindowVisible(notify) != 0 && GetWindowRect(notify, &mut nr) != 0 {
                        let nr_w = nr.right - nr.left;
                        let tray_w = tray_rect.right - tray_rect.left;
                        if nr_w > MulDiv(24, dpi as i32, 96)
                            && nr_w < (tray_w * 2) / 3
                            && nr.left > tray_rect.left + ov_w + margin
                            && nr.left < tray_rect.right - MulDiv(24, dpi as i32, 96)
                        {
                            anchor = Some(nr.left - ov_w - margin);
                        }
                    }
                    anchor.unwrap_or_else(|| tray_rect.right - MulDiv(220, dpi as i32, 96) - ov_w)
                }
            }
        };

        if prof.pos_mode != PosMode::Custom {
            x += MulDiv(prof.offset_x_dip, dpi as i32, 96);
        }

        let min_x = tray_rect.left + MulDiv(2, dpi as i32, 96);
        let max_x = tray_rect.right - ov_w - MulDiv(2, dpi as i32, 96);
        x = x.clamp(min_x, max_x.max(min_x));

        let mut y = bar_top + (bar_h - ov_h) / 2 + MulDiv(prof.offset_y_dip, dpi as i32, 96);
        y = y.clamp(mi.rcMonitor.top, (mi.rcMonitor.bottom - ov_h).max(mi.rcMonitor.top));

        self.renderer.render_and_update(
            self.hwnd,
            &self.reading.display_text,
            self.reading.text_color,
            self.drag_mode,
            self.light_theme,
            self.cfg.drop_shadow,
            self.cfg.bold_text,
            x,
            y,
            ov_w,
            ov_h,
            force_redraw,
            self.is_visible,
        );

        if !self.is_visible || !self.is_above_tray(tray) {
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            self.is_visible = true;
        }
    }

    pub unsafe fn update_all(&mut self, force_redraw: bool) {
        self.reading = PowerReading::read(&self.apis, &self.cfg, self.light_theme);
        if self.reading.present && self.reading.rate_known {
            self.history.push(self.reading.watts.abs(), self.reading.charging);
        }

        let tip = self.reading.tooltip.clone();
        self.update_tray_tooltip(&tip);

        // Evaluate non-spammy battery alerts
        let now = GetTickCount64();
        if let Some(alert) = self.alerts.evaluate(&self.cfg, &self.reading, now) {
            self.show_tray_balloon(alert.title, &alert.body, alert.warning);
        }

        // Refresh hardware voltage/cycles ONLY if Dashboard window is open (max every 15s)
        if !self.settings_hwnd.is_null() && IsWindow(self.settings_hwnd) != 0 {
            if now.saturating_sub(self.last_hw_refresh_ms) >= 15_000 {
                self.hardware = BatteryHardware::query();
                self.last_hw_refresh_ms = now;
            }
            refresh_live_dashboard(self);
        }

        self.update_layout_and_render(force_redraw);
    }

    pub unsafe fn adjust_x(&mut self, delta_dip: i32) {
        let is_tab = self.is_collapsed_tablet;
        let prof = self.cfg.active_profile_mut(is_tab);
        if prof.pos_mode == PosMode::Custom {
            let v = (prof.custom_right_offset_dip as i32 - delta_dip).clamp(2, 2500);
            prof.custom_right_offset_dip = v as u32;
        } else {
            prof.offset_x_dip = (prof.offset_x_dip + delta_dip).clamp(-400, 400);
        }
        self.cfg.save();
        self.update_layout_and_render(false);
        sync_settings_controls(self);
    }

    pub unsafe fn adjust_y(&mut self, delta_dip: i32) {
        let is_tab = self.is_collapsed_tablet;
        let prof = self.cfg.active_profile_mut(is_tab);
        prof.offset_y_dip = (prof.offset_y_dip + delta_dip).clamp(-40, 40);
        self.cfg.save();
        self.update_layout_and_render(false);
        sync_settings_controls(self);
    }

    pub unsafe fn toggle_drag_mode(&mut self) {
        self.drag_mode = !self.drag_mode;
        let is_tab = self.is_collapsed_tablet;
        if self.drag_mode && self.cfg.active_profile(is_tab).pos_mode != PosMode::Custom {
            let tray = FindWindowW(to_wide("Shell_TrayWnd").as_ptr(), ptr::null());
            let mut tr = RECT::default();
            if !tray.is_null() && GetWindowRect(tray, &mut tr) != 0 {
                let dpi = self.apis.effective_dpi(tray);
                let gap = (tr.right - (self.renderer.last_x + self.renderer.last_w)).max(2);
                self.cfg.active_profile_mut(is_tab).custom_right_offset_dip =
                    MulDiv(gap, 96, dpi as i32).max(2) as u32;
            }
            self.cfg.active_profile_mut(is_tab).pos_mode = PosMode::Custom;
        }
        self.apply_click_through();
        self.cfg.save();
        self.update_layout_and_render(true);
        sync_settings_controls(self);
    }

    unsafe fn show_context_menu(&self) {
        let hmenu = CreatePopupMenu();
        let hpos = CreatePopupMenu();
        let hfmt = CreatePopupMenu();
        let hint = CreatePopupMenu();
        let hpwr = CreatePopupMenu();
        if hmenu.is_null() || hpos.is_null() || hfmt.is_null() || hint.is_null() || hpwr.is_null() {
            return;
        }

        let append = |m: HMENU, flags: UINT, id: usize, text: &str| {
            let w = to_wide(text);
            AppendMenuW(m, flags, id, w.as_ptr());
        };

        append(hmenu, MF_STRING | MF_GRAYED, IDM_INFO_LINE, &self.reading.status_line);
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        append(hmenu, MF_STRING, IDM_OPEN_SETTINGS, "Statystyki i Ustawienia...");
        SetMenuDefaultItem(hmenu, IDM_OPEN_SETTINGS as UINT, 0);
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());

        // Power Mode submenu
        let pm = get_active_power_mode(&self.apis);
        append(hpwr, MF_STRING | if pm == PowerMode::Saver { MF_CHECKED } else { 0 }, IDM_PWR_SAVER, PowerMode::Saver.label_pl());
        append(hpwr, MF_STRING | if pm == PowerMode::Balanced { MF_CHECKED } else { 0 }, IDM_PWR_BALANCED, PowerMode::Balanced.label_pl());
        append(hpwr, MF_STRING | if pm == PowerMode::Performance { MF_CHECKED } else { 0 }, IDM_PWR_PERF, PowerMode::Performance.label_pl());
        append(hmenu, MF_POPUP, hpwr as usize, "Tryb zasilania");

        // Position submenu (edits active Tablet or Laptop profile)
        let prof = self.cfg.active_profile(self.is_collapsed_tablet);
        append(hpos, MF_STRING | if prof.pos_mode == PosMode::RightTray { MF_CHECKED } else { 0 }, IDM_POS_RIGHT_TRAY, "Obok ikon po prawej (Wi-Fi / zegar)");
        append(hpos, MF_STRING | if prof.pos_mode == PosMode::Left { MF_CHECKED } else { 0 }, IDM_POS_LEFT, "Lewa strona paska");
        AppendMenuW(hpos, MF_SEPARATOR, 0, ptr::null());
        append(
            hpos,
            MF_STRING | if self.drag_mode { MF_CHECKED } else { 0 },
            IDM_POS_CUSTOM_DRAG,
            if self.drag_mode { "Zako\u{0144}cz przesuwanie (zablokuj)" } else { "Przesu\u{0144} r\u{0119}cznie na pasku..." },
        );
        append(hmenu, MF_POPUP, hpos as usize, if self.is_collapsed_tablet { "Pozycja (tryb tabletu)" } else { "Pozycja (tryb laptopa)" });

        // Format submenu
        append(hfmt, MF_STRING | if self.cfg.format_mode == FormatMode::Signed { MF_CHECKED } else { 0 }, IDM_FMT_SIGNED, "Ze znakiem (-8.4 W / +15.2 W)");
        append(hfmt, MF_STRING | if self.cfg.format_mode == FormatMode::Unsigned { MF_CHECKED } else { 0 }, IDM_FMT_UNSIGNED, "Tylko waty (8.4 W)");
        append(hfmt, MF_STRING | if self.cfg.format_mode == FormatMode::WithPct { MF_CHECKED } else { 0 }, IDM_FMT_WITH_PCT, "Waty i procent (-8.4 W  75%)");
        append(hfmt, MF_STRING | if self.cfg.format_mode == FormatMode::WithTime { MF_CHECKED } else { 0 }, IDM_FMT_WITH_TIME, "Waty i czas (-8.4 W \u{00B7} 3h20m)");
        append(hmenu, MF_POPUP, hfmt as usize, "Format wy\u{015B}wietlania");

        // Refresh interval submenu
        append(hint, MF_STRING | if self.cfg.interval_ms == 1000 { MF_CHECKED } else { 0 }, IDM_INT_1S, "Co 1 sekund\u{0119}");
        append(hint, MF_STRING | if self.cfg.interval_ms == 2000 { MF_CHECKED } else { 0 }, IDM_INT_2S, "Co 2 sekundy (zalecane)");
        append(hint, MF_STRING | if self.cfg.interval_ms == 3000 { MF_CHECKED } else { 0 }, IDM_INT_3S, "Co 3 sekundy");
        append(hint, MF_STRING | if self.cfg.interval_ms == 5000 { MF_CHECKED } else { 0 }, IDM_INT_5S, "Co 5 sekund (ultra-eko)");
        append(hmenu, MF_POPUP, hint as usize, "Od\u{015B}wie\u{017C}anie");

        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        append(hmenu, MF_STRING | if self.cfg.click_through { MF_CHECKED } else { 0 }, IDM_OPT_CLICKTHROUGH, "Przepuszczaj dotyk i klikni\u{0119}cia");
        append(hmenu, MF_STRING | if is_autostart_enabled() { MF_CHECKED } else { 0 }, IDM_OPT_AUTOSTART, "Uruchamiaj z Windows");
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        append(hmenu, MF_STRING, IDM_EXIT, "Zako\u{0144}cz Watts");

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(self.hwnd);
        TrackPopupMenu(hmenu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_LEFTALIGN, pt.x, pt.y, 0, self.hwnd, ptr::null());
        PostMessageW(self.hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);
    }

    unsafe fn handle_menu_command(&mut self, cmd: usize) {
        let is_tab = self.is_collapsed_tablet;
        match cmd {
            IDM_OPEN_SETTINGS => open_settings_window(self),
            IDM_PWR_SAVER => { set_active_power_mode(&self.apis, PowerMode::Saver); sync_settings_controls(self); }
            IDM_PWR_BALANCED => { set_active_power_mode(&self.apis, PowerMode::Balanced); sync_settings_controls(self); }
            IDM_PWR_PERF => { set_active_power_mode(&self.apis, PowerMode::Performance); sync_settings_controls(self); }
            IDM_POS_RIGHT_TRAY => {
                self.cfg.active_profile_mut(is_tab).pos_mode = PosMode::RightTray;
                self.drag_mode = false;
                self.apply_click_through();
                self.cfg.save();
                self.update_layout_and_render(true);
                sync_settings_controls(self);
            }
            IDM_POS_LEFT => {
                self.cfg.active_profile_mut(is_tab).pos_mode = PosMode::Left;
                self.drag_mode = false;
                self.apply_click_through();
                self.cfg.save();
                self.update_layout_and_render(true);
                sync_settings_controls(self);
            }
            IDM_POS_CUSTOM_DRAG => self.toggle_drag_mode(),
            IDM_FMT_SIGNED | IDM_FMT_UNSIGNED | IDM_FMT_WITH_PCT | IDM_FMT_WITH_TIME => {
                self.cfg.format_mode = match cmd {
                    IDM_FMT_UNSIGNED => FormatMode::Unsigned,
                    IDM_FMT_WITH_PCT => FormatMode::WithPct,
                    IDM_FMT_WITH_TIME => FormatMode::WithTime,
                    _ => FormatMode::Signed,
                };
                self.cfg.save();
                self.update_all(true);
                sync_settings_controls(self);
            }
            IDM_INT_1S | IDM_INT_2S | IDM_INT_3S | IDM_INT_5S => {
                self.cfg.interval_ms = match cmd {
                    IDM_INT_1S => 1000,
                    IDM_INT_3S => 3000,
                    IDM_INT_5S => 5000,
                    _ => 2000,
                };
                self.cfg.save();
                self.start_update_timer();
                sync_settings_controls(self);
            }
            IDM_OPT_CLICKTHROUGH => {
                self.cfg.click_through = !self.cfg.click_through;
                self.apply_click_through();
                self.cfg.save();
                sync_settings_controls(self);
            }
            IDM_OPT_AUTOSTART => {
                set_autostart(!is_autostart_enabled());
                sync_settings_controls(self);
            }
            IDM_EXIT => {
                if !self.settings_hwnd.is_null() {
                    DestroyWindow(self.settings_hwnd);
                }
                DestroyWindow(self.hwnd);
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: DWORD,
    hwnd: HWND,
    id_object: LONG,
    _id_child: LONG,
    _thread: DWORD,
    _time: DWORD,
) {
    let Some(st) = app_state() else { return };
    if st.hwnd.is_null() || st.display_off {
        return;
    }

    if event == EVENT_OBJECT_LOCATIONCHANGE {
        if id_object != OBJID_WINDOW || hwnd.is_null() {
            return;
        }
        let tray = FindWindowW(to_wide("Shell_TrayWnd").as_ptr(), ptr::null());
        if !tray.is_null() && (hwnd == tray || GetParent(hwnd) == tray) {
            PostMessageW(st.hwnd, WM_RESYNC_TASKBAR, 0, 0);
        }
    } else if event == EVENT_SYSTEM_FOREGROUND {
        PostMessageW(st.hwnd, WM_RESYNC_TASKBAR, 0, 0);
    }
}

unsafe extern "system" fn overlay_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if let Some(st) = app_state() {
        if msg == st.wm_taskbar_created && st.wm_taskbar_created != 0 {
            st.remove_tray_icon();
            st.add_tray_icon();
            st.tray_pid = 0;
            st.update_all(true);
            return 0;
        }
        if msg == st.wm_open_settings && st.wm_open_settings != 0 {
            open_settings_window(st);
            return 0;
        }

        match msg {
            WM_TIMER => {
                if wparam == TIMER_UPDATE {
                    st.update_all(false);
                } else if wparam == TIMER_RESYNC {
                    KillTimer(hwnd, TIMER_RESYNC);
                    st.update_layout_and_render(false);
                }
                return 0;
            }

            WM_RESYNC_TASKBAR => {
                st.update_layout_and_render(false);
                SetTimer(hwnd, TIMER_RESYNC, 300, ptr::null());
                return 0;
            }

            WM_TRAYICON => {
                let ev = lparam as UINT;
                if ev == WM_LBUTTONUP {
                    open_settings_window(st);
                } else if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                    st.reading = PowerReading::read(&st.apis, &st.cfg, st.light_theme);
                    st.show_context_menu();
                }
                return 0;
            }

            WM_RBUTTONUP => {
                if !st.cfg.click_through || st.drag_mode {
                    st.reading = PowerReading::read(&st.apis, &st.cfg, st.light_theme);
                    st.show_context_menu();
                }
                return 0;
            }

            WM_LBUTTONDBLCLK => {
                if !st.cfg.click_through && !st.drag_mode {
                    open_settings_window(st);
                }
                return 0;
            }

            WM_LBUTTONDOWN => {
                if st.drag_mode {
                    let mut pt = POINT::default();
                    GetCursorPos(&mut pt);
                    st.dragging = true;
                    st.drag_start_cursor_x = pt.x;
                    st.drag_start_win_x = st.renderer.last_x;
                    SetCapture(hwnd);
                }
                return 0;
            }

            WM_MOUSEMOVE => {
                if st.drag_mode && st.dragging {
                    let tray = FindWindowW(to_wide("Shell_TrayWnd").as_ptr(), ptr::null());
                    let mut tr = RECT::default();
                    if !tray.is_null() && GetWindowRect(tray, &mut tr) != 0 {
                        let mut pt = POINT::default();
                        GetCursorPos(&mut pt);
                        let dpi = st.apis.effective_dpi(tray);
                        let min_x = tr.left + MulDiv(2, dpi as i32, 96);
                        let max_x = tr.right - st.renderer.last_w - MulDiv(2, dpi as i32, 96);
                        let new_x = (st.drag_start_win_x + (pt.x - st.drag_start_cursor_x))
                            .clamp(min_x, max_x.max(min_x));
                        let gap_px = (tr.right - (new_x + st.renderer.last_w)).max(2);
                        let is_tab = st.is_collapsed_tablet;
                        let prof = st.cfg.active_profile_mut(is_tab);
                        prof.custom_right_offset_dip = MulDiv(gap_px, 96, dpi as i32).max(2) as u32;
                        prof.pos_mode = PosMode::Custom;
                        st.update_layout_and_render(false);
                        sync_settings_controls(st);
                    }
                }
                return 0;
            }

            WM_LBUTTONUP => {
                if st.dragging {
                    ReleaseCapture();
                    st.dragging = false;
                    st.drag_mode = false;
                    st.apply_click_through();
                    st.cfg.save();
                    st.update_layout_and_render(true);
                    sync_settings_controls(st);
                }
                return 0;
            }

            WM_SETTINGCHANGE => {
                if wparam == SPI_SETWORKAREA {
                    st.update_layout_and_render(true);
                    SetTimer(hwnd, TIMER_RESYNC, 300, ptr::null());
                } else if lparam != 0 {
                    let mut len = 0usize;
                    let p = lparam as *const u16;
                    while len < 64 && *p.add(len) != 0 {
                        len += 1;
                    }
                    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                    if s == "ImmersiveColorSet" {
                        st.light_theme = read_system_light_theme();
                        st.update_all(true);
                    }
                }
                return 0;
            }

            WM_DISPLAYCHANGE | WM_DPICHANGED => {
                st.update_layout_and_render(true);
                SetTimer(hwnd, TIMER_RESYNC, 350, ptr::null());
                return 0;
            }

            WM_POWERBROADCAST => {
                match wparam {
                    PBT_APMPOWERSTATUSCHANGE => {
                        st.update_all(false);
                    }
                    PBT_APMSUSPEND => {
                        st.stop_update_timer();
                    }
                    PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => {
                        st.display_off = false;
                        st.update_all(true);
                        st.start_update_timer();
                    }
                    PBT_POWERSETTINGCHANGE if lparam != 0 => {
                        let pbs = &*(lparam as *const POWERBROADCAST_SETTING);
                        if pbs.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && pbs.DataLength >= 4 {
                            let state = *(pbs.Data.as_ptr() as *const DWORD);
                            if state == 0 {
                                st.display_off = true;
                                st.stop_update_timer();
                            } else {
                                st.display_off = false;
                                st.update_all(true);
                                st.start_update_timer();
                            }
                        }
                    }
                    _ => {}
                }
                return 1;
            }

            WM_COMMAND => {
                st.handle_menu_command(wparam & 0xFFFF);
                return 0;
            }

            WM_MOUSEACTIVATE => return MA_NOACTIVATE,

            WM_DESTROY => {
                if !st.settings_hwnd.is_null() {
                    DestroyWindow(st.settings_hwnd);
                    st.settings_hwnd = ptr::null_mut();
                }
                st.stop_update_timer();
                KillTimer(hwnd, TIMER_RESYNC);
                st.remove_win_event_hooks();
                if !st.power_notify.is_null() {
                    if let Some(f) = st.apis.unregister_power_setting {
                        f(st.power_notify);
                    }
                    st.power_notify = ptr::null_mut();
                }
                st.remove_tray_icon();
                st.renderer.cleanup();
                if !st.hicon_small.is_null() {
                    DestroyIcon(st.hicon_small);
                }
                if !st.hicon_large.is_null() && st.hicon_large != st.hicon_small {
                    DestroyIcon(st.hicon_large);
                }
                PostQuitMessage(0);
                return 0;
            }

            _ => {}
        }
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn main() {
    unsafe {
        let wm_open_settings = RegisterWindowMessageW(to_wide("Watts_OpenSettings_v1").as_ptr());

        // Single-instance check: launching Watts.exe a 2nd time opens Dashboard & Settings!
        let mutex = CreateMutexW(ptr::null(), 1, to_wide(APP_MUTEX_NAME).as_ptr());
        if mutex.is_null() {
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let existing = FindWindowW(to_wide(APP_CLASS_NAME).as_ptr(), ptr::null());
            if !existing.is_null() && wm_open_settings != 0 {
                PostMessageW(existing, wm_open_settings, 0, 0);
            }
            CloseHandle(mutex);
            return;
        }

        let hinst = GetModuleHandleW(ptr::null());
        let apis = DynApis::load();
        let cfg = Config::load();
        let light_theme = read_system_light_theme();
        let wm_taskbar_created = RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr());

        let mut hicon_small = LoadImageW(
            hinst,
            IDI_APP_ICON as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        let mut hicon_large = LoadImageW(
            hinst,
            IDI_APP_ICON as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        if hicon_small.is_null() {
            hicon_small = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
        }
        if hicon_large.is_null() {
            hicon_large = hicon_small;
        }

        let cls_w = to_wide(APP_CLASS_NAME);
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as UINT,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(overlay_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: hicon_large,
            hCursor: LoadCursorW(ptr::null_mut(), IDC_SIZEWE),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: cls_w.as_ptr(),
            hIconSm: hicon_small,
        };
        if RegisterClassExW(&wc) == 0 {
            CloseHandle(mutex);
            return;
        }

        register_ui_classes(hinst, hicon_large, hicon_small);

        let mut state = Box::new(AppState {
            hinst,
            hwnd: ptr::null_mut(),
            settings_hwnd: ptr::null_mut(),
            settings_font: ptr::null_mut(),
            settings_bold_font: ptr::null_mut(),
            settings_small_font: ptr::null_mut(),
            hicon_small,
            hicon_large,
            wm_taskbar_created,
            wm_open_settings,
            apis,
            cfg,
            power_notify: ptr::null_mut(),
            hook_loc: ptr::null_mut(),
            hook_fg: ptr::null_mut(),
            tray_pid: 0,
            nid: std::mem::zeroed(),
            tray_added: false,
            last_tip: String::new(),
            display_off: false,
            light_theme,
            is_visible: false,
            is_collapsed_tablet: false,
            drag_mode: false,
            dragging: false,
            drag_start_cursor_x: 0,
            drag_start_win_x: 0,
            reading: PowerReading::default(),
            hardware: BatteryHardware::default(),
            last_hw_refresh_ms: 0,
            history: PowerHistory::new(),
            alerts: AlertTracker::default(),
            renderer: OverlayRenderer::new(),
        });

        APP = &mut *state as *mut AppState;

        let mut ex_style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED;
        if state.cfg.click_through {
            ex_style |= WS_EX_TRANSPARENT;
        }

        let hwnd = CreateWindowExW(
            ex_style,
            cls_w.as_ptr(),
            to_wide("Watts").as_ptr(),
            WS_POPUP,
            0, 0, 1, 1,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            APP = ptr::null_mut();
            CloseHandle(mutex);
            return;
        }
        state.hwnd = hwnd;

        if let Some(f) = state.apis.register_power_setting {
            state.power_notify = f(hwnd, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        }

        state.add_tray_icon();
        state.update_all(true);
        state.start_update_timer();

        // Trim startup working set so idle RAM footprint stays ultra-small
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            if !state.settings_hwnd.is_null() && IsDialogMessageW(state.settings_hwnd, &mut msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        APP = ptr::null_mut();
        CloseHandle(mutex);
    }
}
