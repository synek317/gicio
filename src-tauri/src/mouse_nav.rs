//! The mouse's side buttons (back and forward). WebKit on macOS doesn't reliably tell the page
//! which extra mouse button was pressed, so catch them natively instead and send them to the
//! window as `mouse-nav` events (`"back"` or `"forward"`).
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use tauri::AppHandle;

/// The window event that carries a side-button press.
const EVENT: &str = "mouse-nav";

/// Which way a side button navigates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Back,
    Forward,
}

impl Direction {
    /// The side button with this macOS button number (0 left, 1 right, 2 middle), if it is one.
    fn from_button(number: isize) -> Option<Self> {
        match number {
            3 => Some(Self::Back),
            4 => Some(Self::Forward),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Back => "back",
            Self::Forward => "forward",
        }
    }
}

/// Starts forwarding side-button presses to the window for the life of the app.
#[cfg(target_os = "macos")]
pub fn forward_to(app: AppHandle) {
    use block2::RcBlock;
    use objc2_app_kit::{NSEvent, NSEventMask, NSEventType};
    use std::ptr::NonNull;
    use tauri::Emitter;

    let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit passes a valid event that outlives the handler call.
        let e = unsafe { event.as_ref() };
        let Some(direction) = Direction::from_button(e.buttonNumber()) else { return event.as_ptr() };
        if e.r#type() == NSEventType::OtherMouseDown {
            let _ = app.emit(EVENT, direction.as_str());
        }
        // Swallow both the press and the release, so the page never sees a stray middle click.
        std::ptr::null_mut()
    });
    let mask = NSEventMask::OtherMouseDown | NSEventMask::OtherMouseUp;
    // SAFETY: the handler returns the event it was given or null.
    let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &handler) };
    // The monitor lives as long as the app.
    std::mem::forget(monitor);
}

/// Elsewhere the webview reports the side buttons to the page itself.
#[cfg(not(target_os = "macos"))]
pub fn forward_to(_app: AppHandle) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_buttons_navigate() {
        assert_eq!(Direction::from_button(3), Some(Direction::Back));
        assert_eq!(Direction::from_button(4), Some(Direction::Forward));
    }

    #[test]
    fn other_buttons_are_left_alone() {
        for n in [0, 1, 2, 5] {
            assert_eq!(Direction::from_button(n), None);
        }
    }
}
