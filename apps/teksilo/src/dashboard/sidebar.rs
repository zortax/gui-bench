//! The sidebar: the brand, the nav items and the user. A nav item takes the hover color while
//! the pointer is over it and it is not active; a click makes it active.

use teksilo::prelude::*;
use teksilo::widgets::*;

use super::State;
use super::style::{FontWeight, VAlignment, circle, color, fill, gap, pill, sized, text};
use crate::dash;

const WHITE: u32 = 0xffffff;

/// Returns the sidebar.
pub fn view(state: &State) -> impl Widget + use<> {
    teksu!(Expand::vertical() {
        FixedSize {
            width: dash::SIDEBAR_WIDTH
            ZStack {
                fill(dash::SIDEBAR_BG, 0.0)
                VStack {
                    brand()
                    gap(0.0, dash::NAV_TOP - dash::TOPBAR_HEIGHT)
                    Padding::symmetric(0.0, dash::NAV_X) {
                        VStack {
                            spacing: dash::NAV_STRIDE - dash::NAV_HEIGHT
                            for i in 0..dash::NAV_ITEMS.len() {
                                nav_item(i, state)
                            }
                        }
                    }
                    Spacer()
                    user()
                }
            }
        }
    })
}

/// The logo and the app name, in a row as tall as the top bar.
fn brand() -> impl Widget {
    let row = teksu!(HStack {
        spacing: 12.0
        gap(8.0, 0.0)
        sized(dash::LOGO_SIZE, dash::LOGO_SIZE, fill(dash::LOGO, dash::LOGO_RADIUS))
        text(dash::APP_NAME, dash::TITLE_FONT, FontWeight::SEMI_BOLD, WHITE)
        Spacer()
    });
    sized(dash::SIDEBAR_WIDTH, dash::TOPBAR_HEIGHT, row)
}

/// One nav item: its icon, its label and, for the messages, the badge.
fn nav_item(i: usize, state: &State) -> impl Widget + use<> {
    let active = state.nav.map(move |nav| *nav == i);
    let hovered = Signal::new(false);
    let background = active
        .zip(&hovered)
        .map(|(active, hovered)| match (active, hovered) {
            (true, _) => color(dash::NAV_ACTIVE),
            (false, true) => color(dash::NAV_HOVER),
            (false, false) => color(dash::SIDEBAR_BG),
        });
    let icon = RectWidget::new()
        .background(active.map(|active| {
            color(if *active {
                dash::NAV_ICON_ACTIVE
            } else {
                dash::NAV_ICON_COLOR
            })
        }))
        .corner_radius(CornerRadius::uniform(4.0));
    let label = text(
        dash::NAV_ITEMS[i],
        dash::FONT_SIZE,
        FontWeight::REGULAR,
        WHITE,
    )
    .color(active.map(|active| color(if *active { WHITE } else { dash::SIDEBAR_TEXT })));
    let badge = (i == dash::BADGE_ITEM).then(|| {
        let count = text(
            dash::BADGE_COUNT.to_string(),
            12.0,
            FontWeight::SEMI_BOLD,
            WHITE,
        );
        pill(20.0, 7.0, dash::BADGE_BG, count)
    });
    let nav = state.nav.clone();
    let item = teksu!(ZStack {
        RectWidget {
            background: background
            corner_radius: CornerRadius::uniform(dash::NAV_RADIUS)
        }
        HStack {
            spacing: 12.0
            gap(4.0, 0.0)
            sized(dash::NAV_ICON, dash::NAV_ICON, icon)
            child: label
            Spacer()
            child_opt: badge
            gap(0.0, 0.0)
        }
    });
    sized(dash::NAV_WIDTH, dash::NAV_HEIGHT, item)
        .on_hover(move |entered, _ctx| hovered.set(entered))
        .on_tap(move |_event, _ctx| nav.set(i))
}

/// The user at the bottom, under a rule.
fn user() -> impl Widget {
    let row = teksu!(HStack {
        alignment: VAlignment::Top
        spacing: 12.0
        gap(8.0, 0.0)
        circle(dash::USER_AVATAR, dash::USER_COLOR, dash::USER_INITIALS, 12.0)
        VStack {
            spacing: 2.0
            text(dash::USER_NAME, dash::FONT_SIZE, FontWeight::REGULAR, WHITE)
            text(dash::USER_ROLE, 12.0, FontWeight::REGULAR, dash::SIDEBAR_MUTED)
        }
        Spacer()
    });
    let below = dash::WINDOW.1 - dash::USER_RULE_Y - 1.0;
    VStack::new()
        .child(sized(
            dash::SIDEBAR_WIDTH,
            1.0,
            fill(dash::SIDEBAR_RULE, 0.0),
        ))
        .child(sized(
            dash::SIDEBAR_WIDTH,
            below,
            Padding::new(740.0 - dash::USER_RULE_Y - 1.0, 0.0, 0.0, 0.0).child(row),
        ))
}
