//! Native Win32 + Direct3D11 + DirectComposition + Direct2D1 + DirectWrite settings window over `rf-glass`.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use rf_glass::{GlassState, LookParams};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, D2D1_UNIT_MODE_DIPS, D2D1CreateFactory,
    ID2D1Bitmap1, ID2D1DeviceContext, ID2D1Factory1, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT, DWRITE_READING_DIRECTION_RIGHT_TO_LEFT,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
};
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW,
    DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1,
};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_BACK, VK_CONTROL, VK_ESCAPE, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GWLP_USERDATA, GetClientRect, GetMessageW, GetWindowLongPtrW, IDC_ARROW, LoadCursorW,
    MINMAXINFO, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_SHOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOZORDER, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, TranslateMessage, WM_APP, WM_CHAR, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_SIZE, WM_TIMER,
    WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP, WS_OVERLAPPEDWINDOW,
};
use windows::core::{BOOL, Interface, PCWSTR, w};

use crate::config::Config;
use crate::daemon::SettingsHost;
use crate::domain::i18n::{UiLang, prayer_name, ui_strings};
use crate::ipc::look::{LookFile, read_look};
use crate::platform::geolocation::{self, GeoResult};
use crate::ui::model::{
    ClickOutcome, ControlId, FOOTER_H, HEADER_H, RectF, SettingsDraft, TextField,
    build_layout,
};
use crate::ui::theme::{BackdropMaterial, ColorRgba, UiTheme};

const TIMER_WATCH_ID: usize = 1;
const TIMER_WATCH_MS: u32 = 400;
const WM_APP_GEO_DONE: u32 = WM_APP + 1;
const CF_UNICODETEXT: u32 = 13;
const BASE_WIDTH: f32 = 520.0;
const BASE_HEIGHT: f32 = 660.0;
const MIN_WIDTH: f32 = 440.0;
const MIN_HEIGHT: f32 = 520.0;

#[derive(Default)]
pub struct Win32SettingsHost;

impl SettingsHost for Win32SettingsHost {
    fn open_settings(
        &mut self,
        config: &mut Config,
        look: Option<&LookFile>,
        look_path: Option<&Path>,
        cli_theme: Option<&str>,
        cli_lang: Option<&str>,
        on_save: &mut dyn FnMut(&Config),
    ) -> bool {
        match run_settings_window(config, look, look_path, cli_theme, cli_lang, on_save) {
            Some(updated) => {
                *config = updated;
                true
            }
            None => false,
        }
    }
}

pub fn init_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn d2d_color(c: ColorRgba) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a }
}

fn snap_px(v: f32, scale: f32) -> f32 {
    (v * scale).round() / scale
}

fn snap_hairline(v: f32, scale: f32) -> f32 {
    ((v * scale).round() + 0.5) / scale
}

fn snap_rect(r: RectF, scale: f32) -> RectF {
    let x1 = snap_px(r.x, scale);
    let y1 = snap_px(r.y, scale);
    let x2 = snap_px(r.x + r.w, scale);
    let y2 = snap_px(r.y + r.h, scale);
    RectF::new(x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
}

fn d2d_rect(r: RectF) -> D2D_RECT_F {
    D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }
}

fn rounded_rect(r: RectF, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT { rect: d2d_rect(r), radiusX: radius, radiusY: radius }
}

struct GfxState {
    d3d_device: ID3D11Device,
    dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    _visual: IDCompositionVisual,
    swap_chain: IDXGISwapChain1,
    d2d_ctx: ID2D1DeviceContext,
    dwrite: IDWriteFactory,
    fmt_title: IDWriteTextFormat,
    fmt_body: IDWriteTextFormat,
    fmt_small: IDWriteTextFormat,
    fmt_center: IDWriteTextFormat,
    fmt_trailing: IDWriteTextFormat,
    width_px: u32,
    height_px: u32,
    dpi: f32,
    font_key: (String, u32, bool),
}

