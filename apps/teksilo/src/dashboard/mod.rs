//! The app scenario: a sidebar with nav, a top bar with the search, the live switch and the
//! export menu, and one scroll area with the page of the active nav item: the overview (the
//! metric cards, the chart and filter cards and the orders table), the messages feed, or an empty
//! page (`apps/shared/dashboard.rs`). The state lives in Teksilo signals that the widgets bind;
//! the scroll area scrolls as Teksilo's does by default.

mod chart;
mod filters;
mod kpis;
pub mod list;
mod live;
mod messages;
mod orders;
mod sidebar;
pub mod style;
mod topbar;

use teksilo::core::binding::BindingLevel;
use teksilo::prelude::*;
use teksilo::widgets::*;

use crate::dash::{self, Page};
use live::Live;
use style::{FontWeight, fill, gap, sized, text};

/// The state of the controls, shared by the parts that read or write it.
#[derive(Debug, Clone)]
pub struct State {
    /// The active nav item.
    nav: Signal<usize>,
    /// The text of the search input.
    search: Signal<String>,
    /// The chart series, an index of `SEGMENTS`.
    series: Signal<usize>,
    /// The compare switch.
    compare: Signal<bool>,
    /// The status checkboxes, in the order of `Status::ALL`.
    shown: [Signal<bool>; 4],
    /// Whether the orders are sorted by amount.
    sorted: Signal<bool>,
    /// The live updates.
    live: Live,
}

impl State {
    fn new() -> Self {
        Self {
            nav: Signal::new(0),
            search: Signal::new(String::new()),
            series: Signal::new(0),
            compare: Signal::new(false),
            shown: std::array::from_fn(|_| Signal::new(true)),
            sorted: Signal::new(false),
            live: Live::new(),
        }
    }

    /// Returns the status filter.
    fn shown(&self) -> [bool; 4] {
        std::array::from_fn(|k| self.shown[k].get())
    }

    /// The Reset button: every status checked, compare off, the first series, no search, no
    /// sorting.
    fn reset(&self) {
        for shown in &self.shown {
            shown.set(true);
        }
        self.compare.set(false);
        self.series.set(0);
        self.search.set(String::new());
        self.sorted.set(false);
    }
}

/// Returns the window content with `count` orders and `count` messages.
pub fn view(count: usize) -> impl Widget {
    Root {
        count,
        focus: None,
        root: None,
    }
}

/// The window content: the sidebar, the top bar and the scroll area with the page.
///
/// It also keeps the search input without the focus at startup. At Teksilo 0.30.0 a `TextInput`
/// gives itself as the initial focus of any window that holds it, so the root gives another
/// target first: an empty box of no size. Fixed in Teksilo commit `1e4dc9b`, after 0.30.0: drop
/// the box with the first release that has it.
#[derive(Debug)]
struct Root {
    count: usize,
    focus: Option<WidgetId>,
    root: Option<WidgetId>,
}

impl Widget for Root {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let state = State::new();
        let count = self.count;
        let focus = ctx.add(RectWidget::new().focusable(true));
        let root = teksu!(ctx => HStack {
            sized(0.0, 0.0, focus)
            sidebar::view(&state)
            Expand {
                VStack {
                    topbar::view(&state)
                    Expand {
                        ZStack {
                            fill(dash::PAGE_BG, 0.0)
                            ScrollArea { Content(count, &state) }
                        }
                    }
                }
            }
        });
        self.focus = Some(focus);
        self.root = Some(root);
        vec![root]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.root
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn initial_focus_hint(&self) -> Option<WidgetId> {
        self.focus
    }
}

/// The page of the active nav item. The widget builds again when the nav item names another
/// page: it drops the widgets of the old page and builds the new one.
#[derive(Debug)]
struct Content {
    count: usize,
    state: State,
    page: Signal<Page>,
    root: Option<WidgetId>,
}

impl Content {
    fn new(count: usize, state: &State) -> Self {
        Self {
            count,
            state: state.clone(),
            page: state.nav.map(|nav| dash::page(*nav)),
            root: None,
        }
    }
}

impl Widget for Content {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.page
            .bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
        let root = match self.page.get() {
            Page::Overview => ctx.add(overview(self.count, &self.state)),
            Page::Messages => ctx.add(messages::view(self.count)),
            Page::Empty => ctx.add(empty()),
        };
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

/// The overview: the metric cards, the chart and filter cards, and the orders.
fn overview(count: usize, state: &State) -> impl Widget + use<> {
    teksu!(Padding::uniform(dash::CONTENT_PADDING) {
        VStack {
            spacing: dash::GAP
            kpis::view(&state.live.tick)
            HStack {
                spacing: dash::GAP
                chart::view(state)
                filters::view(state)
            }
            orders::Orders::new(count, state)
        }
    })
}

/// The empty page: its label, centered across the content.
fn empty() -> impl Widget {
    let label = text(
        dash::EMPTY_LABEL,
        dash::FONT_SIZE,
        FontWeight::REGULAR,
        dash::MUTED,
    );
    teksu!(VStack {
        gap(0.0, dash::EMPTY_TOP)
        HStack {
            Spacer()
            child: label
            Spacer()
        }
    })
}
