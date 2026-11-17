use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use tiny_skia::Pixmap;
use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, ScreenToClient,
    SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, BI_RGB,
    DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, RegisterHotKey, ReleaseCapture, SetFocus, TrackMouseEvent, UnregisterHotKey,
    MOD_CONTROL, MOD_NOREPEAT, TME_LEAVE, TRACKMOUSEEVENT, VK_CONTROL, VK_DELETE, VK_END, VK_HOME,
    VK_LEFT, VK_RIGHT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::layout::{Button, Hit, Layout};
use crate::renderer::{self, Frame, Renderer};
use crate::settings::{self, Settings, MAX_FONT_SIZE, MAX_OPACITY, MIN_FONT_SIZE};

const CLASS_NAME: &str = "KikeTaggerOverlay";
const MUTEX_NAME: &str = "Local\\KikeTagger";
const WM_MOUSELEAVE: u32 = 0x02A3;
const MK_CONTROL: usize = 0x0008;
const WHEEL_DELTA: i16 = 120;
const TIMER_ID: usize = 1;
const TICK_INTERVAL_MS: u32 = 80;
const BLINK_INTERVAL: Duration = Duration::from_millis(500);
const TOPMOST_REFRESH: Duration = Duration::from_secs(2);
const CF_UNICODETEXT: u32 = 13;
const MAX_TEXT_CHARS: usize = 60;

/// Shortcuts are registered only while the cursor is over the label, so Ctrl+S and
/// Ctrl+X keep meaning "Save" and "Cut" in every other app.
/// Ctrl+S brings the menu back from compact mode.
const EXPAND_HOTKEY_ID: i32 = 1;
const EXPAND_HOTKEY_KEY: u32 = b'S' as u32;
/// Ctrl+X closes Tagger.
const CLOSE_HOTKEY_ID: i32 = 2;
const CLOSE_HOTKEY_KEY: u32 = b'X' as u32;

/// The opacity button steps down by this much and wraps from 0 back to 100.
const OPACITY_BUTTON_STEP: u8 = 25;
/// One mouse-wheel notch changes opacity by this much.
const OPACITY_WHEEL_STEP: u8 = 10;
/// The size button cycles through these font sizes.
const FONT_SIZE_STEPS: [u8; 5] = [16, 20, 24, 32, 40];
/// One Ctrl+wheel notch changes the font size by this much.
const FONT_SIZE_WHEEL_STEP: u8 = 2;

pub fn claim_single_instance() -> bool {
    unsafe {
        CreateMutexW(null(), 1, wide(MUTEX_NAME).as_ptr());
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

pub fn close_running_instance() {
    unsafe {
        let window = FindWindowW(wide(CLASS_NAME).as_ptr(), null());
        if !window.is_null() {
            PostMessageW(window, WM_CLOSE, 0, 0);
        }
    }
}

pub fn run() {
    let mut settings = settings::load();
    let Some(renderer) = Renderer::load(&settings.font) else { return };
    settings.font = renderer.font_name().to_string();

    unsafe {
        SetProcessDPIAware();
        let scale = GetDpiForSystem() as f32 / 96.0;
        let layout = layout_for(&renderer, &settings, false, scale);

        let (x, y) = match (settings.x, settings.y) {
            (Some(sx), Some(sy)) => (sx, sy),
            _ => default_position(&layout),
        };

        let surface = Surface::new(layout.width, layout.height);
        let app = Box::into_raw(Box::new(App::new(scale, layout, renderer, surface, settings)));

        let instance = GetModuleHandleW(null());
        let class_name = wide(CLASS_NAME);
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class_name.as_ptr(),
            ..zeroed()
        };
        RegisterClassExW(&class);

        let window = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            wide("Tagger").as_ptr(),
            WS_POPUP,
            x,
            y,
            (*app).layout.width,
            (*app).layout.height,
            null_mut(),
            null_mut(),
            instance,
            app as *const c_void,
        );

        if !window.is_null() {
            (*app).window = window;
            ShowWindow(window, SW_SHOWNOACTIVATE);
            (*app).render();
            SetTimer(window, TIMER_ID, TICK_INTERVAL_MS, None);

            let mut message: MSG = zeroed();
            while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        drop(Box::from_raw(app));
    }
}

/// The layout depends on the text actually shown, so the window can fit it.
fn layout_for(renderer: &Renderer, settings: &Settings, is_editing: bool, scale: f32) -> Layout {
    let font_size = settings.font_size as f32;
    let shown = renderer::shown_text(&settings.text, is_editing);
    let text_width = renderer.text_width(shown, font_size * scale);
    Layout::new(scale, settings.compact, font_size, text_width)
}

struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    bytes: *mut u8,
    width: i32,
    height: i32,
}