impl GfxState {
    fn new(hwnd: HWND, width_px: u32, height_px: u32, dpi: f32, theme: &UiTheme, rtl: bool) -> Option<Self> {
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        let mut device: Option<ID3D11Device> = None;
        let created = unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                Default::default(),
                flags,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
        };
        if created.is_err() {
            let _ = unsafe {
                D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_WARP,
                    Default::default(),
                    flags,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    None,
                )
            };
        }
        let d3d_device = device?;
        let dxgi_device: IDXGIDevice = d3d_device.cast().ok()?;
        let adapter = unsafe { dxgi_device.GetAdapter() }.ok()?;
        let factory: IDXGIFactory2 = unsafe { adapter.GetParent() }.ok()?;

        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width_px.max(1),
            Height: height_px.max(1),
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        let swap_chain = unsafe { factory.CreateSwapChainForComposition(&dxgi_device, &desc, None) }.ok()?;

        let dcomp: IDCompositionDevice = unsafe { DCompositionCreateDevice(&dxgi_device) }.ok()?;
        // `topmost = true` keeps our Direct2D scene above `rf-glass` (which uses `topmost = false`).
        let target = unsafe { dcomp.CreateTargetForHwnd(hwnd, true) }.ok()?;
        let visual = unsafe { dcomp.CreateVisual() }.ok()?;
        unsafe {
            let _ = visual.SetContent(&swap_chain);
            let _ = target.SetRoot(&visual);
            let _ = dcomp.Commit();
        }

        let d2d_factory: ID2D1Factory1 = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }.ok()?;
        let d2d_device = unsafe { d2d_factory.CreateDevice(&dxgi_device) }.ok()?;
        let d2d_ctx = unsafe { d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE) }.ok()?;
        unsafe {
            d2d_ctx.SetUnitMode(D2D1_UNIT_MODE_DIPS);
            d2d_ctx.SetDpi(dpi, dpi);
            d2d_ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }

        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.ok()?;
        let (fmt_title, fmt_body, fmt_small, fmt_center, fmt_trailing) = create_formats(&dwrite, &theme.font_family, theme.text_scale, rtl)?;
        let font_key = (theme.font_family.clone(), (theme.text_scale * 100.0).round() as u32, rtl);

        let mut gfx = Self {
            d3d_device,
            dcomp,
            _target: target,
            _visual: visual,
            swap_chain,
            d2d_ctx,
            dwrite,
            fmt_title,
            fmt_body,
            fmt_small,
            fmt_center,
            fmt_trailing,
            width_px: width_px.max(1),
            height_px: height_px.max(1),
            dpi,
            font_key,
        };
        gfx.bind_target()?;
        Some(gfx)
    }

    fn scale(&self) -> f32 {
        (self.dpi / 96.0).max(1.0)
    }

    fn bind_target(&mut self) -> Option<()> {
        let surface: IDXGISurface = unsafe { self.swap_chain.GetBuffer(0) }.ok()?;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: self.dpi,
            dpiY: self.dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let bmp: ID2D1Bitmap1 = unsafe { self.d2d_ctx.CreateBitmapFromDxgiSurface(&surface, Some(&props)) }.ok()?;
        unsafe {
            self.d2d_ctx.SetTarget(&bmp);
            self.d2d_ctx.SetUnitMode(D2D1_UNIT_MODE_DIPS);
            self.d2d_ctx.SetDpi(self.dpi, self.dpi);
            self.d2d_ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        Some(())
    }

    fn resize(&mut self, width_px: u32, height_px: u32, dpi: f32) {
        let w = width_px.max(1);
        let h = height_px.max(1);
        let dpi_changed = (dpi - self.dpi).abs() > 0.1;
        let size_changed = w != self.width_px || h != self.height_px;
        if !size_changed && !dpi_changed {
            return;
        }
        self.dpi = dpi;
        if size_changed {
            self.width_px = w;
            self.height_px = h;
            unsafe {
                self.d2d_ctx.SetTarget(None);
                let _ = self.swap_chain.ResizeBuffers(2, w, h, DXGI_FORMAT_B8G8R8A8_UNORM, Default::default());
            }
        } else {
            unsafe {
                self.d2d_ctx.SetTarget(None);
            }
        }
        let _ = self.bind_target();
        let _ = &self.d3d_device;
    }

    fn ensure_formats(&mut self, theme: &UiTheme, rtl: bool) {
        let key = (theme.font_family.clone(), (theme.text_scale * 100.0).round() as u32, rtl);
        if self.font_key == key {
            return;
        }
        if let Some((t, b, s, c, tr)) = create_formats(&self.dwrite, &theme.font_family, theme.text_scale, rtl) {
            self.fmt_title = t;
            self.fmt_body = b;
            self.fmt_small = s;
            self.fmt_center = c;
            self.fmt_trailing = tr;
            self.font_key = key;
        }
    }

    fn logical_size(&self) -> (f32, f32) {
        let scale = self.scale();
        (self.width_px as f32 / scale, self.height_px as f32 / scale)
    }

    fn draw_text(&self, text: &str, rect: RectF, fmt: &IDWriteTextFormat, brush: &ID2D1SolidColorBrush) {
        let wide: Vec<u16> = OsStr::new(text).encode_wide().collect();
        if wide.is_empty() {
            return;
        }
        let snapped = snap_rect(rect, self.scale());
        unsafe {
            self.d2d_ctx.DrawText(
                &wide,
                fmt,
                &d2d_rect(snapped),
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                Default::default(),
            );
        }
    }

    fn fill_rounded(&self, rect: RectF, radius: f32, brush: &ID2D1SolidColorBrush) {
        let snapped = snap_rect(rect, self.scale());
        unsafe {
            self.d2d_ctx.FillRoundedRectangle(&rounded_rect(snapped, radius), brush);
        }
    }

    fn stroke_rounded(&self, rect: RectF, radius: f32, brush: &ID2D1SolidColorBrush, width: f32) {
        let scale = self.scale();
        let half = 0.5 / scale;
        let s = snap_rect(rect, scale);
        let inset = RectF::new(s.x + half, s.y + half, (s.w - 2.0 * half).max(0.0), (s.h - 2.0 * half).max(0.0));
        unsafe {
            self.d2d_ctx.DrawRoundedRectangle(&rounded_rect(inset, radius), brush, width, None);
        }
    }
}

