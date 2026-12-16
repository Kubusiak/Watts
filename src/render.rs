//! Crisp zero-bloat per-pixel alpha DIB rendering for the Windows 11 taskbar overlay.
//! Supports gamma-boosted smooth anti-aliasing, Bold weight, optional subtle 1px drop shadow,
//! custom colors, and translucent drag-mode pill.

use crate::win32::*;
use std::mem::size_of;
use std::ptr;

/* Gamma-boost LUT (gamma ~ 1.38) so grayscale GDI text matches Windows 11 DirectWrite crispness */
const GAMMA_LUT: [u8; 256] = [
      0,   5,   8,  10,  13,  15,  17,  19,  21,  23,  25,  27,  29,  30,  32,  34,
     35,  37,  38,  40,  42,  43,  45,  46,  47,  49,  50,  52,  53,  55,  56,  57,
     59,  60,  61,  63,  64,  65,  66,  68,  69,  70,  71,  73,  74,  75,  76,  78,
     79,  80,  81,  82,  84,  85,  86,  87,  88,  89,  91,  92,  93,  94,  95,  96,
     97,  98,  99, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113,
    114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129,
    130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 144,
    145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 162, 163, 164, 165, 166, 167, 168, 169, 169, 170, 171, 172, 173,
    174, 175, 175, 176, 177, 178, 179, 180, 180, 181, 182, 183, 184, 185, 185, 186,
    187, 188, 189, 190, 190, 191, 192, 193, 194, 194, 195, 196, 197, 198, 198, 199,
    200, 201, 202, 202, 203, 204, 205, 206, 206, 207, 208, 209, 209, 210, 211, 212,
    213, 213, 214, 215, 216, 216, 217, 218, 219, 219, 220, 221, 222, 222, 223, 224,
    225, 225, 226, 227, 228, 228, 229, 230, 231, 231, 232, 233, 234, 234, 235, 236,
    237, 237, 238, 239, 240, 240, 241, 242, 242, 243, 244, 245, 245, 246, 247, 247,
    248, 249, 250, 250, 251, 252, 252, 253, 254, 254, 255, 255, 255, 255, 255, 255,
];

#[derive(PartialEq, Eq, Default)]
struct RenderKey {
    text: String,
    color: COLORREF,
    drag_mode: bool,
    light_theme: bool,
    drop_shadow: bool,
    bold: bool,
    w: i32,
    h: i32,
}

pub struct OverlayRenderer {
    font: HFONT,
    font_px: i32,
    font_weight: LONG,

    mem_dc: HDC,
    dib_bmp: HBITMAP,
    dib_bits: *mut u32,
    dib_w: i32,
    dib_h: i32,

    alpha_scratch: Vec<u8>,
    last_key: RenderKey,
    pub last_x: i32,
    pub last_y: i32,
    pub last_w: i32,
    pub last_h: i32,
}

impl OverlayRenderer {
    pub fn new() -> Self {
        Self {
            font: ptr::null_mut(),
            font_px: 0,
            font_weight: 0,
            mem_dc: ptr::null_mut(),
            dib_bmp: ptr::null_mut(),
            dib_bits: ptr::null_mut(),
            dib_w: 0,
            dib_h: 0,
            alpha_scratch: Vec::new(),
            last_key: RenderKey::default(),
            last_x: -99999,
            last_y: -99999,
            last_w: 0,
            last_h: 0,
        }
    }

    pub unsafe fn ensure_font(&mut self, px_height: i32, bold: bool) {
        let weight = if bold { FW_BOLD } else { FW_NORMAL };
        if !self.font.is_null() && self.font_px == px_height && self.font_weight == weight {
            return;
        }
        if !self.font.is_null() {
            DeleteObject(self.font);
            self.font = ptr::null_mut();
        }

        let mut lf: LOGFONTW = std::mem::zeroed();
        lf.lfHeight = -px_height;
        lf.lfWeight = weight;
        lf.lfCharSet = DEFAULT_CHARSET;
        lf.lfOutPrecision = OUT_TT_PRECIS;
        lf.lfQuality = ANTIALIASED_QUALITY;
        lf.lfPitchAndFamily = VARIABLE_PITCH | FF_SWISS;
        copy_wide_into(&mut lf.lfFaceName, "Segoe UI Variable Text");

        self.font = CreateFontIndirectW(&lf);
        if self.font.is_null() {
            copy_wide_into(&mut lf.lfFaceName, "Segoe UI");
            self.font = CreateFontIndirectW(&lf);
        }
        self.font_px = px_height;
        self.font_weight = weight;
    }

