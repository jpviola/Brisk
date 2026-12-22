//! Renderer side of the bridge: defines `window.brisk` in internal pages only.

use crate::bridge_browser::MESSAGE_NAME;
use brisk_core::pages::bridge_page;
use brisk_core::protocol::MAX_MESSAGE_BYTES;
use cef::*;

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
            crate::media::answer_probe(frame, message) as i32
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