fn create_formats(
    dwrite: &IDWriteFactory,
    font_family: &str,
    scale: f32,
    rtl: bool,
) -> Option<(IDWriteTextFormat, IDWriteTextFormat, IDWriteTextFormat, IDWriteTextFormat, IDWriteTextFormat)> {
    let family = to_wide(font_family);
    let locale = to_wide(if rtl { "ar-EG" } else { "en-US" });
    let dir = if rtl {
        DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
    } else {
        DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
    };

    let make = |size: f32, bold: bool, align| -> Option<IDWriteTextFormat> {
        let weight = if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
        let fmt = unsafe {
            dwrite.CreateTextFormat(
                PCWSTR(family.as_ptr()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size * scale,
                PCWSTR(locale.as_ptr()),
            )
        }
        .ok()?;
        unsafe {
            let _ = fmt.SetReadingDirection(dir);
            let _ = fmt.SetTextAlignment(align);
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        }
        Some(fmt)
    };

    Some((
        make(17.0, true, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        make(13.0, false, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        make(11.5, false, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        make(12.5, true, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        make(12.5, false, DWRITE_TEXT_ALIGNMENT_TRAILING)?,
    ))
}

struct WindowState {
    hwnd: HWND,
    draft: SettingsDraft,
    theme: UiTheme,
    look_lang: Option<String>,
    cli_theme: Option<String>,
    cli_lang: Option<String>,
    look_path: Option<PathBuf>,
    look_mtime: Option<SystemTime>,
    glass_active: bool,
    acrylic_active: bool,
    high_surrogate: Option<u16>,
    alive: Arc<AtomicBool>,
    gfx: Option<GfxState>,
    saved: Option<Config>,
    save_fn: unsafe fn(*mut std::ffi::c_void, &Config),
    save_ctx: *mut std::ffi::c_void,
}

unsafe fn invoke_save_cb(ctx: *mut std::ffi::c_void, cfg: &Config) {
    let cb = unsafe { &mut *(ctx as *mut &mut dyn FnMut(&Config)) };
    cb(cfg);
}

impl WindowState {
    fn lang(&self) -> UiLang {
        self.draft.effective_lang(self.look_lang.as_deref(), self.cli_lang.as_deref())
    }

    fn apply_save(&mut self, cfg: Config) {
        self.saved = Some(cfg.clone());
        unsafe {
            (self.save_fn)(self.save_ctx, &cfg);
        }
    }

    fn apply_backdrop(&mut self) {
        let hwnd_raw = self.hwnd.0 as isize;
        let dark_val: BOOL = BOOL::from(self.theme.dark);
        let corner = DWMWCP_ROUND;
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark_val as *const _ as *const _,
                std::mem::size_of::<BOOL>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const _ as *const _,
                std::mem::size_of_val(&corner) as u32,
            );
            let margins = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
            let _ = DwmExtendFrameIntoClientArea(self.hwnd, &margins);
        }

        let set_dwm_backdrop = |bt: DWM_SYSTEMBACKDROP_TYPE| unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &bt as *const _ as *const _,
                std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
            );
        };

        self.glass_active = false;
        self.acrylic_active = false;
        match self.theme.material {
            BackdropMaterial::Glass => {
                if let Some(g) = &self.theme.glass {
                    rf_glass::set_look(LookParams {
                        frost: g.frost as f32,
                        tint: g.tint as f32,
                        refraction: g.refraction as f32,
                        saturation: g.saturation as f32,
                    });
                }
                set_dwm_backdrop(DWMSBT_NONE);
                if rf_glass::attach(hwnd_raw, self.theme.dark) {
                    rf_glass::set_dark(hwnd_raw, self.theme.dark);
                    self.glass_active = true;
                } else {
                    set_dwm_backdrop(DWMSBT_TRANSIENTWINDOW);
                    self.acrylic_active = true;
                }
            }
            BackdropMaterial::Acrylic => {
                rf_glass::detach(hwnd_raw);
                set_dwm_backdrop(DWMSBT_TRANSIENTWINDOW);
                self.acrylic_active = true;
            }
            BackdropMaterial::Mica => {
                rf_glass::detach(hwnd_raw);
                set_dwm_backdrop(DWMSBT_MAINWINDOW);
                self.acrylic_active = true;
            }
            BackdropMaterial::MicaAlt => {
                rf_glass::detach(hwnd_raw);
                set_dwm_backdrop(DWMSBT_TABBEDWINDOW);
                self.acrylic_active = true;
            }
            BackdropMaterial::Solid => {
                rf_glass::detach(hwnd_raw);
                set_dwm_backdrop(DWMSBT_NONE);
            }
        }
    }

    fn poll_watch(&mut self) {
        let mut dirty = false;
        if self.glass_active && matches!(rf_glass::state(self.hwnd.0 as isize), GlassState::Failed(_)) {
            rf_glass::detach(self.hwnd.0 as isize);
            self.glass_active = false;
            self.acrylic_active = true;
            let bt = DWMSBT_TRANSIENTWINDOW;
            unsafe {
                let _ = DwmSetWindowAttribute(
                    self.hwnd,
                    DWMWA_SYSTEMBACKDROP_TYPE,
                    &bt as *const _ as *const _,
                    std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
                );
            }
            dirty = true;
        }
        if let Some(path) = &self.look_path {
            let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
            if mtime != self.look_mtime && mtime.is_some() {
                self.look_mtime = mtime;
                if let Some(look) = read_look(path) {
                    self.look_lang = look.language.clone();
                    self.theme = UiTheme::from_look(Some(&look), self.cli_theme.as_deref());
                    self.apply_backdrop();
                    dirty = true;
                }
            }
        }
        if dirty {
            self.paint();
        }
    }

    fn paint(&mut self) {
        let lang = self.lang();
        let rtl = lang.is_ar();
        let Some(gfx) = self.gfx.as_mut() else { return };
        gfx.ensure_formats(&self.theme, rtl);
        let (width, height) = gfx.logical_size();
        let plan = build_layout(width, height, rtl, &self.draft);
        self.draft.scroll_y = self.draft.scroll_y.clamp(0.0, plan.max_scroll);
        let strings = ui_strings(lang);
        let wash = self.theme.effective_window_wash(self.glass_active, self.acrylic_active);

        let ctx = &gfx.d2d_ctx;
        unsafe {
            ctx.BeginDraw();
            ctx.Clear(Some(&d2d_color(wash)));
        }

        let brush = |c: ColorRgba| unsafe { ctx.CreateSolidColorBrush(&d2d_color(c), None) }.ok();
        let (Some(b_text), Some(b_sec), Some(b_field), Some(b_border), Some(b_accent), Some(b_on_accent), Some(b_hover), Some(b_danger), Some(b_div)) = (
            brush(self.theme.text),
            brush(self.theme.text_secondary),
            brush(self.theme.field),
            brush(self.theme.border),
            brush(self.theme.accent),
            brush(self.theme.accent_text),
            brush(self.theme.hover),
            brush(self.theme.danger),
            brush(self.theme.divider),
        ) else {
            unsafe {
                let _ = ctx.EndDraw(None, None);
            }
            return;
        };

        // --- Header ---
        let scale = gfx.scale();
        let hdr_title = RectF::new(plan.content_x, 8.0, plan.content_w, 24.0);
        let hdr_sub = RectF::new(plan.content_x, 30.0, plan.content_w, 18.0);
        gfx.draw_text(strings.title, hdr_title, &gfx.fmt_title, &b_text);
        gfx.draw_text(strings.subtitle, hdr_sub, &gfx.fmt_small, &b_sec);
        let hdr_line_y = snap_hairline(HEADER_H, scale);
        unsafe {
            ctx.DrawLine(
                windows_numerics::Vector2 { X: 0.0, Y: hdr_line_y },
                windows_numerics::Vector2 { X: width, Y: hdr_line_y },
                &b_div,
                1.0 / scale,
                None,
            );
        }

        // --- Scrollable body ---
        let scroll_y = snap_px(self.draft.scroll_y, scale);
        unsafe {
            ctx.PushAxisAlignedClip(&d2d_rect(snap_rect(plan.scroll_rect, scale)), windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            ctx.SetTransform(&windows_numerics::Matrix3x2::translation(0.0, -scroll_y));
        }

        let draw_sec = |y: f32, label: &str| {
            gfx.draw_text(label, RectF::new(plan.content_x, y, plan.content_w, 18.0), &gfx.fmt_small, &b_sec);
        };
        let draw_btn = |id: ControlId, label: &str, active: bool| {
            if let Some(r) = plan.find(id) {
                let hovered = self.draft.hovered == Some(id);
                let fill = if active { &b_accent } else if hovered { &b_hover } else { &b_field };
                let fg = if active { &b_on_accent } else { &b_text };
                gfx.fill_rounded(r, 7.0, fill);
                gfx.stroke_rounded(r, 7.0, if active { &b_accent } else { &b_border }, 1.0 / scale);
                gfx.draw_text(label, r, &gfx.fmt_center, fg);
            }
        };
        let draw_input = |id: ControlId, text: &str, placeholder: &str, field: TextField| {
            if let Some(r) = plan.find(id) {
                let focused = self.draft.focused == Some(field);
                gfx.fill_rounded(r, 7.0, &b_field);
                gfx.stroke_rounded(r, 7.0, if focused { &b_accent } else { &b_border }, if focused { 1.5 / scale } else { 1.0 / scale });
                let inner = RectF::new(r.x + 10.0, r.y, (r.w - 20.0).max(0.0), r.h);
                if text.is_empty() {
                    gfx.draw_text(placeholder, inner, &gfx.fmt_body, &b_sec);
                } else {
                    gfx.draw_text(text, inner, &gfx.fmt_body, &b_text);
                }
            }
        };
        let draw_stepper_row = |y: f32, label: &str, value: &str, prev_id: ControlId, next_id: ControlId| {
            let lbl = RectF::new(plan.content_x, y, plan.content_w * 0.44, 30.0).mirror_in(plan.content_x, plan.content_w, rtl);
            gfx.draw_text(label, lbl, &gfx.fmt_body, &b_text);
            draw_btn(prev_id, if rtl { "›" } else { "‹" }, false);
            draw_btn(next_id, if rtl { "‹" } else { "›" }, false);
            if let (Some(rp), Some(rn)) = (plan.find(prev_id), plan.find(next_id)) {
                let min_x = (rp.x + rp.w).min(rn.x + rn.w);
                let max_x = rp.x.max(rn.x);
                if max_x > min_x {
                    let mid = RectF::new(min_x + 4.0, y, max_x - min_x - 8.0, 30.0);
                    gfx.draw_text(value, mid, &gfx.fmt_center, &b_text);
                }
            }
        };
        let draw_toggle_row = |id: ControlId, label: &str, on: bool| {
            if let Some(r) = plan.find(id) {
                let lbl = RectF::new(plan.content_x, r.y, plan.content_w * 0.44, r.h).mirror_in(plan.content_x, plan.content_w, rtl);
                gfx.draw_text(label, lbl, &gfx.fmt_body, &b_text);
                draw_btn(id, if on { strings.on } else { strings.off }, on);
            }
        };
        let draw_pair_row = |y: f32, label: &str, left_id: ControlId, left_lbl: &str, left_on: bool, right_id: ControlId, right_lbl: &str, right_on: bool| {
            let lbl = RectF::new(plan.content_x, y, plan.content_w * 0.44, 30.0).mirror_in(plan.content_x, plan.content_w, rtl);
            gfx.draw_text(label, lbl, &gfx.fmt_body, &b_text);
            draw_btn(left_id, left_lbl, left_on);
            draw_btn(right_id, right_lbl, right_on);
        };

        // Location section
        draw_sec(plan.sec_location_y, strings.sec_location);
        draw_input(ControlId::SearchInput, &self.draft.search_query, strings.search_placeholder, TextField::Search);
        for (i, city) in self.draft.city_results.iter().enumerate() {
            if let Some(r) = plan.find(ControlId::CityPick(i)) {
                let hovered = self.draft.hovered == Some(ControlId::CityPick(i));
                if hovered {
                    gfx.fill_rounded(r, 6.0, &b_hover);
                }
                let primary = if rtl { city.name_ar } else { city.name_en };
                let secondary = if rtl { city.country_ar } else { city.country_en };
                let display = format!("{primary} · {secondary}");
                gfx.draw_text(&display, RectF::new(r.x + 10.0, r.y, (r.w - 20.0).max(0.0), r.h), &gfx.fmt_body, &b_text);
            }
        }
        if let Some(lat_r) = plan.find(ControlId::LatInput) {
            gfx.draw_text(strings.latitude, RectF::new(lat_r.x, lat_r.y - 16.0, lat_r.w, 16.0), &gfx.fmt_small, &b_sec);
        }
        if let Some(lon_r) = plan.find(ControlId::LonInput) {
            gfx.draw_text(strings.longitude, RectF::new(lon_r.x, lon_r.y - 16.0, lon_r.w, 16.0), &gfx.fmt_small, &b_sec);
        }
        draw_input(ControlId::LatInput, &self.draft.lat_input, "30.0444", TextField::Latitude);
        draw_input(ControlId::LonInput, &self.draft.lon_input, "31.2357", TextField::Longitude);
        draw_btn(ControlId::LocateBtn, if self.draft.locating { strings.locating } else { strings.use_windows_loc }, false);
        if let (Some(sy), Some((msg, is_err))) = (plan.status_y, &self.draft.status_msg) {
            gfx.draw_text(msg, RectF::new(plan.content_x, sy, plan.content_w, 18.0), &gfx.fmt_small, if *is_err { &b_danger } else { &b_sec });
        }

        // Calculation section
        draw_sec(plan.sec_calc_y, strings.sec_calculation);
        let y_calc = plan.sec_calc_y + 22.0;
        draw_stepper_row(y_calc, strings.method, self.draft.config.method.short_name(rtl), ControlId::MethodPrev, ControlId::MethodNext);
        draw_pair_row(
            y_calc + 36.0,
            strings.madhab,
            ControlId::MadhabShafi,
            crate::config::MadhabPref::Shafi.label(rtl),
            self.draft.config.madhab == crate::config::MadhabPref::Shafi,
            ControlId::MadhabHanafi,
            crate::config::MadhabPref::Hanafi.label(rtl),
            self.draft.config.madhab == crate::config::MadhabPref::Hanafi,
        );
        draw_stepper_row(y_calc + 72.0, strings.high_lat, self.draft.config.high_latitude_rule.label(rtl), ControlId::HighLatPrev, ControlId::HighLatNext);
        draw_stepper_row(y_calc + 108.0, strings.polar, self.draft.config.polar_circle_resolution.label(rtl), ControlId::PolarPrev, ControlId::PolarNext);
        draw_toggle_row(ControlId::RamadanToggle, strings.ramadan_uq, self.draft.config.ramadan_umm_al_qura);

        // Offsets section
        draw_sec(plan.sec_offsets_y, strings.sec_offsets);
        let prayers = crate::domain::prayer::PrayerId::ALL;
        let col_w = (plan.content_w - 10.0) / 2.0;
        for (i, pid) in prayers.iter().enumerate() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let ox = plan.content_x + col * (col_w + 10.0);
            let oy = plan.sec_offsets_y + 22.0 + row * 34.0;
            let lbl_rect = RectF::new(ox, oy, col_w - 96.0, 26.0).mirror_in(plan.content_x, plan.content_w, rtl);
            gfx.draw_text(prayer_name(*pid, lang), lbl_rect, &gfx.fmt_body, &b_text);
            draw_btn(ControlId::OffsetDec(i), "−", false);
            draw_btn(ControlId::OffsetInc(i), "+", false);
            let val = self.draft.offset_value(i);
            let val_text = if rtl {
                if val > 0 { format!("\u{200E}+{val} د") } else { format!("\u{200E}{val} د") }
            } else if val > 0 {
                format!("+{val}m")
            } else {
                format!("{val}m")
            };
            if let (Some(rd), Some(ri)) = (plan.find(ControlId::OffsetDec(i)), plan.find(ControlId::OffsetInc(i))) {
                let min_x = (rd.x + rd.w).min(ri.x + ri.w);
                let max_x = rd.x.max(ri.x);
                if max_x > min_x {
                    gfx.draw_text(&val_text, RectF::new(min_x, oy, max_x - min_x, 26.0), &gfx.fmt_center, &b_text);
                }
            }
        }

        // Dock Placement & Pill section
        draw_sec(plan.sec_dock_y, strings.sec_dock_pill);
        let y_dock = plan.sec_dock_y + 22.0;
        let slot = self.draft.config.dock_slot;
        draw_pair_row(
            y_dock,
            strings.dock_island,
            ControlId::DockSlotRight,
            crate::config::DockSlotPref::Right.label(rtl),
            slot == crate::config::DockSlotPref::Right,
            ControlId::DockSlotLeft,
            crate::config::DockSlotPref::Left.label(rtl),
            slot == crate::config::DockSlotPref::Left,
        );
        draw_stepper_row(
            y_dock + 36.0,
            strings.dock_position,
            self.draft.config.dock_position.label(slot, rtl),
            ControlId::DockPosPrev,
            ControlId::DockPosNext,
        );
        draw_stepper_row(
            y_dock + 72.0,
            strings.pill_style,
            self.draft.config.pill_style.label(rtl),
            ControlId::PillStylePrev,
            ControlId::PillStyleNext,
        );
        draw_stepper_row(
            y_dock + 108.0,
            strings.font_size,
            self.draft.config.font_size.label(rtl),
            ControlId::FontSizePrev,
            ControlId::FontSizeNext,
        );
        draw_stepper_row(
            y_dock + 144.0,
            strings.show_pill_icon,
            self.draft.config.effective_pill_icon().label(rtl),
            ControlId::PillIconPrev,
            ControlId::PillIconNext,
        );
        draw_pair_row(
            y_dock + 180.0,
            strings.countdown_style,
            ControlId::CountdownFmtHm,
            crate::config::CountdownFormatPref::Hm.label(rtl),
            self.draft.config.countdown_format == crate::config::CountdownFormatPref::Hm,
            ControlId::CountdownFmtColon,
            crate::config::CountdownFormatPref::Colon.label(rtl),
            self.draft.config.countdown_format == crate::config::CountdownFormatPref::Colon,
        );
        let secs = self.draft.config.show_seconds_under_secs;
        let secs_str = if secs == 0 {
            strings.seconds_off.to_string()
        } else if rtl {
            format!("\u{200E}{} د", secs / 60)
        } else {
            format!("{}m", secs / 60)
        };
        draw_stepper_row(y_dock + 216.0, strings.show_seconds, &secs_str, ControlId::ShowSecsPrev, ControlId::ShowSecsNext);

        // Flyout Panel section
        draw_sec(plan.sec_flyout_y, strings.sec_flyout);
        draw_toggle_row(ControlId::ShowSunriseToggle, strings.show_sunrise, self.draft.config.show_sunrise);
        draw_toggle_row(ControlId::ShowQiblaToggle, strings.show_qibla, self.draft.config.show_qibla);
        draw_toggle_row(ControlId::ShowPanelCountdownToggle, strings.show_panel_countdown, self.draft.config.show_panel_countdown);
        draw_toggle_row(ControlId::ShowPanelSubtitleToggle, strings.show_panel_subtitle, self.draft.config.show_panel_subtitle);
        draw_toggle_row(ControlId::ShowPanelBadgesToggle, strings.show_panel_badges, self.draft.config.show_panel_badges);

        // Display & System section
        draw_sec(plan.sec_display_y, strings.sec_display);
        draw_toggle_row(ControlId::Format24hToggle, strings.time_24h, self.draft.config.time_format_24h);
        if let Some(lr) = plan.find(ControlId::LangCycle) {
            let lbl = RectF::new(plan.content_x, lr.y, plan.content_w * 0.44, lr.h).mirror_in(plan.content_x, plan.content_w, rtl);
            gfx.draw_text(strings.language, lbl, &gfx.fmt_body, &b_text);
            let lval = match self.draft.config.language_override.as_deref() {
                Some("en") => "English",
                Some("ar") => "العربية",
                _ => strings.lang_auto,
            };
            draw_btn(ControlId::LangCycle, lval, false);
        }
        draw_toggle_row(ControlId::NotifyToggle, strings.notify_toggle, self.draft.config.notifications_enabled);
        let before = self.draft.config.clamped_notify_before_mins();
        let before_str = if before == 0 {
            strings.notify_off_mins.to_string()
        } else if rtl {
            format!("\u{200E}{before} د")
        } else {
            format!("{before}m")
        };
        draw_stepper_row(plan.sec_display_y + 22.0 + 108.0, strings.notify_before, &before_str, ControlId::NotifyBeforeDec, ControlId::NotifyBeforeInc);
        draw_toggle_row(ControlId::AutostartToggle, strings.autostart, self.draft.config.start_with_windows);

        unsafe {
            ctx.SetTransform(&windows_numerics::Matrix3x2::identity());
            ctx.PopAxisAlignedClip();
        }

        // Subtle scrollbar thumb when content overflows viewport
        if plan.max_scroll > 0.5 {
            let view_h = plan.scroll_rect.h;
            let total_h = view_h + plan.max_scroll;
            let pad_y = 6.0;
            let track_h = (view_h - 2.0 * pad_y).max(24.0);
            let thumb_h = (track_h * (view_h / total_h)).clamp(28.0, track_h);
            let frac = (self.draft.scroll_y / plan.max_scroll).clamp(0.0, 1.0);
            let thumb_y = plan.scroll_rect.y + pad_y + (track_h - thumb_h) * frac;
            let thumb_w = 4.0;
            let thumb_x = if rtl { 5.0 } else { width - 5.0 - thumb_w };
            gfx.fill_rounded(RectF::new(thumb_x, thumb_y, thumb_w, thumb_h), 2.0, &b_sec);
        }

        // --- Footer ---
        let fy = height - FOOTER_H;
        let fy_line = snap_hairline(fy, scale);
        unsafe {
            ctx.DrawLine(
                windows_numerics::Vector2 { X: 0.0, Y: fy_line },
                windows_numerics::Vector2 { X: width, Y: fy_line },
                &b_div,
                1.0 / scale,
                None,
            );
        }
        if self.draft.saved_feedback {
            let msg_rect = RectF::new(plan.content_x, fy + 11.0, (plan.content_w - 228.0).max(60.0), 34.0)
                .mirror_in(plan.content_x, plan.content_w, rtl);
            gfx.draw_text(strings.saved_ok, msg_rect, &gfx.fmt_body, &b_accent);
        }
        draw_btn(ControlId::CancelBtn, if self.draft.has_saved { strings.close } else { strings.cancel }, false);
        draw_btn(ControlId::SaveBtn, strings.save, true);

        let _ = &gfx.fmt_trailing;
        let _ = unsafe { ctx.EndDraw(None, None) };
        let _ = unsafe { gfx.swap_chain.Present(1, Default::default()) };
        let _ = unsafe { gfx.dcomp.Commit() };
    }

    fn handle_click(&mut self, px: f32, py: f32) {
        let Some((w, h)) = self.gfx.as_ref().map(GfxState::logical_size) else { return };
        let lang = self.lang();
        let plan = build_layout(w, h, lang.is_ar(), &self.draft);
        let Some(id) = plan.hit_test(px, py, self.draft.scroll_y) else { return };
        match self.draft.handle_click(id, lang) {
            ClickOutcome::None => {}
            ClickOutcome::RequestLocation => {
                let hwnd_raw = self.hwnd.0 as isize;
                let alive = self.alive.clone();
                std::thread::spawn(move || {
                    let res = geolocation::request_location_blocking();
                    if alive.load(Ordering::Acquire) {
                        let ptr = Box::into_raw(Box::new(res)) as isize;
                        let target = HWND(hwnd_raw as *mut _);
                        let ok = unsafe { PostMessageW(Some(target), WM_APP_GEO_DONE, WPARAM(0), LPARAM(ptr)) };
                        if ok.is_err() {
                            unsafe { drop(Box::from_raw(ptr as *mut GeoResult)); }
                        }
                    }
                });
            }
            ClickOutcome::Cancel => unsafe {
                let _ = DestroyWindow(self.hwnd);
            },
            ClickOutcome::Save(cfg) => {
                self.apply_save(*cfg);
            }
        }
        self.paint();
    }

    fn paste_clipboard(&mut self) {
        unsafe {
            if OpenClipboard(Some(self.hwnd)).is_err() {
                return;
            }
            if let Ok(handle) = GetClipboardData(CF_UNICODETEXT) {
                let mem = windows::Win32::Foundation::HGLOBAL(handle.0);
                let ptr = GlobalLock(mem) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0usize;
                    while len < 512 && *ptr.add(len) != 0 {
                        len += 1;
                    }
                    let slice = std::slice::from_raw_parts(ptr, len);
                    let text = String::from_utf16_lossy(slice);
                    self.draft.handle_paste(&text);
                    let _ = GlobalUnlock(mem);
                }
            }
            let _ = CloseClipboard();
        }
    }
}

