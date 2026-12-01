//! The metric cards: a label, a value that follows the live tick, a delta pill and a sparkline.

use teksilo::prelude::*;
use teksilo::widgets::*;

use super::style::{FontWeight, VAlignment, card, color, fill, font, pill, sized, text};
use crate::dash::{self, Kpi};

/// Returns the row of metric cards, which share its width.
pub fn view(tick: &Signal<u64>) -> impl Widget + use<> {
    HStack::new().spacing(dash::GAP).children(
        dash::KPIS
            .iter()
            .enumerate()
            .map(|(index, kpi)| Expand::horizontal().child(metric(index, kpi, tick))),
    )
}

/// One metric card.
fn metric(index: usize, kpi: &Kpi, tick: &Signal<u64>) -> impl Widget + use<> {
    let (pill_bg, pill_text) = if kpi.up {
        (dash::UP_BG, dash::UP_TEXT)
    } else {
        (dash::DOWN_BG, dash::DOWN_TEXT)
    };
    let label = text(kpi.label, 13.0, FontWeight::REGULAR, dash::MUTED);
    let value = TextWidget::new(lit!(""))
        .text(tick.map(move |tick| dash::kpi_value(index, *tick)))
        .style(font(24.0, FontWeight::BOLD))
        .color(color(dash::TEXT))
        .single_line();
    let delta = pill(
        22.0,
        8.0,
        pill_bg,
        text(kpi.delta, 12.0, FontWeight::SEMI_BOLD, pill_text),
    );
    let texts = VStack::new()
        .child(line(22.0, label))
        .child(line(38.0, value))
        .child(delta);
    let spark = HStack::new()
        .alignment(VAlignment::Bottom)
        .spacing(dash::SPARK_STEP - dash::SPARK_BAR_WIDTH)
        .children(
            kpi.spark
                .iter()
                .map(|&height| sized(dash::SPARK_BAR_WIDTH, height, fill(dash::SPARK, 2.0))),
        );
    let inner = dash::KPI_HEIGHT - 18.0 - dash::CARD_PADDING;
    let row = HStack::new()
        .alignment(VAlignment::Top)
        .child(texts)
        .child(Spacer::new())
        .child(FixedSize::new().height(inner).child(spark));
    FixedSize::new().height(dash::KPI_HEIGHT).child(card(
        Padding::new(18.0, dash::CARD_PADDING, 0.0, dash::CARD_PADDING).child(row),
    ))
}

/// A line of a fixed height with its text at the top left.
fn line(height: f32, label: TextWidget) -> impl Widget {
    FixedSize::new()
        .height(height)
        .child(VStack::new().child(label).child(Spacer::new()))
}
