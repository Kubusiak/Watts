//! Zero-bloat raw Win32 FFI bindings and safe helpers for Watts.
//! Links exclusively against built-in Windows core DLLs.

#![allow(non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type BOOL = i32;
pub type BYTE = u8;
pub type WORD = u16;
pub type DWORD = u32;
pub type LONG = i32;
pub type UINT = u32;
pub type INT = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type HRESULT = i32;
pub type COLORREF = u32;
pub type ATOM = u16;

pub type HANDLE = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HFONT = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HPEN = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HMENU = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type HKEY = *mut c_void;
pub type HPOWERNOTIFY = *mut c_void;
pub type HWINEVENTHOOK = *mut c_void;
pub type HDEVINFO = *mut c_void;

pub const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;

/* Window & Extended Styles */
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_OVERLAPPED: DWORD = 0x0000_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;

pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

pub const CS_DBLCLKS: UINT = 0x0008;
pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_VREDRAW: UINT = 0x0001;

/* Control Styles */
pub const BS_PUSHBUTTON: DWORD = 0x0000_0000;
pub const BS_DEFPUSHBUTTON: DWORD = 0x0000_0001;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const BS_GROUPBOX: DWORD = 0x0000_0007;
pub const SS_LEFT: DWORD = 0x0000_0000;
pub const SS_CENTER: DWORD = 0x0000_0001;
pub const SS_NOPREFIX: DWORD = 0x0000_0080;
pub const SS_CENTERIMAGE: DWORD = 0x0000_0200;
pub const CBS_DROPDOWNLIST: DWORD = 0x0003;

/* Window Messages */
pub const WM_NULL: UINT = 0x0000;
pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETTINGCHANGE: UINT = 0x001A;
pub const WM_MOUSEACTIVATE: UINT = 0x0021;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_DISPLAYCHANGE: UINT = 0x007E;
pub const WM_CONTEXTMENU: UINT = 0x007B;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_POWERBROADCAST: UINT = 0x0218;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_APP: UINT = 0x8000;

pub const MA_NOACTIVATE: LRESULT = 3;
pub const IDCANCEL: WORD = 2;

/* Notifications */
pub const BN_CLICKED: WORD = 0;
pub const CBN_SELCHANGE: WORD = 1;
pub const CB_ADDSTRING: UINT = 0x0143;
pub const CB_SETCURSEL: UINT = 0x014E;
pub const CB_GETCURSEL: UINT = 0x0147;
pub const BST_UNCHECKED: UINT = 0;
pub const BST_CHECKED: UINT = 1;

/* SWP & ShowWindow */
pub const SW_HIDE: INT = 0;
pub const SW_SHOW: INT = 5;
pub const SW_RESTORE: INT = 9;
pub const HWND_TOPMOST: HWND = (-1isize) as HWND;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const SWP_FRAMECHANGED: UINT = 0x0020;
pub const SWP_SHOWWINDOW: UINT = 0x0040;
pub const GW_HWNDNEXT: UINT = 2;
pub const GWL_EXSTYLE: INT = -20;

/* GDI */
pub const TRANSPARENT: INT = 1;
pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;
pub const AC_SRC_OVER: BYTE = 0;
pub const AC_SRC_ALPHA: BYTE = 1;
pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const DEFAULT_CHARSET: BYTE = 1;
pub const OUT_TT_PRECIS: BYTE = 4;
pub const ANTIALIASED_QUALITY: BYTE = 4;
pub const CLEARTYPE_QUALITY: BYTE = 5;
pub const VARIABLE_PITCH: BYTE = 2;
pub const FF_SWISS: BYTE = 2 << 4;
pub const FW_NORMAL: LONG = 400;
pub const FW_SEMIBOLD: LONG = 600;
pub const FW_BOLD: LONG = 700;
pub const DT_LEFT: UINT = 0x0000;
pub const DT_CENTER: UINT = 0x0001;
pub const DT_RIGHT: UINT = 0x0002;
pub const DT_VCENTER: UINT = 0x0004;
pub const DT_SINGLELINE: UINT = 0x0020;
pub const DT_CALCRECT: UINT = 0x0400;
pub const DT_NOPREFIX: UINT = 0x0800;
pub const PS_SOLID: INT = 0;
pub const PS_DOT: INT = 2;
pub const LOGPIXELSX: INT = 88;
pub const COLOR_BTNFACE: INT = 15;