impl Surface {
    fn new(width: i32, height: i32) -> Self {
        unsafe {
            let screen_dc = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen_dc);
            ReleaseDC(null_mut(), screen_dc);

            let header = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..zeroed()
            };
            let info = BITMAPINFO {
                bmiHeader: header,
                ..zeroed()
            };

            let mut bits: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            SelectObject(dc, bitmap);

            Surface {
                dc,
                bitmap,
                bytes: bits as *mut u8,
                width,
                height,
            }
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

struct App {
    scale: f32,
    layout: Layout,
    renderer: Renderer,
    surface: Surface,
    window: HWND,
    settings: Settings,
    original_text: String,
    is_editing: bool,
    cursor_pos: usize,
    cursor_visible: bool,
    last_blink: Instant,
    last_topmost_check: Instant,
    picker_open: bool,
    hover: Option<Hit>,
    inside: bool,
    expand_hotkey_registered: bool,
    close_hotkey_registered: bool,
}

impl App {
    fn new(scale: f32, layout: Layout, renderer: Renderer, surface: Surface, settings: Settings) -> Self {
        let cursor_pos = settings.text.chars().count();
        App {
            scale,
            layout,
            renderer,
            surface,
            window: null_mut(),
            settings,
            original_text: String::new(),
            is_editing: false,
            cursor_pos,
            cursor_visible: false,
            last_blink: Instant::now(),
            last_topmost_check: Instant::now(),
            picker_open: false,
            hover: None,
            inside: false,
            expand_hotkey_registered: false,
            close_hotkey_registered: false,
        }
    }

    fn render(&mut self) {
        let frame = Frame {
            text: &self.settings.text,
            is_editing: self.is_editing,
            cursor_pos: self.cursor_pos,
            cursor_visible: self.cursor_visible,
            hover: self.hover,
            inside: self.inside,
            picker_open: self.picker_open,
            scheme: self.settings.scheme,
            opacity: self.settings.opacity,
        };

        let pixmap = self.renderer.draw(&self.layout, &frame);
        self.present(&pixmap);
    }

