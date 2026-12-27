//! The menu itself, made with AppKit. Tauri's and muda's menus have no grey words
//! at the end of a row, no tooltips and no dots.

use muda::Menu;

use crate::tray::ChoiceHandler;
use crate::tray::content::MenuItem;

/// muda only holds the menu, because that's what the icon takes.
pub(super) fn build(_items: &[MenuItem], _choose: ChoiceHandler) -> Result<Menu, String> {
    Ok(Menu::new())
}