fn run_settings_window(
    config: &Config,
    look: Option<&LookFile>,
    look_path: Option<&Path>,
    cli_theme: Option<&str>,
    cli_lang: Option<&str>,
    mut on_save: &mut dyn FnMut(&Config),
) -> Option<Config> {
    init_dpi_awareness();
    let class_name = w!("RustyfilesPrayerSettings");
    let hinstance = unsafe { GetModuleHandleW(None) }.ok()?;
    let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.ok();
    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance.into(),
        hCursor: cursor.unwrap_or_default(),
        lpszClassName: class_name,
        ..Default::default()
    };
    unsafe {
        let _ = RegisterClassW(&wc);
    }

    let theme = UiTheme::from_look(look, cli_theme);
    let title_wide = to_wide(ui_strings(crate::domain::i18n::resolve_lang(
        config.language_override.as_deref(),
        look.and_then(|l| l.language.as_deref()),
        cli_lang,
    ))
    .title);

    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            class_name,
            PCWSTR(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            120,
            120,
            BASE_WIDTH as i32,
            BASE_HEIGHT as i32,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .ok()?;

    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32;
    let scale = dpi / 96.0;
    let win_w = (BASE_WIDTH * scale).round() as i32;
    let win_h = (BASE_HEIGHT * scale).round() as i32;
    unsafe {
        let _ = SetWindowPos(hwnd, None, 0, 0, win_w, win_h, SWP_NOMOVE | SWP_NOZORDER);
    }

    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }
    let cw = (client.right - client.left).max(1) as u32;
    let ch = (client.bottom - client.top).max(1) as u32;

    let draft = SettingsDraft::new(config.clone());
    let look_lang = look.and_then(|l| l.language.clone());
    let lang = draft.effective_lang(look_lang.as_deref(), cli_lang);
    let gfx = GfxState::new(hwnd, cw, ch, dpi, &theme, lang.is_ar());
    let look_mtime = look_path.and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());

    let save_ctx = (&mut on_save as *mut &mut dyn FnMut(&Config)) as *mut std::ffi::c_void;
    let mut state = Box::new(WindowState {
        hwnd,
        draft,
        theme,
        look_lang,
        cli_theme: cli_theme.map(str::to_string),
        cli_lang: cli_lang.map(str::to_string),
        look_path: look_path.map(Path::to_path_buf),
        look_mtime,
        glass_active: false,
        acrylic_active: false,
        high_surrogate: None,
        alive: Arc::new(AtomicBool::new(true)),
        gfx,
        saved: None,
        save_fn: invoke_save_cb,
        save_ctx,
    });
    state.apply_backdrop();

    let state_ptr = Box::into_raw(state);
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetTimer(Some(hwnd), TIMER_WATCH_ID, TIMER_WATCH_MS, None);
    }
    unsafe { (*state_ptr).paint(); }

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    let boxed = unsafe { Box::from_raw(state_ptr) };
    boxed.saved
}