/* Menu */
pub const MF_STRING: UINT = 0x0000;
pub const MF_GRAYED: UINT = 0x0001;
pub const MF_CHECKED: UINT = 0x0008;
pub const MF_POPUP: UINT = 0x0010;
pub const MF_SEPARATOR: UINT = 0x0800;
pub const TPM_LEFTALIGN: UINT = 0x0000;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;

/* Tray Icon */
pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_MODIFY: DWORD = 0x0000_0001;
pub const NIM_DELETE: DWORD = 0x0000_0002;
pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;
pub const NIF_INFO: UINT = 0x0000_0010;
pub const NIIF_INFO: DWORD = 0x0000_0001;
pub const NIIF_WARNING: DWORD = 0x0000_0002;
pub const NIIF_NOSOUND: DWORD = 0x0000_0010;

/* Power & System */
pub const PBT_APMSUSPEND: WPARAM = 0x0004;
pub const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
pub const PBT_APMPOWERSTATUSCHANGE: WPARAM = 0x000A;
pub const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;
pub const PBT_POWERSETTINGCHANGE: WPARAM = 0x8013;
pub const DEVICE_NOTIFY_WINDOW_HANDLE: DWORD = 0;
pub const TIMERV_DEFAULT_COALESCING: DWORD = 0;

pub const SPI_GETWORKAREA: UINT = 0x0030;
pub const SPI_SETWORKAREA: WPARAM = 0x002F;
pub const MONITOR_DEFAULTTONULL: DWORD = 0;
pub const MONITOR_DEFAULTTOPRIMARY: DWORD = 1;
pub const SM_CXICON: INT = 11;
pub const SM_CYICON: INT = 12;
pub const SM_CXSMICON: INT = 49;
pub const SM_CYSMICON: INT = 50;
pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTCOLOR: UINT = 0;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_SIZEWE: *const u16 = 32644 as *const u16;
pub const IDI_APPLICATION: *const u16 = 32512 as *const u16;

/* WinEvent */
pub const EVENT_SYSTEM_FOREGROUND: DWORD = 0x0003;
pub const EVENT_OBJECT_LOCATIONCHANGE: DWORD = 0x800B;
pub const OBJID_WINDOW: LONG = 0;
pub const WINEVENT_OUTOFCONTEXT: DWORD = 0x0000;
pub const WINEVENT_SKIPOWNPROCESS: DWORD = 0x0002;

/* Registry */
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_READ: DWORD = 0x0002_0019;
pub const KEY_WRITE: DWORD = 0x0002_0006;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;
pub const ERROR_SUCCESS: LONG = 0;
pub const ERROR_ALREADY_EXISTS: DWORD = 183;

/* Battery SetupAPI & IOCTL */
pub const DIGCF_PRESENT: DWORD = 0x0000_0002;
pub const DIGCF_DEVICEINTERFACE: DWORD = 0x0000_0010;
pub const GENERIC_READ: DWORD = 0x8000_0000;
pub const GENERIC_WRITE: DWORD = 0x4000_0000;
pub const FILE_SHARE_READ: DWORD = 0x0000_0001;
pub const FILE_SHARE_WRITE: DWORD = 0x0000_0002;
pub const OPEN_EXISTING: DWORD = 3;
pub const FILE_ATTRIBUTE_NORMAL: DWORD = 0x0000_0080;

pub const IOCTL_BATTERY_QUERY_TAG: DWORD = 0x0029_4040;
pub const IOCTL_BATTERY_QUERY_INFORMATION: DWORD = 0x0029_4044;
pub const IOCTL_BATTERY_QUERY_STATUS: DWORD = 0x0029_404C;

