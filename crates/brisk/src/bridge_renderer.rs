//! Renderer side of the bridge: defines `window.brisk` in internal pages only. Web pages get
//! nothing on `window`: Shield's watcher receives its capped native function as an argument,
//! and that function can do nothing but hide elements in the same frame.

use crate::bridge_browser::MESSAGE_NAME;
use brisk_core::pages::bridge_page;
use brisk_core::protocol::MAX_MESSAGE_BYTES;
use brisk_core::shield::{IDS_MESSAGE, MAX_ID_CALLS, OBSERVER_SCRIPT, PAGE_MESSAGE, RUN_MESSAGE};
use cef::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// Longest class or id string passed on from one call.
const MAX_IDS_ARG_BYTES: usize = 64 * 1024;

wrap_render_process_handler! {
    pub struct BriskRenderHandler;
    impl RenderProcessHandler {
        fn on_context_created(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            context: Option<&mut V8Context>,
        ) {
            let (Some(frame), Some(context)) = (frame, context) else { return };
            let url = CefString::from(&frame.url()).to_string();
            if bridge_page(&url).is_none() {
                if url.starts_with("https://") || url.starts_with("http://") {
                    shield_setup(frame);
                }
                return;
            }
            let Some(global) = context.global() else { return };
            let Some(mut obj) = v8_value_create_object(None, None) else { return };
            let mut handler = SendHandler::new();
            let fixed = attributes(&[
                sys::cef_v8_propertyattribute_t::V8_PROPERTY_ATTRIBUTE_READONLY,
                sys::cef_v8_propertyattribute_t::V8_PROPERTY_ATTRIBUTE_DONTDELETE,
            ]);
            let mut send = v8_value_create_function(Some(&CefString::from("send")), Some(&mut handler));
            obj.set_value_bykey(Some(&CefString::from("send")), send.as_mut(), fixed);
            let mut null = v8_value_create_null();
            obj.set_value_bykey(Some(&CefString::from("onMessage")), null.as_mut(), attributes(&[]));
            global.set_value_bykey(Some(&CefString::from("brisk")), Some(&mut obj), attributes(&[
                sys::cef_v8_propertyattribute_t::V8_PROPERTY_ATTRIBUTE_READONLY,
                sys::cef_v8_propertyattribute_t::V8_PROPERTY_ATTRIBUTE_DONTDELETE,
            ]));
        }

        fn on_process_message_received(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _source_process: ProcessId,
            message: Option<&mut ProcessMessage>,
        ) -> i32 {
            let (mut frame, mut message) = (frame, message);
            if let (Some(f), Some(m)) = (frame.as_deref_mut(), message.as_deref_mut()) {
                if CefString::from(&m.name()).to_string() == RUN_MESSAGE {
                    start_watcher(f);
                    return 1;
                }
            }
            crate::media::answer_probe(frame, message) as i32
        }
    }
}

/// Asks the browser process for this frame's hiding script.
fn shield_setup(frame: &mut Frame) {
    let mut message = process_message_create(Some(&CefString::from(PAGE_MESSAGE)));
    if let Some(msg) = message.as_mut() {
        frame.send_process_message(ProcessId::BROWSER, Some(msg));
    }
}

/// Runs the watcher in the frame's script context, handing it a fresh capped native function
/// as its argument; nothing is stored on `window`.
fn start_watcher(frame: &mut Frame) {
    let Some(context) = frame.v8_context() else { return };
    if context.enter() == 0 {
        return;
    }
    let (mut watcher, mut exception) = (None, None);
    context.eval(Some(&CefString::from(OBSERVER_SCRIPT)), None, 1, Some(&mut watcher), Some(&mut exception));
    if let Some(watcher) = watcher.filter(|w| w.is_function() != 0) {
        let mut handler = IdsHandler::new(Arc::new(AtomicU32::new(0)));
        let send = v8_value_create_function(Some(&CefString::from("send")), Some(&mut handler));
        watcher.execute_function(None, Some(&[send]));
    }
    context.exit();
}

/// The first `max` bytes of `s`, cut back to a character boundary.
fn clip(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

wrap_v8_handler! {
    struct IdsHandler {
        calls: Arc<AtomicU32>,
    }
    impl V8Handler {
        fn execute(
            &self,
            _name: Option<&CefString>,
            _object: Option<&mut V8Value>,
            arguments: Option<&[Option<V8Value>]>,
            _retval: Option<&mut Option<V8Value>>,
            _exception: Option<&mut CefString>,
        ) -> i32 {
            if self.calls.fetch_add(1, Ordering::Relaxed) >= MAX_ID_CALLS {
                return 1;
            }
            let text = |v: &Option<V8Value>| {
                v.as_ref().filter(|v| v.is_string() != 0).map(|v| CefString::from(&v.string_value()).to_string())
            };
            let Some((classes, ids)) = arguments.filter(|a| a.len() == 2).and_then(|a| Some((text(&a[0])?, text(&a[1])?))) else {
                return 1;
            };
            let frame = v8_context_get_current_context().and_then(|c| c.frame());
            let mut message = process_message_create(Some(&CefString::from(IDS_MESSAGE)));
            if let (Some(frame), Some(msg)) = (frame, message.as_mut()) {
                if let Some(args) = msg.argument_list() {
                    args.set_string(0, Some(&CefString::from(clip(&classes, MAX_IDS_ARG_BYTES))));
                    args.set_string(1, Some(&CefString::from(clip(&ids, MAX_IDS_ARG_BYTES))));
                }
                frame.send_process_message(ProcessId::BROWSER, Some(msg));
            }
            1
        }
    }
}

fn attributes(list: &[sys::cef_v8_propertyattribute_t]) -> V8Propertyattribute {
    sys::cef_v8_propertyattribute_t(list.iter().fold(0, |acc, a| acc | a.0)).into()
}

wrap_v8_handler! {
    struct SendHandler;
    impl V8Handler {
        fn execute(
            &self,
            _name: Option<&CefString>,
            _object: Option<&mut V8Value>,
            arguments: Option<&[Option<V8Value>]>,
            _retval: Option<&mut Option<V8Value>>,
            exception: Option<&mut CefString>,
        ) -> i32 {
            let json = arguments
                .filter(|a| a.len() == 1)
                .and_then(|a| a[0].as_ref())
                .filter(|v| v.is_string() != 0)
                .map(|v| CefString::from(&v.string_value()).to_string());
            let Some(json) = json else {
                if let Some(e) = exception {
                    *e = CefString::from("brisk.send expects one string");
                }
                return 1;
            };
            if json.len() > MAX_MESSAGE_BYTES {
                return 1; // dropped; the browser process would drop it too
            }
            let frame = v8_context_get_current_context().and_then(|c| c.frame());
            let mut message = process_message_create(Some(&CefString::from(MESSAGE_NAME)));
            if let (Some(frame), Some(msg)) = (frame, message.as_mut()) {
                if let Some(args) = msg.argument_list() {
                    args.set_string(0, Some(&CefString::from(json.as_str())));
                }
                frame.send_process_message(ProcessId::BROWSER, Some(msg));
            }
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_keeps_char_boundaries() {
        assert_eq!(clip("abc", 2), "ab");
        assert_eq!(clip("abc", 10), "abc");
        assert_eq!(clip("aé", 2), "a");
    }
}