fn pointer_dips(lparam: LPARAM, dpi: f32) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    let scale = (dpi / 96.0).max(1.0);
    (x / scale, y / scale)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut WindowState;
    if ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let state = unsafe { &mut *ptr };
    match msg {
        WM_PAINT => {
            state.paint();
            unsafe {
                let _ = windows::Win32::Graphics::Gdi::ValidateRect(Some(hwnd), None);
            }
            LRESULT(0)
        }
        WM_SIZE => {
            let cw = (lparam.0 & 0xFFFF) as u32;
            let ch = ((lparam.0 >> 16) & 0xFFFF) as u32;
            let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32;
            if let Some(gfx) = state.gfx.as_mut() {
                gfx.resize(cw, ch, dpi);
            }
            state.paint();
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let dpi = (wparam.0 & 0xFFFF) as u32 as f32;
            let suggested = unsafe { &*(lparam.0 as *const RECT) };
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            let mut client = RECT::default();
            unsafe {
                let _ = GetClientRect(hwnd, &mut client);
            }
            let cw = (client.right - client.left).max(1) as u32;
            let ch = (client.bottom - client.top).max(1) as u32;
            if let Some(gfx) = state.gfx.as_mut() {
                gfx.resize(cw, ch, dpi.max(96.0));
            }
            state.paint();
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32 / 96.0;
            let mmi = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            mmi.ptMinTrackSize.x = (MIN_WIDTH * dpi).round() as i32;
            mmi.ptMinTrackSize.y = (MIN_HEIGHT * dpi).round() as i32;
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let dpi = state.gfx.as_ref().map_or(96.0, |g| g.dpi);
            let (px, py) = pointer_dips(lparam, dpi);
            if let Some((w, h)) = state.gfx.as_ref().map(GfxState::logical_size) {
                let plan = build_layout(w, h, state.lang().is_ar(), &state.draft);
                let next_hover = plan.hit_test(px, py, state.draft.scroll_y);
                if next_hover != state.draft.hovered {
                    state.draft.hovered = next_hover;
                    state.paint();
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let dpi = state.gfx.as_ref().map_or(96.0, |g| g.dpi);
            let (px, py) = pointer_dips(lparam, dpi);
            state.handle_click(px, py);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) as u16) as i16 as f32;
            if let Some((w, h)) = state.gfx.as_ref().map(GfxState::logical_size) {
                let plan = build_layout(w, h, state.lang().is_ar(), &state.draft);
                state.draft.scroll_y = (state.draft.scroll_y - delta * 0.35).clamp(0.0, plan.max_scroll);
                state.paint();
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let unit = (wparam.0 & 0xFFFF) as u16;
            if (0xD800..=0xDBFF).contains(&unit) {
                state.high_surrogate = Some(unit);
            } else if (0xDC00..=0xDFFF).contains(&unit) {
                if let Some(hi) = state.high_surrogate.take()
                    && let Some(Ok(ch)) = char::decode_utf16([hi, unit]).next()
                {
                    state.draft.handle_char(ch);
                    state.paint();
                }
            } else {
                state.high_surrogate = None;
                if let Some(ch) = char::from_u32(u32::from(unit)) {
                    state.draft.handle_char(ch);
                    state.paint();
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = (wparam.0 & 0xFFFF) as u16;
            let ctrl = unsafe { GetKeyState(i32::from(VK_CONTROL.0)) } < 0;
            if vk == VK_BACK.0 {
                state.draft.handle_backspace();
                state.paint();
                return LRESULT(0);
            } else if ctrl && vk == b'V' as u16 {
                state.paste_clipboard();
                state.paint();
                return LRESULT(0);
            } else if vk == VK_ESCAPE.0 {
                unsafe { let _ = DestroyWindow(hwnd); }
                return LRESULT(0);
            } else if vk == VK_RETURN.0 {
                let lang = state.lang();
                if let ClickOutcome::Save(cfg) = state.draft.handle_click(ControlId::SaveBtn, lang) {
                    state.apply_save(*cfg);
                }
                state.paint();
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_TIMER => {
            if wparam.0 == TIMER_WATCH_ID {
                state.poll_watch();
            }
            LRESULT(0)
        }
        WM_APP_GEO_DONE => {
            let res_ptr = lparam.0 as *mut GeoResult;
            if !res_ptr.is_null() {
                let res = unsafe { *Box::from_raw(res_ptr) };
                let lang = state.lang();
                state.draft.apply_geolocation(res, lang);
                state.paint();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            state.alive.store(false, Ordering::Release);
            rf_glass::detach(hwnd.0 as isize);
            state.glass_active = false;
            unsafe { PostQuitMessage(0); }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
