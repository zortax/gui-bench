//! The list scenario: the header of the orders over Teksilo's `ListView`, which builds only the
//! order rows in and near the window. The view takes a model of the indices of the orders in the
//! order of its rows and a fixed row height.

use teksilo::data::ListModel;
use teksilo::prelude::*;
use teksilo::widgets::*;

use super::orders::{header, row};
use super::style::fill;
use crate::dash;

/// The header and the virtualized list of `count` order rows.
#[derive(Debug)]
pub struct List {
    count: usize,
    root: Option<WidgetId>,
}

impl List {
    /// Returns the list of `count` orders.
    pub fn new(count: usize) -> Self {
        Self { count, root: None }
    }
}

impl Widget for List {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let count = self.count;
        let sorted = ctx.signal(false);
        let model = ListModel::from_vec(dash::list_order(count, false));
        // A click on the amount title sorts the indices; a row makes its order when it is built.
        let indices = model.clone();
        ctx.effect(&sorted, move |sorted| {
            indices.replace_all(dash::list_order(count, *sorted));
        });
        let rows = ListView::new(model, |_row, index: &u32, _selected| {
            Box::new(row(&dash::order(*index as usize)))
        })
        .item_height(dash::ORDER_ROW_HEIGHT);
        let content = VStack::new()
            .child(header(&sorted, 0.0))
            .child(Expand::new().child(rows));
        let root = ctx.add(ZStack::new().child(fill(dash::CARD_BG, 0.0)).child(content));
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
