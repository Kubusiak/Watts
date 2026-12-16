//! Power & Battery engine for Watts:
//! - Ultra-fast kernel query via CallNtPowerInformation(SystemBatteryState)
//! - Unprivileged hardware details via IOCTL_BATTERY_QUERY_INFORMATION (Design/Full mWh, Health%, Cycles, V, A)
//! - Fixed-size ring buffer (zero heap allocations) for 15-min live power history graph + Avg/Min/Max
//! - Windows 11 Modern Standby Power Mode overlay switcher (with legacy PowerSetActiveScheme fallback)
//! - Smart battery alerts with hysteresis (80% charge protection, sustained high drain, low battery)

use crate::config::{ColorTheme, Config, FormatMode};
use crate::win32::*;
use std::mem::size_of;
use std::ptr;

/* Windows 11 Modern Standby Power Mode Overlay GUIDs */
const GUID_OVERLAY_BETTER_BATTERY: GUID = GUID {
    data1: 0x961c_c777,
    data2: 0x2547,
    data3: 0x4f9d,
    data4: [0x81, 0x74, 0x7d, 0x86, 0x18, 0x1b, 0x8a, 0x7a],
};
const GUID_OVERLAY_BALANCED: GUID = GUID {
    data1: 0,
    data2: 0,
    data3: 0,
    data4: [0; 8],
};
const GUID_OVERLAY_MAX_PERF: GUID = GUID {
    data1: 0xded5_74b5,
    data2: 0x45a0,
    data3: 0x4f42,
    data4: [0x87, 0x37, 0x46, 0x34, 0x5c, 0x09, 0xc2, 0x38],
};

/* Legacy Power Scheme GUIDs (fallback for non-Modern-Standby systems) */
const GUID_LEGACY_SAVER: GUID = GUID {
    data1: 0xa184_1308,
    data2: 0x3541,
    data3: 0x4fab,
    data4: [0xbc, 0x81, 0xf7, 0x15, 0x56, 0xf2, 0x0b, 0x4a],
};
const GUID_LEGACY_BALANCED: GUID = GUID {
    data1: 0x381b_4222,
    data2: 0xf694,
    data3: 0x41f0,
    data4: [0x96, 0x85, 0xff, 0x5b, 0xb2, 0x60, 0xdf, 0x2e],
};
const GUID_LEGACY_HIGH_PERF: GUID = GUID {
    data1: 0x8c5e_7fda,
    data2: 0xe8bf,
    data3: 0x4a96,
    data4: [0x9a, 0x85, 0xa6, 0xe2, 0x3a, 0x8c, 0x63, 0x5c],
};

/* GUID_DEVCLASS_BATTERY interface: {72631e54-78a4-11d0-bcf7-00aa00b7b32a} */
const GUID_DEVICE_BATTERY: GUID = GUID {
    data1: 0x7263_1e54,
    data2: 0x78a4,
    data3: 0x11d0,
    data4: [0xbc, 0xf7, 0x00, 0xaa, 0x00, 0xb7, 0xb3, 0x2a],
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    Saver,
    Balanced,
    Performance,
}

impl PowerMode {
    pub fn label_pl(self) -> &'static str {
        match self {
            Self::Saver => "Oszcz\u{0119}dzanie energii",
            Self::Balanced => "Zr\u{00F3}wnowa\u{017C}ony",
            Self::Performance => "Najwy\u{017C}sza wydajno\u{015B}\u{0107}",
        }
    }
}

pub fn get_active_power_mode(apis: &DynApis) -> PowerMode {
    unsafe {
        if let Some(f) = apis.power_get_overlay {
            let mut g = GUID::default();
            if f(&mut g) == 0 {
                if g == GUID_OVERLAY_BETTER_BATTERY {
                    return PowerMode::Saver;
                } else if g == GUID_OVERLAY_MAX_PERF {
                    return PowerMode::Performance;
                }
                return PowerMode::Balanced;
            }
        }
    }
    PowerMode::Balanced
}

