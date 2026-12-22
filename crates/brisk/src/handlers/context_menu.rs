//! Right-click menu: no View page source (DevTools stays unreachable).

use cef::*;

wrap_context_menu_handler! {
    pub struct BriskContextMenu {}
    impl ContextMenuHandler {
        fn on_before_context_menu(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _params: Option<&mut ContextMenuParams>,
            model: Option<&mut MenuModel>,
        ) {
            if let Some(model) = model {
                model.remove(sys::cef_menu_id_t::MENU_ID_VIEW_SOURCE as i32);
            }
        }
    }
}
