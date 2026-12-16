//! macOS: a CALayer sublayer of winit's NSView whose contents is a CGImage of the premultiplied pixels.
//! A sublayer, because AppKit owns the view's own layer contents and redraws it from drawRect:.

use std::cell::RefCell;
use std::ptr;

use block2::RcBlock;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSColor, NSEvent, NSEventMask, NSView, NSWindow};
use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::{
    kCGColorSpaceSRGB, CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage,
    CGImageAlphaInfo,
};
use objc2_quartz_core::{kCAGravityTopLeft, CALayer, CATransaction};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tiny_skia::Pixmap;
use winit::window::Window;

/// What the mouse monitors need to decide whether the window takes input.
#[derive(Default)]
struct Input {
    window: Option<Retained<NSWindow>>,
    /// Interactive rect in window points, top-left origin.
    rect: Option<[f64; 4]>,
    click_through: bool,
    /// The window just stopped taking input; AppKit then sends no mouseExited.
    left: bool,
}

thread_local! { static INPUT: RefCell<Input> = RefCell::new(Input::default()); }

/// The window is bigger than the island, so it only takes mouse events while the pointer is over the island;
/// everywhere else the clicks go to the app underneath.
fn update_hittest() {
    INPUT.with_borrow_mut(|i| {
        let Some(win) = &i.window else { return };
        let inside = !i.click_through
            && i.rect.is_some_and(|[x, y, w, h]| {
                let (f, m) = (win.frame(), NSEvent::mouseLocation());
                let (px, py) = (m.x - f.origin.x, f.origin.y + f.size.height - m.y);
                px >= x && px < x + w && py >= y && py < y + h
            });
        if win.ignoresMouseEvents() == inside {
            win.setIgnoresMouseEvents(!inside);
            i.left |= !inside;
        }
    });
}

/// True once after the pointer left the island; polled from the event loop's `about_to_wait`.
pub fn take_pointer_left() -> bool {
    INPUT.with_borrow_mut(|i| std::mem::take(&mut i.left))
}

pub struct Presenter {
    view: Retained<NSView>,
    layer: Retained<CALayer>,
    space: CFRetained<CGColorSpace>,
}

impl Presenter {
    pub fn new(window: &Window) -> Self {
        let view = match window.window_handle().expect("window handle").as_raw() {
            RawWindowHandle::AppKit(h) => unsafe { Retained::retain(h.ns_view.as_ptr().cast::<NSView>()) }
                .expect("NSView"),
            _ => unreachable!("AppKit window expected"),
        };
        if let Some(win) = view.window() {
            win.setOpaque(false);
            win.setBackgroundColor(Some(&NSColor::clearColor()));
            win.setHasShadow(false);
        }
        view.setWantsLayer(true);
        let layer = CALayer::new();
        layer.setContentsGravity(unsafe { kCAGravityTopLeft });
        layer.setNeedsDisplayOnBoundsChange(false);
        view.layer().expect("layer-backed view").addSublayer(&layer);
        let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))
            .or_else(CGColorSpace::new_device_rgb)
            .expect("RGB color space");
        Self { view, layer, space }
    }

    /// `rect` is `(x, y, w, h)` in physical px from the window's top-left.
    /// Only the island overlay calls this; the other windows keep taking input everywhere.
    pub fn set_input_rect(&mut self, rect: Option<(i32, i32, u32, u32)>, scale: f32, click_through: bool) {
        static MONITORS: std::sync::Once = std::sync::Once::new();
        MONITORS.call_once(|| {
            // Global: pointer moves over other apps (while we ignore the mouse); local: moves over us.
            let global = RcBlock::new(|_: ptr::NonNull<NSEvent>| update_hittest());
            let local = RcBlock::new(|e: ptr::NonNull<NSEvent>| {
                update_hittest();
                e.as_ptr()
            });
            // The monitors live as long as the process.
            std::mem::forget(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::MouseMoved, &global));
            std::mem::forget(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::MouseMoved, &local) });
        });
        let k = scale as f64;
        INPUT.with_borrow_mut(|i| {
            i.window = self.view.window();
            i.rect = rect.map(|(x, y, w, h)| [x as f64 / k, y as f64 / k, w as f64 / k, h as f64 / k]);
            i.click_through = click_through;
        });
        update_hittest();
    }

    pub fn present(&mut self, window: &Window, pm: &Pixmap, _damage: Option<(u32, u32, u32, u32)>) {
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        let data = CFData::from_bytes(pm.data());
        let provider = CGDataProvider::with_cf_data(Some(&data));
        let image = unsafe {
            CGImage::new(
                w,
                h,
                8,
                32,
                w * 4,
                Some(&self.space),
                CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0),
                provider.as_deref(),
                ptr::null(),
                false,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        };
        let Some(image) = image else { return };
        CATransaction::begin();
        // Implicit animations would cross-fade every frame.
        CATransaction::setDisableActions(true);
        self.layer.setFrame(self.view.bounds());
        self.layer.setContentsScale(window.scale_factor());
        let contents = CFRetained::as_ptr(&image).as_ptr().cast::<AnyObject>();
        unsafe { self.layer.setContents(Some(&*contents)) };
        CATransaction::commit();
    }
}

/// Usable `[x, y, w, h]` rects of each screen, the menu bar and the Dock left out, in winit's monitor units:
/// physical px from a top-left origin (AppKit's frames are points from the main screen's bottom-left).
pub fn work_areas() -> Vec<[i32; 4]> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSScreen;
    let Some(mtm) = MainThreadMarker::new() else { return Vec::new() };
    let screens = NSScreen::screens(mtm);
    let Some(main_h) = screens.firstObject().map(|s| s.frame().size.height) else { return Vec::new() };
    screens
        .iter()
        .map(|s| {
            let (v, k) = (s.visibleFrame(), s.backingScaleFactor());
            let top = main_h - (v.origin.y + v.size.height);
            [v.origin.x, top, v.size.width, v.size.height].map(|n| (n * k).round() as i32)
        })
        .collect()
}