pub fn set_active_power_mode(apis: &DynApis, mode: PowerMode) {
    unsafe {
        if let Some(f) = apis.power_set_overlay {
            let guid = match mode {
                PowerMode::Saver => &GUID_OVERLAY_BETTER_BATTERY,
                PowerMode::Balanced => &GUID_OVERLAY_BALANCED,
                PowerMode::Performance => &GUID_OVERLAY_MAX_PERF,
            };
            if f(guid) == 0 {
                return;
            }
        }
        // Fallback to legacy scheme API
        if let Some(set_legacy) = apis.power_set_active_scheme {
            let legacy = match mode {
                PowerMode::Saver => &GUID_LEGACY_SAVER,
                PowerMode::Balanced => &GUID_LEGACY_BALANCED,
                PowerMode::Performance => &GUID_LEGACY_HIGH_PERF,
            };
            set_legacy(ptr::null_mut(), legacy);
        }
    }
}

/// Hardware battery details queried via IOCTL only when Dashboard/Settings is open (0 idle overhead).
#[derive(Clone, Copy, Default)]
pub struct BatteryHardware {
    pub valid: bool,
    pub designed_mwh: u32,
    pub full_charged_mwh: u32,
    pub cycle_count: u32,
    pub voltage_mv: u32,
    pub current_ma: i32,
}

impl BatteryHardware {
    pub fn health_pct(&self) -> Option<f64> {
        if self.valid && self.designed_mwh > 0 && self.full_charged_mwh > 0 {
            Some((100.0 * self.full_charged_mwh as f64 / self.designed_mwh as f64).min(100.0))
        } else {
            None
        }
    }