    /// Recomputes the layout (text, font, size or mode changed), resizes the window
    /// around its horizontal center if needed, and redraws.
    fn refresh(&mut self) {
        let layout = layout_for(&self.renderer, &self.settings, self.is_editing, self.scale);

        if layout.width != self.surface.width || layout.height != self.surface.height {
            self.surface = Surface::new(layout.width, layout.height);
            unsafe {
                let mut rect = zeroed();
                GetWindowRect(self.window, &mut rect);
                let center_x = (rect.left + rect.right) / 2;
                let left = center_x - layout.width / 2;
                SetWindowPos(
                    self.window,
                    null_mut(),
                    left,
                    rect.top,
                    layout.width,
                    layout.height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                self.settings.x = Some(left);
                self.settings.y = Some(rect.top);
            }
        }

        self.layout = layout;
        self.render();
    }

    fn present(&self, pixmap: &Pixmap) {
        if self.surface.bytes.is_null() {
            return;
        }

        let total_pixels = (self.surface.width * self.surface.height) as usize;
        let src = pixmap.data();
        let dst = unsafe { std::slice::from_raw_parts_mut(self.surface.bytes, total_pixels * 4) };

        for (chunk_src, chunk_dst) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
            // Convert RGBA to BGRA
            chunk_dst[0] = chunk_src[2];
            chunk_dst[1] = chunk_src[1];
            chunk_dst[2] = chunk_src[0];
            chunk_dst[3] = chunk_src[3];
        }

        unsafe {
            let mut rect = zeroed();
            GetWindowRect(self.window, &mut rect);
            let mut window_pos = POINT { x: rect.left, y: rect.top };
            let mut window_size = SIZE {
                cx: self.surface.width,
                cy: self.surface.height,
            };
            let mut src_point = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };

            UpdateLayeredWindow(
                self.window,
                null_mut(),
                &mut window_pos,
                &mut window_size,
                self.surface.dc,
                &mut src_point,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }

    // ---- Editing ----

    fn enter_edit_mode(&mut self) {
        self.is_editing = true;
        self.original_text = self.settings.text.clone();
        self.cursor_pos = self.settings.text.chars().count();
        self.show_cursor();
        unsafe {
            set_activatable(self.window, true);
            SetForegroundWindow(self.window);
            SetFocus(self.window);
        }
        self.refresh();
    }

    fn confirm_edit_mode(&mut self) {
        self.leave_edit_mode();
        settings::save(&self.settings);
        self.refresh();
    }

    fn cancel_edit_mode(&mut self) {
        self.settings.text = self.original_text.clone();
        self.leave_edit_mode();
        self.refresh();
    }

    fn leave_edit_mode(&mut self) {
        self.is_editing = false;
        self.cursor_visible = false;
        unsafe { set_activatable(self.window, false) };
    }

    /// Keeps the cursor solid right after an action instead of mid-blink.
    fn show_cursor(&mut self) {
        self.cursor_visible = true;
        self.last_blink = Instant::now();
    }

    /// Applies a change to the text and cursor, then resizes the label to fit.
    fn edit_text(&mut self, change: impl FnOnce(&mut Vec<char>, &mut usize)) {
        let mut chars: Vec<char> = self.settings.text.chars().collect();
        let mut cursor = self.cursor_pos.min(chars.len());
        change(&mut chars, &mut cursor);
        self.settings.text = chars.into_iter().collect();
        self.cursor_pos = cursor;
        self.show_cursor();
        self.refresh();
    }

    fn insert_text(&mut self, s: &str) {
        self.edit_text(|chars, cursor| {
            for ch in s.chars().filter(|c| !c.is_control()) {
                if chars.len() >= MAX_TEXT_CHARS {
                    break;
                }
                chars.insert(*cursor, ch);
                *cursor += 1;
            }
        });
    }

    fn move_cursor(&mut self, position: usize) {
        self.cursor_pos = position.min(self.settings.text.chars().count());
        self.show_cursor();
        self.render();
    }

    fn clear_text(&mut self) {
        self.settings.text.clear();
        self.cursor_pos = 0;
        if !self.is_editing {
            settings::save(&self.settings);
        }
        self.refresh();
    }

    // ---- Appearance ----

    fn next_font(&mut self) {
        self.renderer.next_font();
        self.settings.font = self.renderer.font_name().to_string();
        settings::save(&self.settings);
        self.refresh();
    }

    fn set_font_size(&mut self, size: u8) {
        self.settings.font_size = size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
        settings::save(&self.settings);
        self.refresh();
    }

    fn next_font_size(&mut self) {
        let current = self.settings.font_size;
        let next = FONT_SIZE_STEPS.iter().copied().find(|step| *step > current).unwrap_or(FONT_SIZE_STEPS[0]);
        self.set_font_size(next);
    }

    fn set_opacity(&mut self, opacity: u8) {
        self.settings.opacity = opacity.min(MAX_OPACITY);
        settings::save(&self.settings);
        self.render();
    }

    /// 100 → 75 → 50 → 25 → 0 → 100.
    fn next_opacity(&mut self) {
        let current = self.settings.opacity;
        let next = if current == 0 {
            MAX_OPACITY
        } else {
            (current - 1) / OPACITY_BUTTON_STEP * OPACITY_BUTTON_STEP
        };
        self.set_opacity(next);
    }

    /// Wheel changes opacity; Ctrl+wheel changes the font size.
    fn on_wheel(&mut self, notches: i16, ctrl: bool) {
        let up = notches > 0;
        let steps = notches.unsigned_abs().min(u8::MAX as u16) as u8;
        if ctrl {
            let delta = FONT_SIZE_WHEEL_STEP.saturating_mul(steps);
            let size = self.settings.font_size;
            self.set_font_size(if up { size.saturating_add(delta) } else { size.saturating_sub(delta) });
        } else {
            let delta = OPACITY_WHEEL_STEP.saturating_mul(steps);
            let opacity = self.settings.opacity;
            self.set_opacity(if up { opacity.saturating_add(delta) } else { opacity.saturating_sub(delta) });
        }
    }

    // ---- Compact mode ----

    fn set_compact(&mut self, compact: bool) {
        if self.is_editing {
            self.confirm_edit_mode();
        }
        self.picker_open = false;
        self.hover = None;
        self.settings.compact = compact;
        // Collapsing happens with the cursor on the label, so Ctrl+S must work right away.
        self.sync_hotkeys();
        settings::save(&self.settings);
        self.refresh();
    }

    /// Registers the hover-only shortcuts that apply right now and releases the rest.
    fn sync_hotkeys(&mut self) {
        let window = self.window;
        let expand_wanted = self.inside && self.settings.compact;
        let close_wanted = self.inside;
        set_hotkey(window, &mut self.expand_hotkey_registered, expand_wanted, EXPAND_HOTKEY_ID, EXPAND_HOTKEY_KEY);
        set_hotkey(window, &mut self.close_hotkey_registered, close_wanted, CLOSE_HOTKEY_ID, CLOSE_HOTKEY_KEY);
    }

    // ---- Mouse ----

    fn on_mouse_enter(&mut self) {
        self.inside = true;
        let mut track = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: self.window,
            dwHoverTime: 0,
        };
        unsafe { TrackMouseEvent(&mut track) };
        self.sync_hotkeys();
        self.render();
    }