#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}
#[inline]
pub const fn get_r(c: COLORREF) -> u8 { (c & 0xFF) as u8 }
#[inline]
pub const fn get_g(c: COLORREF) -> u8 { ((c >> 8) & 0xFF) as u8 }
#[inline]
pub const fn get_b(c: COLORREF) -> u8 { ((c >> 16) & 0xFF) as u8 }

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [BYTE; 32],
}

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;
pub type WINEVENTPROC = unsafe extern "system" fn(HWINEVENTHOOK, DWORD, HWND, LONG, LONG, DWORD, DWORD);

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: INT,
    pub cbWndExtra: INT,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct LOGFONTW {
    pub lfHeight: LONG,
    pub lfWidth: LONG,
    pub lfEscapement: LONG,
    pub lfOrientation: LONG,
    pub lfWeight: LONG,
    pub lfItalic: BYTE,
    pub lfUnderline: BYTE,
    pub lfStrikeOut: BYTE,
    pub lfCharSet: BYTE,
    pub lfOutPrecision: BYTE,
    pub lfClipPrecision: BYTE,
    pub lfQuality: BYTE,
    pub lfPitchAndFamily: BYTE,
    pub lfFaceName: [u16; 32],
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: LONG,
    pub biHeight: LONG,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: LONG,
    pub biYPelsPerMeter: LONG,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [DWORD; 1],
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub BlendOp: BYTE,
    pub BlendFlags: BYTE,
    pub SourceConstantAlpha: BYTE,
    pub AlphaFormat: BYTE,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: UINT,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

#[repr(C)]
pub struct POWERBROADCAST_SETTING {
    pub PowerSetting: GUID,
    pub DataLength: DWORD,
    pub Data: [BYTE; 1],
}

#[repr(C)]
#[derive(Default)]
pub struct SYSTEM_BATTERY_STATE {
    pub AcOnLine: u8,
    pub BatteryPresent: u8,
    pub Charging: u8,
    pub Discharging: u8,
    pub Spare1: [u8; 3],
    pub Tag: u8,
    pub MaxCapacity: DWORD,
    pub RemainingCapacity: DWORD,
    pub Rate: LONG,
    pub EstimatedTime: DWORD,
    pub DefaultAlert1: DWORD,
    pub DefaultAlert2: DWORD,
}

#[repr(C)]
pub struct SP_DEVICE_INTERFACE_DATA {
    pub cbSize: DWORD,
    pub InterfaceClassGuid: GUID,
    pub Flags: DWORD,
    pub Reserved: usize,
}

#[repr(C)]
pub struct BATTERY_QUERY_INFORMATION {
    pub BatteryTag: DWORD,
    pub InformationLevel: DWORD,
    pub AtRate: LONG,
}

#[repr(C)]
#[derive(Default)]
pub struct BATTERY_INFORMATION {
    pub Capabilities: DWORD,
    pub Technology: BYTE,
    pub Reserved: [BYTE; 3],
    pub Chemistry: [BYTE; 4],
    pub DesignedCapacity: DWORD,
    pub FullChargedCapacity: DWORD,
    pub DefaultAlert1: DWORD,
    pub DefaultAlert2: DWORD,
    pub CriticalBias: DWORD,
    pub CycleCount: DWORD,
}

#[repr(C)]
#[derive(Default)]
pub struct BATTERY_WAIT_STATUS {
    pub BatteryTag: DWORD,
    pub Timeout: DWORD,
    pub PowerState: DWORD,
    pub LowCapacity: DWORD,
    pub HighCapacity: DWORD,
}

#[repr(C)]
#[derive(Default)]
pub struct BATTERY_STATUS {
    pub PowerState: DWORD,
    pub Capacity: DWORD,
    pub Voltage: DWORD,
    pub Rate: LONG,
}

/* Dynamic function pointer types */
pub type PFN_SetCoalescableTimer = unsafe extern "system" fn(HWND, usize, UINT, *const c_void, DWORD) -> usize;
pub type PFN_GetDpiForWindow = unsafe extern "system" fn(HWND) -> UINT;
pub type PFN_SetProcessDpiAwarenessContext = unsafe extern "system" fn(HANDLE) -> BOOL;
pub type PFN_RegisterPowerSettingNotification = unsafe extern "system" fn(HANDLE, *const GUID, DWORD) -> HPOWERNOTIFY;
pub type PFN_UnregisterPowerSettingNotification = unsafe extern "system" fn(HPOWERNOTIFY) -> BOOL;
pub type PFN_SHQueryUserNotificationState = unsafe extern "system" fn(*mut INT) -> HRESULT;
pub type PFN_PowerGetActualOverlayScheme = unsafe extern "system" fn(*mut GUID) -> DWORD;
pub type PFN_PowerSetActiveOverlayScheme = unsafe extern "system" fn(*const GUID) -> DWORD;
pub type PFN_CallNtPowerInformation = unsafe extern "system" fn(INT, *const c_void, DWORD, *mut c_void, DWORD) -> LONG;
pub type PFN_PowerSetActiveScheme = unsafe extern "system" fn(HKEY, *const GUID) -> DWORD;

pub type PFN_SetupDiGetClassDevsW = unsafe extern "system" fn(*const GUID, *const u16, HWND, DWORD) -> HDEVINFO;
pub type PFN_SetupDiEnumDeviceInterfaces = unsafe extern "system" fn(HDEVINFO, *const c_void, *const GUID, DWORD, *mut SP_DEVICE_INTERFACE_DATA) -> BOOL;
pub type PFN_SetupDiGetDeviceInterfaceDetailW = unsafe extern "system" fn(HDEVINFO, *mut SP_DEVICE_INTERFACE_DATA, *mut c_void, DWORD, *mut DWORD, *mut c_void) -> BOOL;
pub type PFN_SetupDiDestroyDeviceInfoList = unsafe extern "system" fn(HDEVINFO) -> BOOL;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
    pub fn FreeLibrary(hLibModule: HMODULE) -> BOOL;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *const c_void;
    pub fn GetModuleFileNameW(hModule: HMODULE, lpFilename: *mut u16, nSize: DWORD) -> DWORD;
    pub fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> DWORD;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn SetProcessWorkingSetSize(hProcess: HANDLE, dwMinimumWorkingSetSize: usize, dwMaximumWorkingSetSize: usize) -> BOOL;
    pub fn GetTickCount64() -> u64;
    pub fn MulDiv(nNumber: INT, nNumerator: INT, nDenominator: INT) -> INT;
    pub fn CreateFileW(lpFileName: *const u16, dwDesiredAccess: DWORD, dwShareMode: DWORD, lpSecurityAttributes: *const c_void, dwCreationDisposition: DWORD, dwFlagsAndAttributes: DWORD, hTemplateFile: HANDLE) -> HANDLE;
    pub fn DeviceIoControl(hDevice: HANDLE, dwIoControlCode: DWORD, lpInBuffer: *const c_void, nInBufferSize: DWORD, lpOutBuffer: *mut c_void, nOutBufferSize: DWORD, lpBytesReturned: *mut DWORD, lpOverlapped: *mut c_void) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(dwExStyle: DWORD, lpClassName: *const u16, lpWindowName: *const u16, dwStyle: DWORD, x: INT, y: INT, nWidth: INT, nHeight: INT, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: *mut c_void) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn IsDialogMessageW(hDlg: HWND, lpMsg: *mut MSG) -> BOOL;
    pub fn PostQuitMessage(nExitCode: INT);
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SendDlgItemMessageW(hDlg: HWND, nIDDlgItem: INT, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SetDlgItemTextW(hDlg: HWND, nIDDlgItem: INT, lpString: *const u16) -> BOOL;
    pub fn CheckDlgButton(hDlg: HWND, nIDButton: INT, uCheck: UINT) -> BOOL;
    pub fn IsDlgButtonChecked(hDlg: HWND, nIDButton: INT) -> UINT;
    pub fn GetDlgItem(hDlg: HWND, nIDDlgItem: INT) -> HWND;
    pub fn RegisterWindowMessageW(lpString: *const u16) -> UINT;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn FindWindowExW(hWndParent: HWND, hWndChildAfter: HWND, lpszClass: *const u16, lpszWindow: *const u16) -> HWND;
    pub fn GetParent(hWnd: HWND) -> HWND;
    pub fn IsWindow(hWnd: HWND) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: INT) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetWindow(hWnd: HWND, uCmd: UINT) -> HWND;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn AdjustWindowRectEx(lpRect: *mut RECT, dwStyle: DWORD, bMenu: BOOL, dwExStyle: DWORD) -> BOOL;
    pub fn SetWindowPos(hWnd: HWND, hWndInsertAfter: HWND, X: INT, Y: INT, cx: INT, cy: INT, uFlags: UINT) -> BOOL;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> isize;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: isize) -> isize;
    pub fn GetClassNameW(hWnd: HWND, lpClassName: *mut u16, nMaxCount: INT) -> INT;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut DWORD) -> DWORD;
    pub fn MonitorFromWindow(hwnd: HWND, dwFlags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn SystemParametersInfoW(uiAction: UINT, uiParam: UINT, pvParam: *mut c_void, fWinIni: UINT) -> BOOL;
    pub fn GetSystemMetrics(nIndex: INT) -> INT;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> INT;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn UpdateLayeredWindow(hWnd: HWND, hdcDst: HDC, pptDst: *const POINT, psize: *const SIZE, hdcSrc: HDC, pptSrc: *const POINT, crKey: COLORREF, pblend: *const BLENDFUNCTION, dwFlags: DWORD) -> BOOL;
    pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: INT, lprc: *mut RECT, format: UINT) -> INT;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> INT;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn LoadImageW(hInst: HINSTANCE, name: *const u16, typ: UINT, cx: INT, cy: INT, fuLoad: UINT) -> HANDLE;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn SetMenuDefaultItem(hMenu: HMENU, uItem: UINT, fByPos: UINT) -> BOOL;
    pub fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: INT, y: INT, nReserved: INT, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    pub fn SetWinEventHook(eventMin: DWORD, eventMax: DWORD, hmodWinEventProc: HMODULE, pfnWinEventProc: WINEVENTPROC, idProcess: DWORD, idThread: DWORD, dwFlags: DWORD) -> HWINEVENTHOOK;
    pub fn UnhookWinEvent(hWinEventHook: HWINEVENTHOOK) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut c_void, hSection: HANDLE, offset: DWORD) -> HBITMAP;
    pub fn CreateFontIndirectW(lplf: *const LOGFONTW) -> HFONT;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn CreatePen(iStyle: INT, cWidth: INT, color: COLORREF) -> HPEN;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn SetBkMode(hdc: HDC, mode: INT) -> INT;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn MoveToEx(hdc: HDC, x: INT, y: INT, lppt: *mut POINT) -> BOOL;
    pub fn LineTo(hdc: HDC, x: INT, y: INT) -> BOOL;
    pub fn Polygon(hdc: HDC, apt: *const POINT, cpt: INT) -> BOOL;
    pub fn GdiFlush() -> BOOL;
    pub fn GetDeviceCaps(hdc: HDC, index: INT) -> INT;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *mut NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: *const u16, ulOptions: DWORD, samDesired: DWORD, phkResult: *mut HKEY) -> LONG;
    pub fn RegCreateKeyExW(hKey: HKEY, lpSubKey: *const u16, Reserved: DWORD, lpClass: *const u16, dwOptions: DWORD, samDesired: DWORD, lpSecurityAttributes: *const c_void, phkResult: *mut HKEY, lpdwDisposition: *mut DWORD) -> LONG;
    pub fn RegQueryValueExW(hKey: HKEY, lpValueName: *const u16, lpReserved: *mut DWORD, lpType: *mut DWORD, lpData: *mut BYTE, lpcbData: *mut DWORD) -> LONG;
    pub fn RegSetValueExW(hKey: HKEY, lpValueName: *const u16, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD) -> LONG;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> LONG;
    pub fn RegCloseKey(hKey: HKEY) -> LONG;
}

