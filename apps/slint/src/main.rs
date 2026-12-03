#[path = "../../shared/cli.rs"]
mod cli;
#[path = "../../shared/dashboard.rs"]
mod dashboard;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use cli::Scenario;
use dashboard::{
    arranged, bar_height, kpi_value, list_order, messages, order, orders, page, previous_height,
    visible, CHART_BARS, KPIS, KPI_COUNT, LIVE_INTERVAL_MS, PAGE_TITLE, SPINNER_PERIOD_MS,
};
use slint::{Color, ModelRc, SharedString, Timer, TimerMode, VecModel};

slint::include_modules!();

fn rgb(hex: u32) -> Color {
    Color::from_rgb_u8(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}

fn to_order_item(o: &dashboard::Order) -> OrderItem {
    let (bg, fg) = o.status.colors();
    OrderItem {
        number_text: SharedString::from(o.number_text()),
        customer: SharedString::from(&o.customer),
        initials: SharedString::from(&o.initials),
        avatar_color: rgb(o.avatar),
        status_label: SharedString::from(o.status.label()),
        status_bg: rgb(bg),
        status_fg: rgb(fg),
        progress: o.progress as f32 / 100.0,
        amount: SharedString::from(o.amount()),
    }
}

fn build_kpis(tick: u64) -> ModelRc<KpiItem> {
    let items: Vec<KpiItem> = (0..KPI_COUNT)
        .map(|k| {
            let spec = &KPIS[k];
            KpiItem {
                label: SharedString::from(spec.label),
                value: SharedString::from(kpi_value(k, tick)),
                delta: SharedString::from(spec.delta),
                up: spec.up,
                b0: spec.spark[0],
                b1: spec.spark[1],
                b2: spec.spark[2],
                b3: spec.spark[3],
                b4: spec.spark[4],
                b5: spec.spark[5],
                b6: spec.spark[6],
                b7: spec.spark[7],
                b8: spec.spark[8],
                b9: spec.spark[9],
                b10: spec.spark[10],
                b11: spec.spark[11],
            }
        })
        .collect();
    ModelRc::new(VecModel::from(items))
}

fn build_chart_bars(series: usize) -> ModelRc<ChartBar> {
    let bars: Vec<ChartBar> = (0..CHART_BARS)
        .map(|i| ChartBar {
            height: bar_height(series, i),
            prev_height: previous_height(series, i),
        })
        .collect();
    ModelRc::new(VecModel::from(bars))
}

struct AppState {
    all_orders: Vec<dashboard::Order>,
    shown: [bool; 4],
    search: String,
    sorted: bool,
    live_tick: u64,
    live_start: Option<Instant>,
}

impl AppState {
    fn filtered_order_items(&self) -> ModelRc<OrderItem> {
        let filtered: Vec<dashboard::Order> = self
            .all_orders
            .iter()
            .filter(|o| visible(o, &self.shown, &self.search))
            .cloned()
            .collect();
        let arranged_orders = arranged(filtered, self.sorted);
        let items: Vec<OrderItem> = arranged_orders.iter().map(to_order_item).collect();
        ModelRc::new(VecModel::from(items))
    }
}

fn main() {
    let scenario = cli::from_env("slint-bench");
    let ui = AppWindow::new().expect("failed to create Slint window");
    //ui.window().set_title(scenario.title());
    ui.set_window_title(scenario.title().into());


    match scenario {
        Scenario::List { count } => {
            ui.set_is_list_scenario(true);
            let build_list = move |sorted: bool| -> ModelRc<OrderItem> {
                let indices = list_order(count, sorted);
                let items: Vec<OrderItem> = indices
                    .into_iter()
                    .map(|idx| to_order_item(&order(idx as usize)))
                    .collect();
                ModelRc::new(VecModel::from(items))
            };

            ui.set_visible_orders(build_list(false));

            let ui_weak = ui.as_weak();
            ui.on_sort_clicked(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    let sorted = ui.get_sort_desc();
                    ui.set_visible_orders(build_list(sorted));
                }
            });
        }
        Scenario::App { count } => {
            ui.set_is_list_scenario(false);
            ui.set_kpis(build_kpis(0));
            ui.set_chart_bars(build_chart_bars(0));

            let msg_items: Vec<MessageItem> = messages(count)
                .into_iter()
                .map(|m| MessageItem {
                    author: SharedString::from(m.author),
                    initials: SharedString::from(m.initials),
                    avatar_color: rgb(m.avatar),
                    time: SharedString::from(m.time),
                    body: SharedString::from(m.body),
                })
                .collect();
            ui.set_messages(ModelRc::new(VecModel::from(msg_items)));

            let state = Rc::new(RefCell::new(AppState {
                all_orders: orders(count),
                shown: [true; 4],
                search: String::new(),
                sorted: false,
                live_tick: 0,
                live_start: None,
            }));

            ui.set_visible_orders(state.borrow().filtered_order_items());

            {
                let ui_weak = ui.as_weak();
                ui.on_nav_selected(move |idx| {
                    if let Some(ui) = ui_weak.upgrade() {
                        let p = match page(idx as usize) {
                            dashboard::Page::Overview => 0,
                            dashboard::Page::Messages => 1,
                            dashboard::Page::Empty => 2,
                        };
                        ui.set_active_page(p);
                    }
                });
            }

            {
                let ui_weak = ui.as_weak();
                ui.on_segment_selected(move |seg| {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_chart_bars(build_chart_bars(seg as usize));
                    }
                });
            }

            {
                let ui_weak = ui.as_weak();
                let state = state.clone();
                ui.on_search_changed(move |text| {
                    let mut st = state.borrow_mut();
                    st.search = text.to_string();
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_visible_orders(st.filtered_order_items());
                    }
                });
            }

            {
                let ui_weak = ui.as_weak();
                let state = state.clone();
                ui.on_filter_toggled(move || {
                    if let Some(ui) = ui_weak.upgrade() {
                        let mut st = state.borrow_mut();
                        st.shown = [
                            ui.get_filter_paid(),
                            ui.get_filter_pending(),
                            ui.get_filter_shipped(),
                            ui.get_filter_refunded(),
                        ];
                        ui.set_visible_orders(st.filtered_order_items());
                    }
                });
            }

            {
                let ui_weak = ui.as_weak();
                let state = state.clone();
                ui.on_reset_clicked(move || {
                    let mut st = state.borrow_mut();
                    st.shown = [true; 4];
                    st.search.clear();
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_chart_bars(build_chart_bars(0));
                        ui.set_visible_orders(st.filtered_order_items());
                    }
                });
            }

            {
                let ui_weak = ui.as_weak();
                let state = state.clone();
                ui.on_sort_clicked(move || {
                    if let Some(ui) = ui_weak.upgrade() {
                        let mut st = state.borrow_mut();
                        st.sorted = ui.get_sort_desc();
                        ui.set_visible_orders(st.filtered_order_items());
                    }
                });
            }

            let kpi_timer = Rc::new(Timer::default());
            let spinner_timer = Rc::new(Timer::default());
            {
                let ui_weak = ui.as_weak();
                let state = state.clone();
                let kpi_timer_c = kpi_timer.clone();
                let spinner_timer_c = spinner_timer.clone();

                ui.on_live_toggled(move |active| {
                    let mut st = state.borrow_mut();
                    if active {
                        st.live_tick = 0;
                        st.live_start = Some(Instant::now());

                        let ui_w1 = ui_weak.clone();
                        let state_c1 = state.clone();
                        kpi_timer_c.start(
                            TimerMode::Repeated,
                            Duration::from_millis(LIVE_INTERVAL_MS),
                            move || {
                                let mut s = state_c1.borrow_mut();
                                s.live_tick += 1;
                                if let Some(u) = ui_w1.upgrade() {
                                    u.set_kpis(build_kpis(s.live_tick));
                                }
                            },
                        );

                        let ui_w2 = ui_weak.clone();
                        let state_c2 = state.clone();
                        spinner_timer_c.start(
                            TimerMode::Repeated,
                            Duration::from_millis(6),
                            move || {
                                if let Some(start) = state_c2.borrow().live_start {
                                    let elapsed_ms = start.elapsed().as_secs_f32() * 1000.0;
                                    let deg = (elapsed_ms / SPINNER_PERIOD_MS as f32) * 360.0;
                                    if let Some(u) = ui_w2.upgrade() {
                                        u.set_spinner_angle(deg % 360.0);
                                    }
                                }
                            },
                        );
                    } else {
                        kpi_timer_c.stop();
                        spinner_timer_c.stop();
                        st.live_tick = 0;
                        st.live_start = None;
                        if let Some(u) = ui_weak.upgrade() {
                            u.set_spinner_angle(0.0);
                            u.set_kpis(build_kpis(0));
                        }
                    }
                });
            }

            let _ = PAGE_TITLE;
        }
    }

    ui.run().expect("Slint event loop failed");
}