    fn on_mouse_leave(&mut self) {
        self.inside = false;
        self.hover = None;
        self.sync_hotkeys();
        self.render();
    }

    fn on_click(&mut self, hit: Option<Hit>) {
        match hit {
            Some(Hit::TextArea) if !self.is_editing => self.enter_edit_mode(),
            Some(Hit::TextArea) => {}
            Some(Hit::Button(Button::Edit)) if self.is_editing => self.confirm_edit_mode(),
            Some(Hit::Button(Button::Edit)) => self.enter_edit_mode(),
            Some(Hit::Button(Button::Clear)) => self.clear_text(),
            Some(Hit::Button(Button::Palette)) => {
                self.picker_open = !self.picker_open;
                self.render();
            }
            Some(Hit::Button(Button::Font)) => self.next_font(),
            Some(Hit::Button(Button::Opacity)) => self.next_opacity(),
            Some(Hit::Button(Button::Size)) => self.next_font_size(),
            Some(Hit::Button(Button::Collapse)) => self.set_compact(true),
            Some(Hit::Button(Button::Close)) => unsafe {
                PostMessageW(self.window, WM_CLOSE, 0, 0);
            },
            Some(Hit::Swatch(index)) => {
                self.settings.scheme = index;
                self.picker_open = false;
                settings::save(&self.settings);
                self.render();
            }
            None => unsafe {
                // Empty space: start a native window drag.
                ReleaseCapture();
                SendMessageW(self.window, WM_NCLBUTTONDOWN, HTCAPTION as WPARAM, 0);
            },
        }
    }

