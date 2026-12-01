//! The messages page: a feed of message cards with wrapping text.

use teksilo::prelude::*;
use teksilo::widgets::*;

use super::style::{FontWeight, VAlignment, card, circle, color, font, gap, text};
use crate::dash::{self, Message};

/// Returns the feed of `count` message cards.
pub fn view(count: usize) -> impl Widget {
    Padding::uniform(dash::CONTENT_PADDING).child(
        VStack::new()
            .spacing(dash::MESSAGE_GAP)
            .children(dash::messages(count).iter().map(message)),
    )
}

/// One message card: the avatar, and beside it the author and the time over the body.
fn message(message: &Message) -> impl Widget + use<> {
    let mut body_font = font(dash::FONT_SIZE, FontWeight::REGULAR);
    body_font.line_height = dash::MESSAGE_LINE / dash::FONT_SIZE;
    let body = TextWidget::new(lit!(message.body.clone()))
        .style(body_font)
        .color(color(dash::TEXT));
    card(teksu!(
        Padding::symmetric(dash::MESSAGE_PADDING.0, dash::MESSAGE_PADDING.1) {
            HStack {
                alignment: VAlignment::Top
                circle(dash::MESSAGE_AVATAR, message.avatar, &message.initials, 13.0)
                gap(dash::MESSAGE_TEXT_X - dash::MESSAGE_PADDING.1 - dash::MESSAGE_AVATAR, 0.0)
                Expand::horizontal() {
                    VStack {
                        FixedSize {
                            height: dash::MESSAGE_LINE
                            HStack {
                                spacing: 8.0
                                text(&message.author, dash::FONT_SIZE, FontWeight::SEMI_BOLD, dash::TEXT)
                                text(&message.time, 13.0, FontWeight::REGULAR, dash::MUTED)
                                Spacer()
                            }
                        }
                        child: body
                    }
                }
            }
        }
    ))
}
