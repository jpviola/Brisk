//! "Is this tab playing sound?" CEF has no playback-state callback (its audio
//! handler captures and mutes audio), so before a tab sleeps the browser asks
//! the tab's renderer, which checks the page's media elements.

use cef::*;

const PROBE: &str = "brisk.media?";
const REPLY: &str = "brisk.media";

/// Unmuted audio or video that is playing in the main frame.
const PLAYING_JS: &str = "Array.prototype.some.call(document.querySelectorAll('video,audio'), \
    function (m) { return !m.paused && !m.ended && !m.muted && m.volume > 0; })";

/// Browser process: asks a browser's main frame whether it plays sound.
pub fn send_probe(browser: &Browser) {
    let mut msg = process_message_create(Some(&CefString::from(PROBE)));
    if let (Some(frame), Some(msg)) = (browser.main_frame(), msg.as_mut()) {
        frame.send_process_message(ProcessId::RENDERER, Some(msg));
    }
}

/// Browser process: `Some(playing)` if `message` is a probe reply.
pub fn parse_reply(message: Option<&ProcessMessage>) -> Option<bool> {
    let message = message?;
    if CefString::from(&message.name()).to_string() != REPLY {
        return None;
    }
    let args = message.argument_list()?;
    Some(args.bool(0) != 0)
}

/// Renderer process: answers a probe. Returns true if `message` was one.
pub fn answer_probe(frame: Option<&mut Frame>, message: Option<&mut ProcessMessage>) -> bool {
    let Some(message) = message else { return false };
    if CefString::from(&message.name()).to_string() != PROBE {
        return false;
    }
    let Some(frame) = frame else { return true };
    let mut playing = false;
    if let Some(context) = frame.v8_context() {
        let mut retval = None;
        let mut exception = None;
        if context.eval(Some(&CefString::from(PLAYING_JS)), None, 0, Some(&mut retval), Some(&mut exception)) != 0 {
            playing = retval.is_some_and(|v| v.is_bool() != 0 && v.bool_value() != 0);
        }
    }
    let mut reply = process_message_create(Some(&CefString::from(REPLY)));
    if let Some(reply) = reply.as_mut() {
        if let Some(args) = reply.argument_list() {
            args.set_bool(0, playing as i32);
        }
        frame.send_process_message(ProcessId::BROWSER, Some(reply));
    }
    true
}