    /// Move cursor over draggable space, I-beam over editable text, hand over buttons.
    fn cursor_for_pointer(&self) -> *const u16 {
        let mut point = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut point);
            ScreenToClient(self.window, &mut point);
        }
        match self.layout.hit_at(point.x, point.y, self.picker_open) {
            None => IDC_SIZEALL,
            Some(Hit::TextArea) => IDC_IBEAM,
            Some(_) => IDC_HAND,
        }
    }

    fn on_timer(&mut self) {
        let now = Instant::now();

        if self.is_editing && now.duration_since(self.last_blink) >= BLINK_INTERVAL {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now;
            self.render();
        }

        // Other topmost windows can cover the label; reassert our place periodically.
        if now.duration_since(self.last_topmost_check) >= TOPMOST_REFRESH {
            self.last_topmost_check = now;
            unsafe {
                SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    /// Handles a key while editing. Returns false for keys left to the default handler.
    fn on_edit_key(&mut self, key: u16) -> bool {
        let ctrl = unsafe { (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0 };
        let len = self.settings.text.chars().count();

        match key {
            k if ctrl && k == b'V' as u16 => {
                if let Some(pasted) = unsafe { get_clipboard_text() } {
                    self.insert_text(&pasted);
                }
            }
            VK_LEFT => self.move_cursor(self.cursor_pos.saturating_sub(1)),
            VK_RIGHT => self.move_cursor(self.cursor_pos + 1),
            VK_HOME => self.move_cursor(0),
            VK_END => self.move_cursor(len),
            VK_DELETE => self.edit_text(|chars, cursor| {
                if *cursor < chars.len() {
                    chars.remove(*cursor);
                }
            }),
            _ => return false,
        }
        true
    }

    fn on_edit_char(&mut self, ch: char) {
        match ch {
            '\r' => self.confirm_edit_mode(),
            '\x1b' => self.cancel_edit_mode(),
            '\x08' => self.edit_text(|chars, cursor| {
                if *cursor > 0 {
                    *cursor -= 1;
                    chars.remove(*cursor);
                }
            }),
            c if !c.is_control() => self.insert_text(c.encode_utf8(&mut [0; 4])),
            _ => {}
        }
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create_struct = lparam as *const CREATESTRUCTW;
        let app = (*create_struct).lpCreateParams as *mut App;
        SetWindowLongPtrW(window, GWLP_USERDATA, app as isize);
        return DefWindowProcW(window, message, wparam, lparam);
    }

    let app_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut App;
    if app_ptr.is_null() {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let app = &mut *app_ptr;

    match message {
        WM_TIMER if wparam == TIMER_ID => app.on_timer(),

        WM_MOUSEMOVE => {
            if !app.inside {
                app.on_mouse_enter();
            }
            let (x, y) = mouse_position(lparam);
            let next_hover = app.layout.hit_at(x, y, app.picker_open);
            if app.hover != next_hover {
                app.hover = next_hover;
                app.render();
            }
        }

        WM_MOUSELEAVE => app.on_mouse_leave(),

        WM_LBUTTONDOWN => {
            let (x, y) = mouse_position(lparam);
            app.on_click(app.layout.hit_at(x, y, app.picker_open));
        }

        WM_MOUSEWHEEL => {
            let notches = ((wparam >> 16) & 0xFFFF) as i16 / WHEEL_DELTA;
            let ctrl = wparam & MK_CONTROL != 0;
            if notches != 0 {
                app.on_wheel(notches, ctrl);
            }
        }

        WM_SETCURSOR if (lparam & 0xFFFF) as u32 == HTCLIENT => {
            SetCursor(LoadCursorW(null_mut(), app.cursor_for_pointer()));
            return 1;
        }

        WM_HOTKEY if wparam == EXPAND_HOTKEY_ID as usize => {
            if app.settings.compact {
                app.set_compact(false);
            }
        }

        WM_HOTKEY if wparam == CLOSE_HOTKEY_ID as usize => {
            PostMessageW(window, WM_CLOSE, 0, 0);
        }

        WM_CHAR if app.is_editing => {
            app.on_edit_char(char::from_u32(wparam as u32).unwrap_or('\0'));
        }

        WM_KEYDOWN if app.is_editing => {
            if !app.on_edit_key(wparam as u16) {
                return DefWindowProcW(window, message, wparam, lparam);
            }
        }

        WM_KILLFOCUS => {
            if app.is_editing {
                app.confirm_edit_mode();
            }
        }

        // Fires once when a drag ends, so the position is written to disk once, not per pixel.
        WM_EXITSIZEMOVE => {
            let mut rect = zeroed();
            GetWindowRect(window, &mut rect);
            app.settings.x = Some(rect.left);
            app.settings.y = Some(rect.top);
            settings::save(&app.settings);
        }

        WM_DESTROY => {
            app.inside = false;
            app.sync_hotkeys();
            KillTimer(window, TIMER_ID);
            settings::save(&app.settings);
            PostQuitMessage(0);
        }

        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}

/// Registers or releases one Ctrl+<key> shortcut, keeping `registered` in sync.
fn set_hotkey(window: HWND, registered: &mut bool, wanted: bool, id: i32, key: u32) {
    if wanted == *registered {
        return;
    }
    unsafe {
        *registered = if wanted {
            RegisterHotKey(window, id, MOD_CONTROL | MOD_NOREPEAT, key) != 0
        } else {
            UnregisterHotKey(window, id);
            false
        };
    }
}

/// Mouse messages carry client coordinates packed in `lparam`.
fn mouse_position(lparam: LPARAM) -> (i32, i32) {
    ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32)
}

/// While editing, the window must be activatable to receive keystrokes.
/// Outside editing it stays non-activating so clicks never steal focus.
unsafe fn set_activatable(window: HWND, activatable: bool) {
    let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
    let no_activate = WS_EX_NOACTIVATE as isize;
    let next = if activatable { style & !no_activate } else { style | no_activate };
    SetWindowLongPtrW(window, GWL_EXSTYLE, next);
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn default_position(layout: &Layout) -> (i32, i32) {
    unsafe {
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let margin = (24.0 * layout.scale).round() as i32;
        (screen_w - layout.width - margin, margin + 40)
    }
}

unsafe fn get_clipboard_text() -> Option<String> {
    if OpenClipboard(null_mut()) == 0 {
        return None;
    }
    let handle = GetClipboardData(CF_UNICODETEXT);
    if handle.is_null() {
        CloseClipboard();
        return None;
    }
    let ptr = GlobalLock(handle as _) as *const u16;
    if ptr.is_null() {
        CloseClipboard();
        return None;
    }
    // Never read past the clipboard block, even if it lacks a terminating zero.
    let capacity = GlobalSize(handle as _) / size_of::<u16>();
    let mut len = 0;
    while len < capacity && *ptr.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    let text = String::from_utf16_lossy(slice);
    GlobalUnlock(handle as _);
    CloseClipboard();
    Some(text)
}