    unsafe fn ensure_dc(&mut self) -> bool {
        if self.mem_dc.is_null() {
            let scr = GetDC(ptr::null_mut());
            self.mem_dc = CreateCompatibleDC(scr);
            if !scr.is_null() {
                ReleaseDC(ptr::null_mut(), scr);
            }
        }
        !self.mem_dc.is_null()
    }

    unsafe fn ensure_dib(&mut self, w: i32, h: i32) -> bool {
        if !self.ensure_dc() {
            return false;
        }
        if !self.dib_bmp.is_null() && self.dib_w == w && self.dib_h == h {
            return true;
        }
        if !self.dib_bmp.is_null() {
            DeleteObject(self.dib_bmp);
            self.dib_bmp = ptr::null_mut();
            self.dib_bits = ptr::null_mut();
        }

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h; // top-down DIB
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits: *mut std::ffi::c_void = ptr::null_mut();
        self.dib_bmp = CreateDIBSection(self.mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if self.dib_bmp.is_null() || bits.is_null() {
            self.dib_w = 0;
            self.dib_h = 0;
            return false;
        }

        SelectObject(self.mem_dc, self.dib_bmp);
        self.dib_bits = bits as *mut u32;
        self.dib_w = w;
        self.dib_h = h;
        true
    }

    pub unsafe fn measure_text(&mut self, text: &str) -> (i32, i32) {
        if !self.ensure_dc() || self.font.is_null() {
            return (48, 16);
        }
        let wide = to_wide(text);
        let old = SelectObject(self.mem_dc, self.font);
        let mut rc = RECT::default();
        DrawTextW(self.mem_dc, wide.as_ptr(), -1, &mut rc, DT_SINGLELINE | DT_CALCRECT | DT_NOPREFIX);
        SelectObject(self.mem_dc, old);
        (rc.right - rc.left, rc.bottom - rc.top)
    }

    #[allow(clippy::too_many_arguments)]
    pub unsafe fn render_and_update(
        &mut self,
        hwnd: HWND,
        text: &str,
        color: COLORREF,
        drag_mode: bool,
        light_theme: bool,
        drop_shadow: bool,
        bold: bool,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        force_repaint: bool,
        currently_visible: bool,
    ) {
        let key = RenderKey {
            text: text.to_string(),
            color,
            drag_mode,
            light_theme,
            drop_shadow,
            bold,
            w,
            h,
        };

        let need_repaint = force_repaint || self.last_key != key;
        let need_move = self.last_x != x || self.last_y != y || self.last_w != w || self.last_h != h;

        if !need_repaint && !need_move && currently_visible {
            return;
        }

        if !self.ensure_dib(w, h) {
            return;
        }

        if need_repaint {
            let count = (w as usize) * (h as usize);
            let pixels = std::slice::from_raw_parts_mut(self.dib_bits, count);
            pixels.fill(0);

            let wide = to_wide(text);
            let old = SelectObject(self.mem_dc, self.font);
            SetBkMode(self.mem_dc, TRANSPARENT);
            SetTextColor(self.mem_dc, rgb(255, 255, 255));
            let mut rc = RECT { left: 0, top: 0, right: w, bottom: h };
            DrawTextW(self.mem_dc, wide.as_ptr(), -1, &mut rc, DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX);
            SelectObject(self.mem_dc, old);
            GdiFlush();

            // Extract gamma-boosted alpha coverage mask
            self.alpha_scratch.resize(count, 0);
            for i in 0..count {
                let cov = ((pixels[i] >> 8) & 0xFF) as usize;
                self.alpha_scratch[i] = GAMMA_LUT[cov];
            }

            let t_r = get_r(color) as u32;
            let t_g = get_g(color) as u32;
            let t_b = get_b(color) as u32;

            // Shadow ink: subtle dark shadow on dark taskbar, subtle bright halo on light taskbar
            let (sh_r, sh_g, sh_b): (u32, u32, u32) = if light_theme { (255, 255, 255) } else { (0, 0, 0) };

            let (bg_r, bg_g, bg_b): (u32, u32, u32) = if light_theme { (255, 255, 255) } else { (20, 20, 20) };
            let (brd_r, brd_g, brd_b): (u32, u32, u32) = if light_theme { (0, 120, 215) } else { (74, 222, 128) };

            let wu = w as usize;
            let hu = h as usize;

            for py in 0..hu {
                for px in 0..wu {
                    let idx = py * wu + px;
                    let a = self.alpha_scratch[idx] as u32;

                    // Base layer (either transparent, or translucent pill in drag mode)
                    let (mut dst_a, mut dst_r, mut dst_g, mut dst_b): (u32, u32, u32, u32) = if drag_mode {
                        let is_border = px == 0 || py == 0 || px + 1 == wu || py + 1 == hu;
                        let ba = if is_border { 220 } else { 150 };
                        let (br, bg, bb) = if is_border { (brd_r, brd_g, brd_b) } else { (bg_r, bg_g, bg_b) };
                        (ba, (br * ba + 127) / 255, (bg * ba + 127) / 255, (bb * ba + 127) / 255)
                    } else {
                        (0, 0, 0, 0)
                    };

                    // Optional subtle 1px drop shadow (offset +1,+1 at ~50% opacity)
                    if drop_shadow && px > 0 && py > 0 {
                        let sa_raw = self.alpha_scratch[(py - 1) * wu + (px - 1)] as u32;
                        if sa_raw > 0 {
                            let sa = (sa_raw * 130) / 255;
                            let inv = 255 - sa;
                            let sr = (sh_r * sa + 127) / 255;
                            let sg = (sh_g * sa + 127) / 255;
                            let sb = (sh_b * sa + 127) / 255;
                            dst_a = sa + (dst_a * inv + 127) / 255;
                            dst_r = sr + (dst_r * inv + 127) / 255;
                            dst_g = sg + (dst_g * inv + 127) / 255;
                            dst_b = sb + (dst_b * inv + 127) / 255;
                        }
                    }

                    // Composite foreground text over base+shadow (Porter-Duff source-over)
                    if a > 0 {
                        let inv = 255 - a;
                        let tr = (t_r * a + 127) / 255;
                        let tg = (t_g * a + 127) / 255;
                        let tb = (t_b * a + 127) / 255;
                        dst_a = (a + (dst_a * inv + 127) / 255).min(255);
                        dst_r = (tr + (dst_r * inv + 127) / 255).min(dst_a);
                        dst_g = (tg + (dst_g * inv + 127) / 255).min(dst_a);
                        dst_b = (tb + (dst_b * inv + 127) / 255).min(dst_a);
                    }

                    pixels[idx] = (dst_a << 24) | (dst_r << 16) | (dst_g << 8) | dst_b;
                }
            }

            self.last_key = key;
        }

        let pt_dst = POINT { x, y };
        let pt_src = POINT { x: 0, y: 0 };
        let sz = SIZE { cx: w, cy: h };
        let bf = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA,
        };

        UpdateLayeredWindow(hwnd, ptr::null_mut(), &pt_dst, &sz, self.mem_dc, &pt_src, 0, &bf, ULW_ALPHA);
        self.last_x = x;
        self.last_y = y;
        self.last_w = w;
        self.last_h = h;
    }

    pub unsafe fn cleanup(&mut self) {
        if !self.font.is_null() {
            DeleteObject(self.font);
            self.font = ptr::null_mut();
        }
        if !self.dib_bmp.is_null() {
            DeleteObject(self.dib_bmp);
            self.dib_bmp = ptr::null_mut();
            self.dib_bits = ptr::null_mut();
        }
        if !self.mem_dc.is_null() {
            DeleteDC(self.mem_dc);
            self.mem_dc = ptr::null_mut();
        }
    }
}
