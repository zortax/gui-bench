//! The top bar: the title of the active nav item, the search input, the live switch with its
//! spinner, the export button and the avatar.

use teksilo::prelude::*;
use teksilo::widgets::*;

use super::State;
use super::live::Spinner;
use super::style::{BorderSides, FontWeight, band, circle, color, font, gap, sized};
use crate::dash;

/// Returns the top bar.
pub fn view(state: &State) -> impl Widget + use<> {
    let title = TextWidget::new(lit!(""))
        .text(state.nav.map(|nav| dash::NAV_ITEMS[*nav].to_owned()))
        .style(font(dash::TITLE_FONT + 4.0, FontWeight::SEMI_BOLD))
        .color(color(dash::TEXT))
        .single_line();
    let search = TextInput::new(state.search.clone())
        .placeholder(lit!(dash::SEARCH_PLACEHOLDER))
        .label(lit!(dash::SEARCH_PLACEHOLDER));
    // The switch shows no label of its own; assistive technology reads this one.
    let live = Toggle::new(state.live.on.clone())
        .labelled_externally()
        .access_label_literal(dash::LIVE_LABEL);
    let menu = MenuList::new().items(
        dash::MENU_ITEMS
            .iter()
            .map(|label| MenuItem::new(lit!(*label))),
    );
    let export =
        PopoverButton::new(Button::new(lit!(dash::EXPORT_LABEL)).variant(ButtonVariant::Filled))
            .content(menu)
            .bare();
    let row = teksu!(HStack {
        gap(dash::CONTENT_PADDING, 0.0)
        child: title
        Spacer()
        sized(dash::SEARCH_WIDTH, dash::CONTROL_HEIGHT, search)
        gap(dash::LIVE_X - dash::SEARCH_X - dash::SEARCH_WIDTH, 0.0)
        sized(dash::SWITCH_WIDTH, dash::SWITCH_HEIGHT, live)
        gap(dash::SPINNER_X - dash::LIVE_X - dash::SWITCH_WIDTH, 0.0)
        Spinner(&state.live)
        gap(dash::EXPORT_X - dash::SPINNER_X - dash::SPINNER_SIZE, 0.0)
        sized(dash::EXPORT_WIDTH, dash::CONTROL_HEIGHT, export)
        gap(dash::TOPBAR_AVATAR_X - dash::EXPORT_X - dash::EXPORT_WIDTH, 0.0)
        circle(dash::CONTROL_HEIGHT, dash::USER_COLOR, dash::USER_INITIALS, 13.0)
        gap(dash::CONTENT_PADDING, 0.0)
    });
    let background = RectWidget::new()
        .background(color(dash::TOPBAR_BG))
        .border_sides(Some(BorderSides::bottom(1.0)))
        .border_color(color(dash::RULE));
    band(
        dash::TOPBAR_HEIGHT,
        ZStack::new().child(background).child(row),
    )
}
