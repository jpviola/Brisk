//! Global shortcuts, handled before pages see the key.

use super::Role;
use crate::controller;
use cef::*;

/// The platform's raw key event, as CEF passes it (unused: shortcuts read `KeyEvent`).
#[cfg(windows)]
type OsEvent = sys::MSG;
#[cfg(not(windows))]
type OsEvent = sys::XEvent;

const SHIFT: u32 = 2;
const CTRL: u32 = 4;
const ALT: u32 = 8;

wrap_keyboard_handler! {
    pub struct BriskKeyboard {
        role: Role,
    }
    impl KeyboardHandler {
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut OsEvent>,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            let Some(e) = event else { return 0 };
            if e.type_ != KeyEventType::RAWKEYDOWN {
                return 0;
            }
            let m = e.modifiers;
            let Some(shortcut) = shortcut_for(e.windows_key_code, m & CTRL != 0, m & SHIFT != 0, m & ALT != 0) else {
                return 0;
            };
            let consumed = controller::current().is_some_and(|c| c.shortcut(shortcut, self.role));
            consumed as i32
        }
    }
}

/// Windows virtual-key codes used by the shortcuts.
mod vk {
    pub const TAB: i32 = 0x09;
    pub const ESCAPE: i32 = 0x1B;
    pub const LEFT: i32 = 0x25;
    pub const RIGHT: i32 = 0x27;
    pub const KEY_0: i32 = 0x30;
    pub const KEY_1: i32 = 0x31;
    pub const KEY_9: i32 = 0x39;
    pub const F: i32 = 0x46;
    pub const I: i32 = 0x49;
    pub const J: i32 = 0x4A;
    pub const K: i32 = 0x4B;
    pub const L: i32 = 0x4C;
    pub const R: i32 = 0x52;
    pub const T: i32 = 0x54;
    pub const U: i32 = 0x55;
    pub const W: i32 = 0x57;
    pub const NUMPAD_0: i32 = 0x60;
    pub const ADD: i32 = 0x6B;
    pub const SUBTRACT: i32 = 0x6D;
    pub const F5: i32 = 0x74;
    pub const F6: i32 = 0x75;
    pub const F12: i32 = 0x7B;
    pub const OEM_PLUS: i32 = 0xBB;
    pub const OEM_MINUS: i32 = 0xBD;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    FocusAddress,
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,
    GoToTab(usize),
    ReopenClosed,
    Back,
    Forward,
    Reload,
    StopOrEscape,
    Find,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    /// F12, Ctrl+Shift+I/J, Ctrl+U: swallowed (no DevTools or page source).
    DevTools,
    /// Ctrl+Shift+F: the family page in a new tab.
    Family,
}

/// The browser shortcut for a key press, if any (the spec's Goals list).
pub fn shortcut_for(key_code: i32, ctrl: bool, shift: bool, alt: bool) -> Option<Shortcut> {
    use Shortcut::*;
    match (ctrl, alt) {
        // Ctrl+Alt is AltGr on many keyboard layouts: leave it to the page.
        (true, true) => None,
        (true, false) => match key_code {
            vk::L | vk::K if !shift => Some(FocusAddress),
            vk::I | vk::J if shift => Some(DevTools),
            vk::U if !shift => Some(DevTools),
            vk::T if shift => Some(ReopenClosed),
            vk::T => Some(NewTab),
            vk::W if !shift => Some(CloseTab),
            vk::TAB if shift => Some(PrevTab),
            vk::TAB => Some(NextTab),
            vk::KEY_1..=vk::KEY_9 if !shift => Some(GoToTab((key_code - vk::KEY_0) as usize)),
            vk::R if !shift => Some(Reload),
            vk::F if shift => Some(Family),
            vk::F => Some(Find),
            vk::OEM_PLUS | vk::ADD => Some(ZoomIn),
            vk::OEM_MINUS | vk::SUBTRACT if !shift => Some(ZoomOut),
            vk::KEY_0 | vk::NUMPAD_0 if !shift => Some(ZoomReset),
            _ => None,
        },
        (false, true) if !shift => match key_code {
            vk::LEFT => Some(Back),
            vk::RIGHT => Some(Forward),
            _ => None,
        },
        (false, false) if !shift => match key_code {
            vk::F5 => Some(Reload),
            vk::F6 => Some(FocusAddress),
            vk::F12 => Some(DevTools),
            vk::ESCAPE => Some(StopOrEscape),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Shortcut::*;
    use super::*;

    fn ctrl(k: i32) -> Option<Shortcut> {
        shortcut_for(k, true, false, false)
    }

    #[test]
    fn shortcut_map() {
        assert_eq!(ctrl(vk::L), Some(FocusAddress));
        assert_eq!(ctrl(vk::K), Some(FocusAddress));
        assert_eq!(shortcut_for(vk::F6, false, false, false), Some(FocusAddress));
        assert_eq!(ctrl(vk::T), Some(NewTab));
        assert_eq!(ctrl(vk::W), Some(CloseTab));
        assert_eq!(shortcut_for(vk::T, true, true, false), Some(ReopenClosed));
        assert_eq!(ctrl(vk::TAB), Some(NextTab));
        assert_eq!(shortcut_for(vk::TAB, true, true, false), Some(PrevTab));
        assert_eq!(ctrl(vk::KEY_1), Some(GoToTab(1)));
        assert_eq!(ctrl(vk::KEY_9), Some(GoToTab(9)));
        assert_eq!(shortcut_for(vk::LEFT, false, false, true), Some(Back));
        assert_eq!(shortcut_for(vk::RIGHT, false, false, true), Some(Forward));
        assert_eq!(shortcut_for(vk::F5, false, false, false), Some(Reload));
        assert_eq!(ctrl(vk::R), Some(Reload));
        assert_eq!(shortcut_for(vk::ESCAPE, false, false, false), Some(StopOrEscape));
        assert_eq!(ctrl(vk::F), Some(Find));
        assert_eq!(shortcut_for(vk::F, true, true, false), Some(Family));
        assert_eq!(ctrl(vk::OEM_PLUS), Some(ZoomIn));
        assert_eq!(shortcut_for(vk::OEM_PLUS, true, true, false), Some(ZoomIn), "Ctrl+Shift+= is Ctrl+Plus");
        assert_eq!(ctrl(vk::ADD), Some(ZoomIn));
        assert_eq!(ctrl(vk::OEM_MINUS), Some(ZoomOut));
        assert_eq!(ctrl(vk::SUBTRACT), Some(ZoomOut));
        assert_eq!(ctrl(vk::KEY_0), Some(ZoomReset));
        assert_eq!(ctrl(vk::NUMPAD_0), Some(ZoomReset));
        assert_eq!(shortcut_for(vk::L, false, false, false), None);
        assert_eq!(shortcut_for(vk::LEFT, false, false, false), None, "plain arrows belong to the page");
        assert_eq!(shortcut_for(vk::L, true, false, true), None, "Ctrl+Alt is AltGr on many layouts");
        assert_eq!(shortcut_for(vk::F12, false, false, false), Some(DevTools));
        assert_eq!(shortcut_for(vk::I, true, true, false), Some(DevTools));
        assert_eq!(shortcut_for(vk::J, true, true, false), Some(DevTools));
        assert_eq!(ctrl(vk::U), Some(DevTools));
    }
}
