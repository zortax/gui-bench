//! The chart card: the title, the segmented control that picks the series, and the plot with its
//! grid lines and bars. With compare on, every slot also shows the bar of the previous period.

use teksilo::prelude::*;
use teksilo::widgets::*;

use super::State;
use super::style::{FontWeight, VAlignment, card, color, fill, gap, sized, text};
use crate::dash;

/// The space between the header and the plot.
const HEADER_GAP: f32 = 24.0;
/// The height of the plot.
const PLOT_HEIGHT: f32 = dash::PLOT_BOTTOM - dash::PLOT_TOP;

/// Returns the chart card, which takes the width the filter card leaves.
pub fn view(state: &State) -> impl Widget + use<> {
    let title = text(
        dash::CHART_TITLE,
        dash::TITLE_FONT,
        FontWeight::SEMI_BOLD,
        dash::TEXT,
    );
    let segments = SegmentedControl::indexed(state.series.clone())
        .segments(dash::SEGMENTS.iter().map(|label| lit!(*label)));
    let header = HStack::new()
        .alignment(VAlignment::Top)
        .child(Padding::new(4.0, 0.0, 0.0, 0.0).child(title))
        .child(Spacer::new())
        .child(segments);
    let content = VStack::new()
        .spacing(HEADER_GAP)
        .child(header)
        .child(plot(state));
    Expand::horizontal().child(
        FixedSize::new().height(dash::ROW2_HEIGHT).child(card(
            Padding::new(
                16.0,
                dash::CARD_PADDING,
                dash::CARD_PADDING,
                dash::CARD_PADDING,
            )
            .child(content),
        )),
    )
}

/// The plot: the grid lines behind the slots of the bars.
fn plot(state: &State) -> impl Widget + use<> {
    let mut grid = VStack::new();
    let mut above = dash::PLOT_TOP;
    for y in dash::GRID_LINES {
        grid = grid
            .child(gap(0.0, y - above))
            .child(Expand::horizontal().child(sized(0.0, 1.0, fill(dash::GRID, 0.0))));
        above = y + 1.0;
    }
    grid = grid.child(Spacer::new());
    let bars = HStack::new()
        .children((0..dash::CHART_BARS).map(|i| slot(i, state)))
        .child(Spacer::new());
    FixedSize::new()
        .height(PLOT_HEIGHT)
        .child(ZStack::new().child(grid).child(bars))
}

/// One slot: the bar of the shown series, and beside it the previous period while compare is on.
fn slot(i: usize, state: &State) -> impl Widget + use<> {
    let compare = &state.compare;
    let left = compare.map(|on| if *on { 3.0 } else { 4.0 });
    let previous_width = compare.map(|on| if *on { 10.0 } else { 0.0 });
    let previous_height = state
        .series
        .map(move |series| dash::previous_height(*series, i));
    let current_width = compare.map(|on| if *on { 8.0 } else { 17.0 });
    let current_height = state.series.map(move |series| dash::bar_height(*series, i));
    // The previous bar keeps 2 px free on its right.
    let previous = FixedSize::new()
        .width(previous_width)
        .height(previous_height)
        .child(Padding::new(0.0, 2.0, 0.0, 0.0).child(bar(dash::BAR_PREVIOUS)));
    let current = FixedSize::new()
        .width(current_width)
        .height(current_height)
        .child(bar(dash::BAR));
    let row = HStack::new()
        .alignment(VAlignment::Bottom)
        .child(
            FixedSize::new()
                .width(left)
                .height(0.0)
                .child(RectWidget::new()),
        )
        .child(previous)
        .child(current)
        .child(Spacer::new());
    sized(dash::CHART_SLOT, PLOT_HEIGHT, row)
}

/// A bar with round top corners.
fn bar(hex: u32) -> RectWidget {
    RectWidget::new()
        .background(color(hex))
        .corner_radius(CornerRadius {
            top_left: 4.0,
            top_right: 4.0,
            bottom_left: 0.0,
            bottom_right: 0.0,
        })
}
