//! The list scenario: the header of the orders over freya's `VirtualScrollView`, which builds
//! only the order rows in the viewport.

use freya::prelude::*;

use crate::dashboard::orders::{OrderRow, OrdersHead};
use crate::dashboard::{color, root, spec};

/// The virtual order list with an amount header that toggles sorting.
pub struct OrderList {
    pub count: usize,
}

impl App for OrderList {
    fn render(&self) -> impl IntoElement {
        let count = self.count;
        let sorted = use_state(|| false);
        let order = use_memo(move || spec::list_order(count, sorted()));

        root()
            .background(color(spec::CARD_BG))
            .child(OrdersHead {
                sorted,
                rounded: false,
            })
            .child(
                VirtualScrollView::new(move |item: VirtualItem, _| {
                    let order_index = order.read()[item.index] as usize;
                    OrderRow::new(spec::order(order_index))
                        .key(item.index)
                        .into()
                })
                .length(count)
                .item_size(spec::ORDER_ROW_HEIGHT),
            )
    }
}
