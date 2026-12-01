//! The orders card: the column header and a `Repeater` over the model of the orders that pass the
//! status filter and the search, in the order of the data or by amount. Every shown order is a
//! real row; a row takes the hover color while the pointer is over it.

use std::rc::Rc;

use teksilo::data::ListModel;
use teksilo::prelude::*;
use teksilo::widgets::*;

use super::State;
use super::style::{
    BorderSides, FontWeight, band, card, circle, color, fill, gap, pill, sized, text, wide,
};
use crate::dash::{self, Order};

/// The widths of the order, customer, status and progress columns; the amount takes the rest.
const ORDER_WIDTH: f32 = dash::COL_CUSTOMER - dash::COL_ORDER;
const CUSTOMER_WIDTH: f32 = dash::COL_STATUS - dash::COL_CUSTOMER;
const STATUS_WIDTH: f32 = dash::COL_PROGRESS - dash::COL_STATUS;
const PROGRESS_COLUMN: f32 = 200.0;
/// The padding on the right of the amount column, from a 992 px card.
const PADDING_RIGHT: f32 = 992.0 - dash::COL_AMOUNT_END;

/// The orders card with `count` orders.
#[derive(Debug)]
pub struct Orders {
    count: usize,
    state: State,
    root: Option<WidgetId>,
}

impl Orders {
    /// Returns the card for `count` orders, filtered and sorted by `state`.
    pub fn new(count: usize, state: &State) -> Self {
        Self {
            count,
            state: state.clone(),
            root: None,
        }
    }
}

impl Widget for Orders {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let orders = dash::orders(self.count);
        let model = ListModel::from_vec(orders.clone());
        // A change of a filter, the search or the sorting gives the model the orders to show;
        // the model keeps the ones that stay.
        let state = self.state.clone();
        let shown_model = model.clone();
        let apply: Rc<dyn Fn()> = Rc::new(move || {
            let shown = state.shown();
            let search = state.search.get();
            let passing = orders
                .iter()
                .filter(|order| dash::visible(order, &shown, &search))
                .cloned()
                .collect();
            let arranged = dash::arranged(passing, state.sorted.get());
            shown_model.reconcile_by_key(arranged, |order| order.number);
        });
        for shown in &self.state.shown {
            let apply = apply.clone();
            ctx.effect(shown, move |_| apply());
        }
        let on_search = apply.clone();
        ctx.effect(&self.state.search, move |_| on_search());
        ctx.effect(&self.state.sorted, move |_| apply());

        let rows = Repeater::new(model, |order: &Order| Box::new(row(order)));
        let header = header(&self.state.sorted, dash::CARD_RADIUS);
        let root = ctx.add(card(VStack::new().child(header).child(rows)));
        self.root = Some(root);
        vec![root]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.root
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }
}

/// The header with the column titles; its top corners take `radius`. A click on the amount title
/// flips `sorted`; the title is in the primary color while the orders are sorted.
pub fn header(sorted: &Signal<bool>, radius: f32) -> impl Widget + use<> {
    let title = |k: usize| text(dash::COLUMNS[k], 12.0, FontWeight::SEMI_BOLD, dash::MUTED);
    let amount = title(dash::SORT_COLUMN)
        .color(sorted.map(|sorted| color(if *sorted { dash::PRIMARY } else { dash::MUTED })));
    let flip = sorted.clone();
    let amount = sized(
        dash::SORT_WIDTH,
        dash::TABLE_HEADER_HEIGHT,
        HStack::new().child(Spacer::new()).child(amount),
    )
    .on_tap(move |_event, _ctx| flip.set(!flip.get()));
    let background = RectWidget::new()
        .background(color(dash::TABLE_HEADER_BG))
        .corner_radius(CornerRadius {
            top_left: radius,
            top_right: radius,
            bottom_left: 0.0,
            bottom_right: 0.0,
        })
        .border_sides(Some(BorderSides::bottom(1.0)))
        .border_color(color(dash::RULE));
    let cells = cells(title(0), title(1), title(2), title(3), amount);
    band(
        dash::TABLE_HEADER_HEIGHT,
        ZStack::new().child(background).child(cells),
    )
}

/// One order row.
pub fn row(order: &Order) -> impl Widget + use<> {
    let number = text(
        order.number_text(),
        dash::FONT_SIZE,
        FontWeight::REGULAR,
        dash::MUTED,
    );
    let customer = HStack::new()
        .spacing(40.0 - dash::AVATAR)
        .child(circle(dash::AVATAR, order.avatar, &order.initials, 11.0))
        .child(text(
            &order.customer,
            dash::FONT_SIZE,
            FontWeight::REGULAR,
            dash::TEXT,
        ));
    let (pill_bg, pill_text) = order.status.colors();
    let status = pill(
        22.0,
        10.0,
        pill_bg,
        text(order.status.label(), 12.0, FontWeight::SEMI_BOLD, pill_text),
    );
    let radius = dash::PROGRESS_HEIGHT / 2.0;
    let filled = dash::PROGRESS_WIDTH * order.progress as f32 / 100.0;
    let progress = sized(
        dash::PROGRESS_WIDTH,
        dash::PROGRESS_HEIGHT,
        ZStack::new().child(fill(dash::TRACK, radius)).child(
            HStack::new()
                .child(sized(
                    filled,
                    dash::PROGRESS_HEIGHT,
                    fill(dash::PRIMARY, radius),
                ))
                .child(Spacer::new()),
        ),
    );
    let amount = text(
        order.amount(),
        dash::FONT_SIZE,
        FontWeight::SEMI_BOLD,
        dash::TEXT,
    );
    let hovered = Signal::new(false);
    let background = RectWidget::new()
        .background(hovered.map(|hovered| {
            color(if *hovered {
                dash::ROW_HOVER
            } else {
                dash::CARD_BG
            })
        }))
        .border_sides(Some(BorderSides::bottom(1.0)))
        .border_color(color(dash::ROW_RULE));
    band(
        dash::ORDER_ROW_HEIGHT,
        ZStack::new()
            .child(background)
            .child(cells(number, customer, status, progress, amount)),
    )
    .on_hover(move |entered, _ctx| hovered.set(entered))
}

/// Lays out the five cells of a header or row in their columns.
fn cells(
    order: impl IntoTeksiChild,
    customer: impl IntoTeksiChild,
    status: impl IntoTeksiChild,
    progress: impl IntoTeksiChild,
    amount: impl IntoTeksiChild,
) -> HStack {
    teksu!(HStack {
        gap(dash::COL_ORDER, 0.0)
        column(ORDER_WIDTH, order)
        column(CUSTOMER_WIDTH, customer)
        column(STATUS_WIDTH, status)
        column(PROGRESS_COLUMN, progress)
        Spacer()
        child: amount
        gap(PADDING_RIGHT, 0.0)
    })
}

/// A column of a fixed width with its cell at the left.
fn column(width: f32, cell: impl IntoTeksiChild) -> FixedSize {
    wide(width, HStack::new().child(cell).child(Spacer::new()))
}