/// Converts a Rust `&str` into a NUL-terminated UTF-16 Vec.
pub fn to_wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

/// Copies a Rust `&str` into a fixed-size UTF-16 buffer with guaranteed NUL terminator.
pub fn copy_wide_into<const N: usize>(dst: &mut [u16; N], s: &str) {
    dst.fill(0);
    for (i, unit) in s.encode_utf16().take(N.saturating_sub(1)).enumerate() {
        dst[i] = unit;
    }
}

/// Dynamically resolved optional Windows 10/11 APIs.
pub struct DynApis {
    pub set_coalescable_timer: Option<PFN_SetCoalescableTimer>,
    pub get_dpi_for_window: Option<PFN_GetDpiForWindow>,
    pub register_power_setting: Option<PFN_RegisterPowerSettingNotification>,
    pub unregister_power_setting: Option<PFN_UnregisterPowerSettingNotification>,
    pub query_user_notification_state: Option<PFN_SHQueryUserNotificationState>,
    pub power_get_overlay: Option<PFN_PowerGetActualOverlayScheme>,
    pub power_set_overlay: Option<PFN_PowerSetActiveOverlayScheme>,
    pub call_nt_power_info: Option<PFN_CallNtPowerInformation>,
    pub power_set_active_scheme: Option<PFN_PowerSetActiveScheme>,
}

