# ⚡ Watts

An ultra-lightweight, native **Windows 11** taskbar power monitor (in watts) written in **pure Rust** — zero external crates, calling Win32 APIs directly.

Built specifically for laptops and **Windows 11 2-in-1 tablets**: works seamlessly on both the standard desktop taskbar (`48 px`) and the **collapsed tablet taskbar (`24 px`)**, where Windows hides regular system tray icons.

---

## 📊 Footprint & Power Efficiency

| Metric | Measured Value |
| --- | --- |
| **Binary size** | `~311 KB` (single standalone `Watts.exe`, no installer) |
| **Idle CPU usage** | **`0.00%`** (`0.0000 s` delta in steady state) |
| **Memory (Working Set)** | **`~1.55 MB`** (`~2.06 MB` private bytes) |
| **External dependencies** | **None** (built-in Windows core DLLs only) |

- Uses `SetCoalescableTimer` so periodic updates coalesce with OS timers and avoid waking the CPU from deep idle C-states.
- Completely pauses polling when the display turns off (`GUID_CONSOLE_DISPLAY_STATE`) or the device suspends.
- Loads `setupapi.dll` strictly on demand to query hardware battery info (`IOCTL_BATTERY_QUERY_INFORMATION`) when the dashboard window is opened, then unloads it immediately.
- Creates the Statistics & Settings window on demand and trims working set memory upon closing (`SetProcessWorkingSetSize`).

---

## ✨ Features

- **Windows 11 Collapsed Tablet Taskbar (`24 px`) Support** — detects the true visible collapsed bar from the monitor work area (`rcWork`), vertically aligns the readout with the native clock and Wi-Fi/battery icons, and adapts automatically to Windows 11 Light/Dark themes and Per-Monitor DPI v2 scaling.
- **Separate Profiles for Tablet & Laptop Modes** — remembers independent position, `1 px` X/Y fine-tune offsets, and font size for the `24 px` collapsed tablet taskbar and the `48 px` desktop taskbar, switching automatically when folding/unfolding a 2-in-1 device.
- **Touch & Click-Through (`WS_EX_TRANSPARENT`)** — enabled by default so bottom-edge swipe-up gestures on tablets are never blocked.
- **Battery Health & Hardware Metrics** — design vs. full-charged capacity (health % and wear %), cycle count, voltage (`V`), current (`A`), and estimated time remaining / time to full (no administrator privileges required).
- **Live Power History Mini-Graph** — real-time chart covering the last 15–37 minutes in a fixed-size ring buffer (zero heap allocations) with average, min, and max power stats.
- **4 Taskbar Display Formats:**
  - Signed (`-8.4 W` discharging / `+15.2 W` charging)
  - Watts only (`8.4 W`)
  - Watts + battery percentage (`-8.4 W  75%`)
  - Watts + estimated time (`-8.4 W · 3h20m`)
- **Smart Battery Alerts (with hysteresis):**
  - **80% charge alert** (helps extend battery lifespan)
  - **Sustained high-drain alert** (`>= 25 W` on battery for 30+ seconds)
  - **Low battery alert** (`<= 15%`)
- **Appearance Customization** — bold text, subtle 1 px drop shadow for legibility on translucent Mica/Acrylic taskbars, and 7 color themes.
- **Quick Windows 11 Power Mode Switcher** — toggle *Best Power Efficiency / Balanced / Best Performance* (native Modern Standby overlay schemes) right from the dashboard or system tray menu.
- **Auto-Hide Aware** — automatically hides behind fullscreen apps (videos, games) and when an auto-hide taskbar slides off-screen.

---

## 🚀 Installation & Usage

1. Download the standalone **`Watts.exe`** from [**Releases**](../../releases).
2. Run `Watts.exe` — live power draw/charging in watts appears immediately on your taskbar.
3. To open **Statistics & Settings**:
   - **Run `Watts.exe` a second time** while it is already running (ideal on tablets when tray icons are hidden), **or**
   - Left-click the green lightning icon in the system tray (right-click opens the quick context menu).

---

## 🛠️ Building from Source

Only the **Rust** compiler (`x86_64-pc-windows-gnu` or `x86_64-pc-windows-msvc`) is required — zero crates.io dependencies:

```powershell
cargo build --release
```

Or compile directly with `rustc`:

```powershell
rustc --edition=2021 --crate-type=bin -C opt-level=z -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols -o Watts.exe src/main.rs
```

---

## 📄 License

[MIT](LICENSE)