    pub fn query() -> Self {
        let mut out = Self::default();
        unsafe {
            // Load setupapi.dll strictly on-demand and unload immediately -> 0 idle RAM!
            let hmod = LoadLibraryW(to_wide("setupapi.dll").as_ptr());
            if hmod.is_null() {
                return out;
            }
            let p_get_devs = GetProcAddress(hmod, b"SetupDiGetClassDevsW\0".as_ptr());
            let p_enum = GetProcAddress(hmod, b"SetupDiEnumDeviceInterfaces\0".as_ptr());
            let p_detail = GetProcAddress(hmod, b"SetupDiGetDeviceInterfaceDetailW\0".as_ptr());
            let p_destroy = GetProcAddress(hmod, b"SetupDiDestroyDeviceInfoList\0".as_ptr());
            if p_get_devs.is_null() || p_enum.is_null() || p_detail.is_null() || p_destroy.is_null() {
                FreeLibrary(hmod);
                return out;
            }
            let fn_get_devs: PFN_SetupDiGetClassDevsW = std::mem::transmute(p_get_devs);
            let fn_enum: PFN_SetupDiEnumDeviceInterfaces = std::mem::transmute(p_enum);
            let fn_detail: PFN_SetupDiGetDeviceInterfaceDetailW = std::mem::transmute(p_detail);
            let fn_destroy: PFN_SetupDiDestroyDeviceInfoList = std::mem::transmute(p_destroy);

            let hdev = fn_get_devs(
                &GUID_DEVICE_BATTERY,
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if hdev == INVALID_HANDLE_VALUE || hdev.is_null() {
                FreeLibrary(hmod);
                return out;
            }

            let mut did = SP_DEVICE_INTERFACE_DATA {
                cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as DWORD,
                InterfaceClassGuid: GUID::default(),
                Flags: 0,
                Reserved: 0,
            };

            let mut idx: DWORD = 0;
            while fn_enum(hdev, ptr::null(), &GUID_DEVICE_BATTERY, idx, &mut did) != 0 {
                idx += 1;
                let mut req: DWORD = 0;
                fn_detail(hdev, &mut did, ptr::null_mut(), 0, &mut req, ptr::null_mut());
                if req < 8 || req > 4096 {
                    continue;
                }

                let mut buf = vec![0u8; req as usize];
                let cb_size: u32 = if size_of::<usize>() == 8 { 8 } else { 6 };
                buf[0..4].copy_from_slice(&cb_size.to_ne_bytes());

                if fn_detail(
                    hdev,
                    &mut did,
                    buf.as_mut_ptr() as *mut _,
                    req,
                    &mut req,
                    ptr::null_mut(),
                ) != 0
                {
                    let path_ptr = buf.as_ptr().add(4) as *const u16;
                    let hbat = CreateFileW(
                        path_ptr,
                        GENERIC_READ | GENERIC_WRITE,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        ptr::null(),
                        OPEN_EXISTING,
                        FILE_ATTRIBUTE_NORMAL,
                        ptr::null_mut(),
                    );
                    if hbat != INVALID_HANDLE_VALUE && !hbat.is_null() {
                        let wait: DWORD = 0;
                        let mut tag: DWORD = 0;
                        let mut ret: DWORD = 0;
                        if DeviceIoControl(
                            hbat,
                            IOCTL_BATTERY_QUERY_TAG,
                            &wait as *const _ as *const _,
                            4,
                            &mut tag as *mut _ as *mut _,
                            4,
                            &mut ret,
                            ptr::null_mut(),
                        ) != 0 && tag != 0
                        {
                            let bqi = BATTERY_QUERY_INFORMATION {
                                BatteryTag: tag,
                                InformationLevel: 0, // BatteryInformation
                                AtRate: 0,
                            };
                            let mut bi = BATTERY_INFORMATION::default();
                            if DeviceIoControl(
                                hbat,
                                IOCTL_BATTERY_QUERY_INFORMATION,
                                &bqi as *const _ as *const _,
                                size_of::<BATTERY_QUERY_INFORMATION>() as DWORD,
                                &mut bi as *mut _ as *mut _,
                                size_of::<BATTERY_INFORMATION>() as DWORD,
                                &mut ret,
                                ptr::null_mut(),
                            ) != 0
                            {
                                out.valid = true;
                                out.designed_mwh = out.designed_mwh.saturating_add(bi.DesignedCapacity);
                                out.full_charged_mwh = out.full_charged_mwh.saturating_add(bi.FullChargedCapacity);
                                if bi.CycleCount > out.cycle_count {
                                    out.cycle_count = bi.CycleCount;
                                }
                            }

                            let bws = BATTERY_WAIT_STATUS {
                                BatteryTag: tag,
                                ..Default::default()
                            };
                            let mut bs = BATTERY_STATUS::default();
                            if DeviceIoControl(
                                hbat,
                                IOCTL_BATTERY_QUERY_STATUS,
                                &bws as *const _ as *const _,
                                size_of::<BATTERY_WAIT_STATUS>() as DWORD,
                                &mut bs as *mut _ as *mut _,
                                size_of::<BATTERY_STATUS>() as DWORD,
                                &mut ret,
                                ptr::null_mut(),
                            ) != 0
                            {
                                if bs.Voltage > 0 && bs.Voltage != 0xFFFF_FFFF {
                                    out.voltage_mv = bs.Voltage;
                                    if bs.Rate != i32::MIN {
                                        // I(mA) = P(mW) * 1000 / V(mV)
                                        let ma = (bs.Rate as i64 * 1000) / (bs.Voltage as i64);
                                        out.current_ma = ma as i32;
                                    }
                                }
                            }
                        }
                        CloseHandle(hbat);
                    }
                }
            }

            fn_destroy(hdev);
            FreeLibrary(hmod);
        }
        out
    }
}

/// Snapshot of live power & battery state.
#[derive(Clone, Default)]
pub struct PowerReading {
    pub present: bool,
    pub ac_online: bool,
    pub charging: bool,
    pub discharging: bool,
    pub rate_known: bool,
    pub watts: f64,       // signed: + charging, - discharging
    pub pct: i32,         // 0..100 or -1
    pub rem_wh: f64,
    pub max_wh: f64,
    pub est_minutes: Option<u32>,
    pub display_text: String,
    pub text_color: COLORREF,
    pub status_line: String,
    pub tooltip: String,
}

impl PowerReading {
    pub fn read(apis: &DynApis, cfg: &Config, light_theme: bool) -> Self {
        let mut sbs = SYSTEM_BATTERY_STATE::default();
        let st = unsafe {
            if let Some(f) = apis.call_nt_power_info {
                f(
                    5, // SystemBatteryState
                    ptr::null(),
                    0,
                    &mut sbs as *mut _ as *mut _,
                    size_of::<SYSTEM_BATTERY_STATE>() as DWORD,
                )
            } else {
                -1
            }
        };

        if st != 0 || sbs.BatteryPresent == 0 {
            return Self {
                present: false,
                pct: -1,
                display_text: "-- W".into(),
                text_color: if light_theme { rgb(90, 90, 90) } else { rgb(210, 210, 210) },
                status_line: "Brak wykrytej baterii".into(),
                tooltip: "Watts\nBrak wykrytej baterii".into(),
                ..Default::default()
            };
        }

        let ac_online = sbs.AcOnLine != 0;
        let charging = sbs.Charging != 0;
        let discharging = sbs.Discharging != 0;
        let rate_known = sbs.Rate != i32::MIN;

        let mut watts = if rate_known { sbs.Rate as f64 / 1000.0 } else { 0.0 };
        if rate_known {
            if discharging && watts > 0.0 {
                watts = -watts;
            } else if charging && watts < 0.0 {
                watts = -watts;
            }
        }
        let abs_w = watts.abs();

        let pct = if sbs.MaxCapacity > 0 {
            let p = ((sbs.RemainingCapacity as u64 * 100 + (sbs.MaxCapacity as u64 / 2))
                / sbs.MaxCapacity as u64) as i32;
            p.clamp(0, 100)
        } else {
            -1
        };

        let rem_wh = sbs.RemainingCapacity as f64 / 1000.0;
        let max_wh = sbs.MaxCapacity as f64 / 1000.0;

        let est_minutes = if discharging && rate_known && abs_w > 0.25 && rem_wh > 0.0 {
            let m = ((rem_wh / abs_w) * 60.0 + 0.5) as u32;
            if m > 0 && m < 6000 { Some(m) } else { None }
        } else if charging && rate_known && watts > 0.25 && max_wh > rem_wh {
            let m = (((max_wh - rem_wh) / watts) * 60.0 + 0.5) as u32;
            if m > 0 && m < 6000 { Some(m) } else { None }
        } else {
            None
        };

        let text_color = match cfg.color_theme {
            ColorTheme::AutoStatus => {
                if !rate_known {
                    if light_theme { rgb(90, 90, 90) } else { rgb(205, 205, 205) }
                } else if charging && watts > 0.1 {
                    if light_theme { rgb(15, 123, 15) } else { rgb(108, 203, 95) }
                } else if discharging && abs_w >= 25.0 {
                    if light_theme { rgb(157, 93, 0) } else { rgb(252, 225, 0) }
                } else if ac_online && !charging && !discharging {
                    if light_theme { rgb(85, 85, 85) } else { rgb(205, 205, 205) }
                } else if light_theme {
                    rgb(20, 20, 20)
                } else {
                    rgb(255, 255, 255)
                }
            }
            ColorTheme::Monochrome => {
                if light_theme { rgb(20, 20, 20) } else { rgb(255, 255, 255) }
            }
            ColorTheme::White => rgb(255, 255, 255),
            ColorTheme::Emerald => if light_theme { rgb(10, 130, 60) } else { rgb(74, 222, 128) },
            ColorTheme::Cyan => if light_theme { rgb(0, 115, 155) } else { rgb(56, 189, 248) },
            ColorTheme::Amber => if light_theme { rgb(160, 92, 0) } else { rgb(251, 191, 36) },
            ColorTheme::Coral => if light_theme { rgb(185, 45, 45) } else { rgb(251, 113, 133) },
        };

        let w_str = if !rate_known {
            if ac_online { "AC".to_string() } else { "-- W".to_string() }
        } else if ac_online && !charging && !discharging && abs_w < 0.05 {
            "0.0 W".to_string()
        } else {
            let sign = if cfg.format_mode == FormatMode::Unsigned {
                ""
            } else if watts > 0.05 {
                "+"
            } else if watts < -0.05 {
                "-"
            } else {
                ""
            };
            if abs_w >= 99.95 {
                format!("{}{:.0} W", sign, abs_w)
            } else {
                format!("{}{:.1} W", sign, abs_w)
            }
        };

        let display_text = match cfg.format_mode {
            FormatMode::Signed | FormatMode::Unsigned => w_str.clone(),
            FormatMode::WithPct => {
                if pct >= 0 { format!("{}  {}%", w_str, pct) } else { w_str.clone() }
            }
            FormatMode::WithTime => {
                if let Some(m) = est_minutes {
                    if m >= 60 {
                        format!("{} \u{00B7} {}h{:02}m", w_str, m / 60, m % 60)
                    } else {
                        format!("{} \u{00B7} {}m", w_str, m)
                    }
                } else if ac_online && !charging && !discharging {
                    format!("{} \u{00B7} AC", w_str)
                } else {
                    w_str.clone()
                }
            }
        };

        let state_pl = if charging {
            "\u{0142}adowanie"
        } else if discharging {
            "pob\u{00F3}r z baterii"
        } else if ac_online {
            "zasilacz (pe\u{0142}na)"
        } else {
            "zasilacz"
        };

        let time_str = match (est_minutes, charging) {
            (Some(m), false) if m >= 60 => format!(" | Pozosta\u{0142}o: ~{}h {:02}m", m / 60, m % 60),
            (Some(m), false) => format!(" | Pozosta\u{0142}o: ~{}m", m),
            (Some(m), true) if m >= 60 => format!(" | Do pe\u{0142}na: ~{}h {:02}m", m / 60, m % 60),
            (Some(m), true) => format!(" | Do pe\u{0142}na: ~{}m", m),
            _ => String::new(),
        };

        let status_line = if pct >= 0 && max_wh > 0.1 {
            format!("{} ({}) | {}% ({:.1}/{:.1} Wh){}", w_str, state_pl, pct, rem_wh, max_wh, time_str)
        } else {
            format!("{} ({})", w_str, state_pl)
        };

        let tip_time = match (est_minutes, charging) {
            (Some(m), false) if m >= 60 => format!("\nPozosta\u{0142}o: ~{}h {:02}m", m / 60, m % 60),
            (Some(m), false) => format!("\nPozosta\u{0142}o: ~{}m", m),
            (Some(m), true) if m >= 60 => format!("\nDo pe\u{0142}na: ~{}h {:02}m", m / 60, m % 60),
            (Some(m), true) => format!("\nDo pe\u{0142}na: ~{}m", m),
            _ => String::new(),
        };

        let tooltip = if pct >= 0 && max_wh > 0.1 {
            format!("Watts: {} ({})\nBateria: {}% ({:.1} / {:.1} Wh){}", w_str, state_pl, pct, rem_wh, max_wh, tip_time)
        } else {
            format!("Watts: {} ({})", w_str, state_pl)
        };

        Self {
            present: true,
            ac_online,
            charging,
            discharging,
            rate_known,
            watts,
            pct,
            rem_wh,
            max_wh,
            est_minutes,
            display_text,
            text_color,
            status_line,
            tooltip,
        }
    }
}

/// Fixed-capacity ring buffer for live power history graph (zero heap allocations!).
pub const HISTORY_CAP: usize = 450; // 15 min @ 2s, 37.5 min @ 5s

#[derive(Clone, Copy, Default)]
pub struct PowerSample {
    pub abs_watts_tenths: u16, // e.g. 84 => 8.4 W
    pub charging: bool,
}

pub struct PowerHistory {
    buf: [PowerSample; HISTORY_CAP],
    head: usize,
    len: usize,
}

impl PowerHistory {
    pub const fn new() -> Self {
        Self {
            buf: [PowerSample { abs_watts_tenths: 0, charging: false }; HISTORY_CAP],
            head: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, abs_watts: f64, charging: bool) {
        let tenths = (abs_watts * 10.0 + 0.5).clamp(0.0, 2500.0) as u16;
        self.buf[self.head] = PowerSample { abs_watts_tenths: tenths, charging };
        self.head = (self.head + 1) % HISTORY_CAP;
        if self.len < HISTORY_CAP {
            self.len += 1;
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns sample at chronological index `i` (0 = oldest, len-1 = newest).
    pub fn get(&self, i: usize) -> PowerSample {
        let start = if self.len < HISTORY_CAP { 0 } else { self.head };
        self.buf[(start + i) % HISTORY_CAP]
    }

    /// Returns (avg_w, min_w, max_w).
    pub fn stats(&self) -> (f64, f64, f64) {
        if self.len == 0 {
            return (0.0, 0.0, 0.0);
        }
        let mut sum: u64 = 0;
        let mut min_v: u16 = u16::MAX;
        let mut max_v: u16 = 0;
        for i in 0..self.len {
            let v = self.get(i).abs_watts_tenths;
            sum += v as u64;
            if v < min_v { min_v = v; }
            if v > max_v { max_v = v; }
        }
        (
            (sum as f64 / self.len as f64) / 10.0,
            min_v as f64 / 10.0,
            max_v as f64 / 10.0,
        )
    }
}

/// Smart non-spammy alert tracker with hysteresis & cooldowns.
#[derive(Default)]
pub struct AlertTracker {
    charge80_fired: bool,
    low_bat_fired: bool,
    high_drain_since_ms: u64,
    last_high_drain_alert_ms: u64,
}

pub struct AlertNotification {
    pub title: &'static str,
    pub body: String,
    pub warning: bool,
}

impl AlertTracker {
    pub fn evaluate(&mut self, cfg: &Config, r: &PowerReading, now_ms: u64) -> Option<AlertNotification> {
        if !r.present {
            return None;
        }

        // 1. 80% Charge Protection Alert (fires once per charge cycle)
        if !r.charging || (r.pct >= 0 && r.pct <= 75) {
            self.charge80_fired = false;
        }
        if cfg.alert_charge_80 && r.charging && r.pct >= 80 && !self.charge80_fired {
            self.charge80_fired = true;
            return Some(AlertNotification {
                title: "Watts \u{2014} Ochrona baterii (80%)",
                body: format!(
                    "Bateria osi\u{0105}gn\u{0119}\u{0142}a {}% ({:.1} W). Mo\u{017C}esz od\u{0142}\u{0105}czy\u{0107} \u{0142}adowark\u{0119}, aby wyd\u{0142}u\u{017C}y\u{0107} \u{017C}ywotno\u{015B}\u{0107} ogniw.",
                    r.pct, r.watts.abs()
                ),
                warning: false,
            });
        }

        // 2. Low Battery Alert (<= 15%, once per discharge cycle)
        if r.charging || r.pct >= 20 {
            self.low_bat_fired = false;
        }
        if cfg.alert_low_battery && r.discharging && r.pct >= 0 && r.pct <= 15 && !self.low_bat_fired {
            self.low_bat_fired = true;
            return Some(AlertNotification {
                title: "Watts \u{2014} Niski poziom baterii",
                body: format!("Pozosta\u{0142}o {}% baterii (pob\u{00F3}r {:.1} W).", r.pct, r.watts.abs()),
                warning: true,
            });
        }

        // 3. Sustained High Drain Alert (>= 25 W on battery for >= 30 s, 15 min cooldown)
        if cfg.alert_high_drain && r.discharging && r.rate_known && r.watts.abs() >= 25.0 {
            if self.high_drain_since_ms == 0 {
                self.high_drain_since_ms = now_ms;
            } else if now_ms.saturating_sub(self.high_drain_since_ms) >= 30_000
                && (self.last_high_drain_alert_ms == 0
                    || now_ms.saturating_sub(self.last_high_drain_alert_ms) >= 900_000)
            {
                self.last_high_drain_alert_ms = now_ms;
                return Some(AlertNotification {
                    title: "Watts \u{2014} Wysoki pob\u{00F3}r mocy",
                    body: format!(
                        "Laptop pobiera {:.1} W z baterii od ponad 30 s. Sprawd\u{017A}, czy co\u{015B} nie obci\u{0105}\u{017C}a procesora w tle.",
                        r.watts.abs()
                    ),
                    warning: true,
                });
            }
        } else {
            self.high_drain_since_ms = 0;
        }

        None
    }
}