impl DynApis {
    pub unsafe fn load() -> Self {
        let user32 = GetModuleHandleW(to_wide("user32.dll").as_ptr());
        let shell32 = GetModuleHandleW(to_wide("shell32.dll").as_ptr());
        let powrprof = LoadLibraryW(to_wide("powrprof.dll").as_ptr());

        if !user32.is_null() {
            let p = GetProcAddress(user32, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !p.is_null() {
                let f: PFN_SetProcessDpiAwarenessContext = std::mem::transmute(p);
                f((-4isize) as HANDLE); // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
            }
        }

        macro_rules! load_fn {
            ($mod:expr, $name:expr, $ty:ty) => {{
                if $mod.is_null() {
                    None
                } else {
                    let p = GetProcAddress($mod, $name.as_ptr());
                    if p.is_null() { None } else { Some(std::mem::transmute::<_, $ty>(p)) }
                }
            }};
        }

        Self {
            set_coalescable_timer: load_fn!(user32, b"SetCoalescableTimer\0", PFN_SetCoalescableTimer),
            get_dpi_for_window: load_fn!(user32, b"GetDpiForWindow\0", PFN_GetDpiForWindow),
            register_power_setting: load_fn!(user32, b"RegisterPowerSettingNotification\0", PFN_RegisterPowerSettingNotification),
            unregister_power_setting: load_fn!(user32, b"UnregisterPowerSettingNotification\0", PFN_UnregisterPowerSettingNotification),
            query_user_notification_state: load_fn!(shell32, b"SHQueryUserNotificationState\0", PFN_SHQueryUserNotificationState),
            power_get_overlay: load_fn!(powrprof, b"PowerGetActualOverlayScheme\0", PFN_PowerGetActualOverlayScheme),
            power_set_overlay: load_fn!(powrprof, b"PowerSetActiveOverlayScheme\0", PFN_PowerSetActiveOverlayScheme),
            call_nt_power_info: load_fn!(powrprof, b"CallNtPowerInformation\0", PFN_CallNtPowerInformation),
            power_set_active_scheme: load_fn!(powrprof, b"PowerSetActiveScheme\0", PFN_PowerSetActiveScheme),
        }
    }

    pub unsafe fn effective_dpi(&self, ref_hwnd: HWND) -> u32 {
        if let Some(f) = self.get_dpi_for_window {
            if !ref_hwnd.is_null() {
                let d = f(ref_hwnd);
                if (72..=480).contains(&d) {
                    return d;
                }
            }
        }
        let hdc = GetDC(std::ptr::null_mut());
        let d = if !hdc.is_null() {
            let px = GetDeviceCaps(hdc, LOGPIXELSX) as u32;
            ReleaseDC(std::ptr::null_mut(), hdc);
            px
        } else {
            96
        };
        if d >= 72 { d } else { 96 }
    }
}
