//! Persistent configuration for Watts (HKCU\Software\Watts)
//! Includes separate taskbar profiles for Tablet (24px collapsed) and Laptop (48px desktop),
//! appearance personalization, battery alerts, and Windows autostart.

use crate::win32::*;
use std::ptr;

pub const REG_SETTINGS_PATH: &str = "Software\\Watts";
pub const REG_RUN_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const REG_RUN_VALUE: &str = "Watts";

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PosMode {
    RightTray = 0,
    Left = 1,
    Custom = 2,
}

impl PosMode {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Left,
            2 => Self::Custom,
            _ => Self::RightTray,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum FormatMode {
    Signed = 0,    // -8.4 W / +15.2 W
    Unsigned = 1,  // 8.4 W
    WithPct = 2,   // -8.4 W  75%
    WithTime = 3,  // -8.4 W · 3h20m
}

impl FormatMode {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Unsigned,
            2 => Self::WithPct,
            3 => Self::WithTime,
            _ => Self::Signed,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ColorTheme {
    AutoStatus = 0, // Green charging, White/Black normal, Amber high drain
    Monochrome = 1, // Pure white/black matching Windows clock
    White = 2,
    Emerald = 3,
    Cyan = 4,
    Amber = 5,
    Coral = 6,
}

impl ColorTheme {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Monochrome,
            2 => Self::White,
            3 => Self::Emerald,
            4 => Self::Cyan,
            5 => Self::Amber,
            6 => Self::Coral,
            _ => Self::AutoStatus,
        }
    }
}

/// Independent taskbar placement & font profile (one for Tablet 24px, one for Laptop 48px).
#[derive(Clone, Copy)]
pub struct BarProfile {
    pub pos_mode: PosMode,
    pub custom_right_offset_dip: u32,
    pub offset_x_dip: i32,
    pub offset_y_dip: i32,
    pub font_size_dip: u32, // 0 = Auto
}

impl BarProfile {
    pub fn default_tablet() -> Self {
        Self {
            pos_mode: PosMode::RightTray,
            custom_right_offset_dip: 134,
            offset_x_dip: 0,
            offset_y_dip: 0,
            font_size_dip: 0,
        }
    }

    pub fn default_desktop() -> Self {
        Self {
            pos_mode: PosMode::RightTray,
            custom_right_offset_dip: 220,
            offset_x_dip: 0,
            offset_y_dip: 0,
            font_size_dip: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Config {
    pub tablet: BarProfile,
    pub desktop: BarProfile,
    pub format_mode: FormatMode,
    pub interval_ms: u32,
    pub color_theme: ColorTheme,
    pub bold_text: bool,
    pub drop_shadow: bool,
    pub click_through: bool,
    pub alert_charge_80: bool,
    pub alert_high_drain: bool,
    pub alert_low_battery: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tablet: BarProfile::default_tablet(),
            desktop: BarProfile::default_desktop(),
            format_mode: FormatMode::Signed,
            interval_ms: 2000,
            color_theme: ColorTheme::AutoStatus,
            bold_text: false,
            drop_shadow: false,
            click_through: true,
            alert_charge_80: true,
            alert_high_drain: true,
            alert_low_battery: false,
        }
    }
}

impl Config {
    pub fn active_profile(&self, is_tablet: bool) -> &BarProfile {
        if is_tablet { &self.tablet } else { &self.desktop }
    }

    pub fn active_profile_mut(&mut self, is_tablet: bool) -> &mut BarProfile {
        if is_tablet { &mut self.tablet } else { &mut self.desktop }
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        unsafe {
            let mut hkey: HKEY = ptr::null_mut();
            let path = to_wide(REG_SETTINGS_PATH);
            if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS {
                return cfg;
            }

            let read_u32 = |name: &str| -> Option<u32> {
                let mut val: u32 = 0;
                let mut sz: DWORD = 4;
                let mut ty: DWORD = 0;
                let wn = to_wide(name);
                if RegQueryValueExW(hkey, wn.as_ptr(), ptr::null_mut(), &mut ty, &mut val as *mut u32 as *mut u8, &mut sz) == ERROR_SUCCESS && ty == REG_DWORD {
                    Some(val)
                } else {
                    None
                }
            };

            // Tablet profile
            if let Some(v) = read_u32("TabPosMode") { cfg.tablet.pos_mode = PosMode::from_u32(v); }
            if let Some(v) = read_u32("TabCustomRightDip") { cfg.tablet.custom_right_offset_dip = v.clamp(2, 3000); }
            if let Some(v) = read_u32("TabOffsetXDip") { cfg.tablet.offset_x_dip = (v as i32).clamp(-400, 400); }
            if let Some(v) = read_u32("TabOffsetYDip") { cfg.tablet.offset_y_dip = (v as i32).clamp(-40, 40); }
            if let Some(v) = read_u32("TabFontDip") { cfg.tablet.font_size_dip = v.min(24); }

            // Desktop profile
            if let Some(v) = read_u32("DeskPosMode") { cfg.desktop.pos_mode = PosMode::from_u32(v); }
            if let Some(v) = read_u32("DeskCustomRightDip") { cfg.desktop.custom_right_offset_dip = v.clamp(2, 3000); }
            if let Some(v) = read_u32("DeskOffsetXDip") { cfg.desktop.offset_x_dip = (v as i32).clamp(-400, 400); }
            if let Some(v) = read_u32("DeskOffsetYDip") { cfg.desktop.offset_y_dip = (v as i32).clamp(-40, 40); }
            if let Some(v) = read_u32("DeskFontDip") { cfg.desktop.font_size_dip = v.min(24); }

            // General & appearance
            if let Some(v) = read_u32("FormatMode") { cfg.format_mode = FormatMode::from_u32(v); }
            if let Some(v) = read_u32("IntervalMs") { if (500..=10000).contains(&v) { cfg.interval_ms = v; } }
            if let Some(v) = read_u32("ColorTheme") { cfg.color_theme = ColorTheme::from_u32(v); }
            if let Some(v) = read_u32("BoldText") { cfg.bold_text = v != 0; }
            if let Some(v) = read_u32("DropShadow") { cfg.drop_shadow = v != 0; }
            if let Some(v) = read_u32("ClickThrough") { cfg.click_through = v != 0; }
            if let Some(v) = read_u32("AlertCharge80") { cfg.alert_charge_80 = v != 0; }
            if let Some(v) = read_u32("AlertHighDrain") { cfg.alert_high_drain = v != 0; }
            if let Some(v) = read_u32("AlertLowBattery") { cfg.alert_low_battery = v != 0; }

            RegCloseKey(hkey);
        }
        cfg
    }

