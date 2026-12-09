//! PICABIA (PIC3.4): the Contextual Task Bar's Modifiers button. `canvas::task_bar` shows it with
//! [`button`] at the end of the bar's body, after the chips, on every object selection that takes
//! modifiers (not with the Artboard tool), when it fits the bar's current row beside the framework's
//! More Options button (which follows it): in a canvas too narrow for that it stays out, so it never
//! adds a row to upstream's bar; Object › Modifiers and Properties still reach the modifiers there.
//! It opens the grouped Add Modifier menu (`super::add_menu`); when a selected object has
//! modifiers the menu starts with Show Modifiers (the Properties panel's section, opened and
//! scrolled to), Apply Modifiers and Remove All Modifiers.

use craft::ui::buttons::IconButton;
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::display::Divider;
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::access::PopupKind;
use craft::ui::runtime::env::Env;
use egui::Ui;
use serde_json::json;

use crate::VectorcraftApp;

/// The Modifiers button and its menu, for a selection that takes modifiers (not on artboards).
pub fn button(app: &mut VectorcraftApp, ui: &mut Ui) {
    if app.session.tool_id() == "artboard" || !fits_row(ui) {
        return;
    }
    let Some((_, stacked)) = super::properties::offer(app, ui.ctx()) else { return };
    let opener = IconButton::new(IconSpec::glyph(&super::add_menu::ModifiersGlyph)).label(tl!("Modifiers")).popup(PopupKind::Menu).show(ui);
    Menu::new(tl!("Modifiers")).opened_by(&opener.response, Trigger::Press).show(ui, |ui, _| {
        if stacked {
            if MenuItem::new(tl!("Show Modifiers")).show(ui).ran {
                super::properties::reveal(app);
            }
            for (label, cmd) in [(tl!("Apply Modifiers"), "modifier.apply"), (tl!("Remove All Modifiers"), "modifier.remove_all")] {
                if MenuItem::new(label).show(ui).ran
                    && let Err(e) = app.run(cmd, json!({}))
                {
                    app.ui.status = e;
                }
            }
            Divider::horizontal().show(ui);
        }
        super::add_menu::items(app, ui);
    });
}

/// Whether the button and the More Options button after it (both icon buttons a control high and
/// wide, a member gap apart) fit what is left of the bar's current row. In a sweep without a bound
/// the room is unbounded, and they fit.
fn fits_row(ui: &Ui) -> bool {
    let side = Env::of(ui).tokens.size.control.md;
    ui.available_size_before_wrap().x >= side + ui.spacing().item_spacing.x + side
}
