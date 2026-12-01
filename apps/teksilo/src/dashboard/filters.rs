//! The filter card: the status checkboxes, the compare switch and the buttons.

use teksilo::prelude::*;
use teksilo::widgets::*;

use super::State;
use super::style::{FontWeight, band, card, gap, sized, text};
use crate::dash::{self, Status};

/// The top of the card in the window.
const CARD_TOP: f32 = dash::TABLE_TOP - dash::GAP - dash::ROW2_HEIGHT;

/// Returns the filter card.
pub fn view(state: &State) -> impl Widget + use<> {
    let title = text(
        dash::FILTERS_TITLE,
        dash::TITLE_FONT,
        FontWeight::SEMI_BOLD,
        dash::TEXT,
    );
    let title = FixedSize::new()
        .height(dash::CHECK_TOP - CARD_TOP - dash::CARD_PADDING)
        .child(VStack::new().child(title).child(Spacer::new()));
    let checks = VStack::new().children(Status::ALL.iter().enumerate().map(|(k, status)| {
        let check = Checkbox::new(state.shown[k].clone()).label(lit!(status.label()));
        FixedSize::new()
            .height(dash::CHECK_STRIDE)
            .child(HStack::new().child(check).child(Spacer::new()))
    }));
    // The text beside the switch is its label; assistive technology reads the same words.
    let toggle = Toggle::new(state.compare.clone())
        .labelled_externally()
        .access_label_literal(dash::COMPARE_LABEL);
    let compare = teksu!(HStack {
        text(dash::COMPARE_LABEL, dash::FONT_SIZE, FontWeight::REGULAR, dash::TEXT)
        Spacer()
        child: toggle
    });
    let reset = {
        let state = state.clone();
        Button::new(lit!(dash::RESET_LABEL))
            .variant(ButtonVariant::Outlined)
            .on_activate_fn(move |_ctx| state.reset())
    };
    let apply = Button::new(lit!(dash::APPLY_LABEL)).variant(ButtonVariant::Filled);
    let content = teksu!(VStack {
        child: title
        child: checks
        gap(0.0, dash::COMPARE_Y - dash::CHECK_TOP - 4.0 * dash::CHECK_STRIDE)
        band(28.0, compare)
        Spacer()
        HStack {
            spacing: dash::APPLY_X - dash::RESET_X - dash::BUTTON_WIDTH
            Spacer()
            sized(dash::BUTTON_WIDTH, dash::CONTROL_HEIGHT, reset)
            sized(dash::BUTTON_WIDTH, dash::CONTROL_HEIGHT, apply)
        }
    });
    sized(
        dash::FILTERS_WIDTH,
        dash::ROW2_HEIGHT,
        card(Padding::uniform(dash::CARD_PADDING).child(content)),
    )
}
