//! The live updates: while the switch of the top bar is on, a throttled frame tick advances the
//! tick that the metric cards show, and the spinner turns.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use teksilo::core::binding::BindingLevel;
use teksilo::core::frame_tick_scheduler::FrameTickSubscription;
use teksilo::prelude::*;
use teksilo::widgets::*;

use super::style::{fill, sized};
use crate::dash;

/// The live state: whether it is on, and the tick of the metric values.
#[derive(Debug, Clone)]
pub struct Live {
    /// Whether the live switch is on.
    pub on: Signal<bool>,
    /// The tick the metric cards show; 0 while live is off.
    pub tick: Signal<u64>,
}

impl Live {
    /// Live off at tick 0.
    pub fn new() -> Self {
        Self {
            on: Signal::new(false),
            tick: Signal::new(0),
        }
    }
}

/// The spinner in the space it keeps beside the live switch, and the timer of the live tick. The
/// widget builds again when the switch flips: while live is on it holds the frame tick
/// subscription and the turning square, and while it is off it holds neither.
#[derive(Debug)]
pub struct Spinner {
    live: Live,
    /// Dropping the guard ends the subscription.
    subscription: Option<FrameTickSubscription>,
    root: Option<WidgetId>,
}

impl Spinner {
    /// Returns the spinner of `live`.
    pub fn new(live: &Live) -> Self {
        Self {
            live: live.clone(),
            subscription: None,
            root: None,
        }
    }
}

impl Widget for Spinner {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        self.live
            .on
            .bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
        let side = dash::SPINNER_SIZE;
        let root = if self.live.on.get() {
            let interval = Duration::from_millis(dash::LIVE_INTERVAL_MS);
            let tick = self.live.tick.clone();
            let last = Rc::new(Cell::new(Instant::now()));
            ctx.effect(&ctx.frame_tick(), move |_| {
                let now = Instant::now();
                if now - last.get() >= interval {
                    last.set(now);
                    tick.set(tick.get() + 1);
                }
            });
            self.subscription = Some(ctx.subscribe_frame_tick_throttled(interval));
            // One full turn per period, linearly and forever.
            let angle = ctx.animated_signal(0.0);
            ctx.animate()
                .duration(Duration::from_millis(dash::SPINNER_PERIOD_MS))
                .linear()
                .looping()
                .to(&angle, std::f32::consts::TAU);
            let square = fill(dash::PRIMARY, dash::SPINNER_RADIUS);
            ctx.add(sized(
                side,
                side,
                Rotate::new(angle).child(sized(side, side, square)),
            ))
        } else {
            self.subscription = None;
            self.live.tick.set(0);
            ctx.add(sized(side, side, RectWidget::new()))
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
