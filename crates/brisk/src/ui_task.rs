//! Running a closure on CEF's UI thread from any thread.

use cef::*;
use std::sync::{Arc, Mutex};

type UiTask = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

wrap_task! {
    struct RunOnUi {
        f: UiTask,
    }
    impl Task {
        fn execute(&self) {
            let f = self.f.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(f) = f {
                f();
            }
        }
    }
}

/// Runs `f` on the UI thread, after `delay_ms` when it is above 0.
pub(crate) fn post_ui(delay_ms: i64, f: impl FnOnce() + Send + 'static) {
    let mut task = RunOnUi::new(Arc::new(Mutex::new(Some(Box::new(f)))));
    if delay_ms > 0 {
        post_delayed_task(ThreadId::UI, Some(&mut task), delay_ms);
    } else {
        post_task(ThreadId::UI, Some(&mut task));
    }
}