    pub fn save(&self) {
        unsafe {
            let mut hkey: HKEY = ptr::null_mut();
            let path = to_wide(REG_SETTINGS_PATH);
            if RegCreateKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, ptr::null(), 0, KEY_WRITE, ptr::null(), &mut hkey, ptr::null_mut()) != ERROR_SUCCESS {
                return;
            }

            let write_u32 = |name: &str, val: u32| {
                let wn = to_wide(name);
                RegSetValueExW(hkey, wn.as_ptr(), 0, REG_DWORD, &val as *const u32 as *const u8, 4);
            };

            write_u32("TabPosMode", self.tablet.pos_mode as u32);
            write_u32("TabCustomRightDip", self.tablet.custom_right_offset_dip);
            write_u32("TabOffsetXDip", self.tablet.offset_x_dip as u32);
            write_u32("TabOffsetYDip", self.tablet.offset_y_dip as u32);
            write_u32("TabFontDip", self.tablet.font_size_dip);

            write_u32("DeskPosMode", self.desktop.pos_mode as u32);
            write_u32("DeskCustomRightDip", self.desktop.custom_right_offset_dip);
            write_u32("DeskOffsetXDip", self.desktop.offset_x_dip as u32);
            write_u32("DeskOffsetYDip", self.desktop.offset_y_dip as u32);
            write_u32("DeskFontDip", self.desktop.font_size_dip);

            write_u32("FormatMode", self.format_mode as u32);
            write_u32("IntervalMs", self.interval_ms);
            write_u32("ColorTheme", self.color_theme as u32);
            write_u32("BoldText", self.bold_text as u32);
            write_u32("DropShadow", self.drop_shadow as u32);
            write_u32("ClickThrough", self.click_through as u32);
            write_u32("AlertCharge80", self.alert_charge_80 as u32);
            write_u32("AlertHighDrain", self.alert_high_drain as u32);
            write_u32("AlertLowBattery", self.alert_low_battery as u32);

            RegCloseKey(hkey);
        }
    }
}

pub fn is_autostart_enabled() -> bool {
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let path = to_wide(REG_RUN_PATH);
        if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS {
            return false;
        }
        let val = to_wide(REG_RUN_VALUE);
        let mut ty: DWORD = 0;
        let mut sz: DWORD = 0;
        let ok = RegQueryValueExW(hkey, val.as_ptr(), ptr::null_mut(), &mut ty, ptr::null_mut(), &mut sz) == ERROR_SUCCESS;
        RegCloseKey(hkey);
        ok
    }
}

pub fn set_autostart(enable: bool) {
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let path = to_wide(REG_RUN_PATH);
        if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_WRITE, &mut hkey) != ERROR_SUCCESS {
            return;
        }
        let val = to_wide(REG_RUN_VALUE);
        if enable {
            let mut buf = [0u16; 260];
            let len = GetModuleFileNameW(ptr::null_mut(), buf.as_mut_ptr(), 260) as usize;
            if len > 0 && len < 256 {
                let exe = String::from_utf16_lossy(&buf[..len]);
                let quoted = to_wide(&format!("\"{}\"", exe));
                RegSetValueExW(hkey, val.as_ptr(), 0, REG_SZ, quoted.as_ptr() as *const u8, (quoted.len() * 2) as DWORD);
            }
        } else {
            RegDeleteValueW(hkey, val.as_ptr());
        }
        // Clean up legacy WattBar / WattsApp autostart entries if present
        let old1 = to_wide("WattBar");
        RegDeleteValueW(hkey, old1.as_ptr());
        let old2 = to_wide("WattsApp");
        RegDeleteValueW(hkey, old2.as_ptr());
        RegCloseKey(hkey);
    }
}

pub fn read_system_light_theme() -> bool {
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let path = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS {
            return false;
        }
        let wn = to_wide("SystemUsesLightTheme");
        let mut val: DWORD = 0;
        let mut sz: DWORD = 4;
        let mut ty: DWORD = 0;
        let light = RegQueryValueExW(hkey, wn.as_ptr(), ptr::null_mut(), &mut ty, &mut val as *mut u32 as *mut u8, &mut sz) == ERROR_SUCCESS
            && ty == REG_DWORD
            && val != 0;
        RegCloseKey(hkey);
        light
    }
}
