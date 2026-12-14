//! Tessera adapter for gui-bench (`app` and `list` scenarios).

#[path = "../../shared/cli.rs"]
mod cli;
#[path = "../../shared/dashboard.rs"]
mod dashboard;

use std::sync::{Arc, OnceLock};

use cli::Scenario;
use dashboard::{
    APP_NAME, APPLY_LABEL, AVATAR, BADGE_BG, BADGE_COUNT, BADGE_ITEM, BAR, BAR_PREVIOUS,
    BUTTON_WIDTH, CARD_BG, CARD_PADDING, CARD_RADIUS, CHART_BARS, CHART_SLOT, CHART_TITLE,
    CHECK_SIZE, CHECK_STRIDE, COL_AMOUNT_END, COL_CUSTOMER, COL_ORDER, COL_PROGRESS, COL_STATUS,
    COLUMNS, COMPARE_LABEL, CONTENT_PADDING, CONTROL_HEIGHT, DOWN_BG, DOWN_TEXT, EMPTY_LABEL,
    EMPTY_TOP, EXPORT_LABEL, EXPORT_WIDTH, EXPORT_X, FILTERS_TITLE, FILTERS_WIDTH, FONT_SIZE, GAP,
    GRID, GRID_LINES, INPUT_BG, INPUT_BORDER, KPI_COUNT, KPI_HEIGHT, KPIS, LIVE_INTERVAL_MS,
    LIVE_X, LIVE_Y, LOGO, LOGO_RADIUS, LOGO_SIZE, MENU_HOVER, MENU_ITEM_HEIGHT, MENU_ITEMS,
    MENU_PADDING, MENU_WIDTH, MESSAGE_AVATAR, MESSAGE_GAP, MESSAGE_LINE, MESSAGE_PADDING,
    MESSAGE_TEXT_X, MUTED, NAV_ACTIVE, NAV_HEIGHT, NAV_HOVER, NAV_ICON, NAV_ICON_ACTIVE,
    NAV_ICON_COLOR, NAV_ITEMS, NAV_RADIUS, NAV_STRIDE, NAV_TOP, NAV_X, ORDER_ROW_HEIGHT, Order,
    PAGE_BG, PAGE_TITLE, PLOT_BOTTOM, PLOT_TOP, PRIMARY, PRIMARY_TEXT, PROGRESS_HEIGHT,
    PROGRESS_WIDTH, Page, RESET_LABEL, ROW_HOVER, ROW_RULE, ROW2_HEIGHT, RULE, SEARCH_PLACEHOLDER,
    SEARCH_WIDTH, SEARCH_X, SECONDARY_BG, SECONDARY_BORDER, SEGMENT_HEIGHT, SEGMENT_TRACK,
    SEGMENT_WIDTH, SEGMENTS, SIDEBAR_BG, SIDEBAR_MUTED, SIDEBAR_RULE, SIDEBAR_TEXT, SIDEBAR_WIDTH,
    SORT_WIDTH, SORT_X, SPARK, SPARK_BAR_WIDTH, SPARK_BARS, SPARK_STEP, SPINNER_SIZE, SPINNER_X,
    SWITCH_HEIGHT, SWITCH_OFF, SWITCH_WIDTH, Status, TABLE_HEADER_BG, TABLE_HEADER_HEIGHT, TEXT,
    TITLE_FONT, TOPBAR_AVATAR_X, TOPBAR_BG, TOPBAR_HEIGHT, TOPBAR_TITLE_X, TRACK, UP_BG, UP_TEXT,
    USER_AVATAR, USER_COLOR, USER_INITIALS, USER_NAME, USER_ROLE, arranged, bar_height, kpi_value,
    list_order, messages, order, orders, page, previous_height, visible,
};
use tessera_components::md3::progress::circular_progress_indicator;
use tessera_components::{
    alignment::{Alignment, CrossAxisAlignment, MainAxisAlignment},
    boxed::boxed,
    column::column,
    md3::{
        checkbox::checkbox,
        lazy_list::lazy_column,
        menus::{MenuController, menu_anchor},
        modifier::ModifierExt as _,
        scrollable::ScrollableController,
        surface::{SurfaceStyle, surface},
        switch::switch,
        text::text,
        text_field::{TextFieldLineLimit, text_field},
        text_input::TextInputController,
        theme::{MaterialTheme, TextStyle, material_theme},
    },
    modifier::ModifierExt as _,
    row::row,
    shape_def::{RoundedCorner, Shape},
    spacer::spacer,
};
use tessera_foundation::modifier::{ClickableArgs, InteractionState, ModifierExt as _, Padding};
use tessera_ui::{
    Color, Dp, EntryPoint, LayoutCoordinates, Modifier, State, launch,
    modifier::FocusModifierExt as _, remember, renderer::TesseraConfig, tessera, with_frame_time,
};

static SCENARIO: OnceLock<Scenario> = OnceLock::new();

#[inline]
fn dp(v: f32) -> Dp {
    Dp(f64::from(v))
}

#[inline]
fn srgb_to_linear(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn rgb(hex: u32) -> Color {
    Color::from_rgb(
        srgb_to_linear(((hex >> 16) & 0xff) as u8),
        srgb_to_linear(((hex >> 8) & 0xff) as u8),
        srgb_to_linear((hex & 0xff) as u8),
    )
}

#[inline]
fn rounded(radius: f32) -> Shape {
    Shape::rounded_rectangle(dp(radius))
}

#[inline]
fn rounded_top(radius: f32) -> Shape {
    Shape::RoundedRectangle {
        top_left: RoundedCorner::manual(dp(radius), 2.0),
        top_right: RoundedCorner::manual(dp(radius), 2.0),
        bottom_right: RoundedCorner::ZERO,
        bottom_left: RoundedCorner::ZERO,
    }
}

#[inline]
fn text_style(size: f32, weight: u16, line_height: Option<f32>) -> TextStyle {
    TextStyle {
        font_size: dp(size),
        line_height: line_height.map(dp),
        font_weight: weight,
        letter_spacing: dp(0.0),
        font_family: None,
    }
}

#[derive(Clone, PartialEq)]
struct AppState {
    active_nav: State<usize>,
    search: State<String>,
    search_ctrl: State<TextInputController>,
    shown: State<[bool; 4]>,
    compare: State<bool>,
    segment: State<usize>,
    sorted: State<bool>,
    live_enabled: State<bool>,
    live_tick: State<u64>,
    menu_ctrl: State<MenuController>,
    all_orders: Arc<Vec<Order>>,
    all_messages: Arc<Vec<dashboard::Message>>,
}

#[tessera]
fn root() {
    let scenario = *SCENARIO.get().unwrap_or(&Scenario::App { count: 100 });
    material_theme()
        .theme(MaterialTheme::default)
        .child(move || match scenario {
            Scenario::App { count } => {
                workbench_app(count);
            }
            Scenario::List { count } => {
                virtual_list_app(count);
            }
        });
}

#[tessera]
fn workbench_app(count: usize) {
    let active_nav = remember(|| 0_usize);
    let search = remember(String::new);
    let search_ctrl = remember(|| TextInputController::new(dp(FONT_SIZE), Some(dp(18.0))));
    let shown = remember(|| [true; 4]);
    let compare = remember(|| false);
    let segment = remember(|| 0_usize);
    let sorted = remember(|| false);
    let live_enabled = remember(|| false);
    let live_tick = remember(|| 0_u64);
    let menu_ctrl = remember(MenuController::new);
    let all_orders = remember(|| Arc::new(orders(count))).get();
    let all_messages = remember(|| Arc::new(messages(count))).get();

    let is_live = live_enabled.get();
    launch(is_live, async move {
        if !is_live {
            live_tick.set_if_changed(0);
            return;
        }
        let start = with_frame_time(|t| t).await;
        loop {
            let now = with_frame_time(|t| t).await;
            let elapsed_ms = now.saturating_duration_since(start).as_millis() as u64;
            let next_tick = elapsed_ms / LIVE_INTERVAL_MS + 1;
            live_tick.set_if_changed(next_tick);
        }
    });

    let app = AppState {
        active_nav,
        search,
        search_ctrl,
        shown,
        compare,
        segment,
        sorted,
        live_enabled,
        live_tick,
        menu_ctrl,
        all_orders,
        all_messages,
    };

    row()
        .modifier(Modifier::new().fill_max_size().background(rgb(PAGE_BG)))
        .children(move || {
            sidebar(app.active_nav);
            let app_main = app.clone();
            column()
                .modifier(Modifier::new().weight(1.0).fill_max_height())
                .children(move || {
                    top_bar(app_main.clone());
                    content_area(app_main.clone());
                });
        });
}

#[tessera]
fn sidebar(active_nav: State<usize>) {
    column()
        .modifier(
            Modifier::new()
                .width(dp(SIDEBAR_WIDTH))
                .fill_max_height()
                .background(rgb(SIDEBAR_BG)),
        )
        .children(move || {
            // Brand header (height = NAV_TOP = 80)
            boxed()
                .modifier(Modifier::new().fill_max_width().height(dp(NAV_TOP)))
                .children(move || {
                    boxed().modifier(
                        Modifier::new()
                            .offset(dp(20.0), dp(18.0))
                            .size(dp(LOGO_SIZE), dp(LOGO_SIZE))
                            .background_with_shape(rgb(LOGO), rounded(LOGO_RADIUS)),
                    );
                    boxed()
                        .modifier(Modifier::new().offset(dp(60.0), dp(22.0)))
                        .children(move || {
                            text(APP_NAME)
                                .style(text_style(TITLE_FONT, 600, Some(20.0)))
                                .color(Color::WHITE)
                                .single_line(true);
                        });
                });

            // Nav items
            for idx in 0..NAV_ITEMS.len() {
                nav_item(idx, active_nav);
                if idx + 1 < NAV_ITEMS.len() {
                    spacer().modifier(Modifier::new().height(dp(NAV_STRIDE - NAV_HEIGHT)));
                }
            }

            spacer().modifier(Modifier::new().weight(1.0));

            // Bottom user block (height = 80, top rule at y = 720)
            column()
                .modifier(Modifier::new().fill_max_width().height(dp(80.0)))
                .children(move || {
                    boxed().modifier(
                        Modifier::new()
                            .fill_max_width()
                            .height(dp(1.0))
                            .background(rgb(SIDEBAR_RULE)),
                    );
                    row()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .weight(1.0)
                                .padding(Padding::new(dp(20.0), dp(0.0), dp(16.0), dp(0.0))),
                        )
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            boxed()
                                .modifier(
                                    Modifier::new()
                                        .size(dp(USER_AVATAR), dp(USER_AVATAR))
                                        .background_with_shape(rgb(USER_COLOR), Shape::Ellipse),
                                )
                                .alignment(Alignment::Center)
                                .children(move || {
                                    text(USER_INITIALS)
                                        .style(text_style(12.0, 600, Some(14.0)))
                                        .color(Color::WHITE)
                                        .single_line(true);
                                });
                            spacer().modifier(Modifier::new().width(dp(12.0)));
                            column().children(move || {
                                text(USER_NAME)
                                    .style(text_style(FONT_SIZE, 500, Some(18.0)))
                                    .color(Color::WHITE)
                                    .single_line(true);
                                text(USER_ROLE)
                                    .style(text_style(12.0, 400, Some(16.0)))
                                    .color(rgb(SIDEBAR_MUTED))
                                    .single_line(true);
                            });
                        });
                });
        });
}

#[tessera]
fn nav_item(index: usize, active_nav: State<usize>) {
    let label = NAV_ITEMS[index];
    let interaction = remember(InteractionState::new);
    let active = active_nav.get() == index;
    let hovered = interaction.with(InteractionState::is_hovered);
    let bg = if active {
        rgb(NAV_ACTIVE)
    } else if hovered {
        rgb(NAV_HOVER)
    } else {
        rgb(SIDEBAR_BG)
    };
    let icon_color = if active {
        rgb(NAV_ICON_ACTIVE)
    } else {
        rgb(NAV_ICON_COLOR)
    };
    let label_color = if active {
        Color::WHITE
    } else {
        rgb(SIDEBAR_TEXT)
    };

    boxed()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .height(dp(NAV_HEIGHT))
                .padding_symmetric(dp(NAV_X), dp(0.0)),
        )
        .children(move || {
            surface()
                .modifier(Modifier::new().required_size(dp(dashboard::NAV_WIDTH), dp(NAV_HEIGHT)))
                .style(SurfaceStyle::Filled { color: bg })
                .shape(rounded(NAV_RADIUS))
                .show_state_layer(false)
                .show_ripple(false)
                .interaction_state(interaction)
                .on_click(move || {
                    active_nav.set_if_changed(index);
                })
                .child(move || {
                    row()
                        .modifier(Modifier::new().fill_max_size().padding(Padding::new(
                            dp(16.0),
                            dp(0.0),
                            dp(12.0),
                            dp(0.0),
                        )))
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            boxed().modifier(
                                Modifier::new()
                                    .size(dp(NAV_ICON), dp(NAV_ICON))
                                    .background_with_shape(icon_color, rounded(4.0)),
                            );
                            spacer().modifier(Modifier::new().width(dp(12.0)));
                            text(label)
                                .style(text_style(
                                    FONT_SIZE,
                                    if active { 600 } else { 400 },
                                    Some(18.0),
                                ))
                                .color(label_color)
                                .single_line(true);
                            if index == BADGE_ITEM {
                                spacer().modifier(Modifier::new().weight(1.0));
                                boxed()
                                    .modifier(
                                        Modifier::new()
                                            .height(dp(20.0))
                                            .background_with_shape(rgb(BADGE_BG), rounded(10.0))
                                            .padding_symmetric(dp(7.0), dp(0.0)),
                                    )
                                    .alignment(Alignment::Center)
                                    .children(move || {
                                        text(BADGE_COUNT.to_string())
                                            .style(text_style(12.0, 600, Some(16.0)))
                                            .color(Color::WHITE)
                                            .single_line(true);
                                    });
                            }
                        });
                });
        });
}

#[tessera]
fn top_bar(app: AppState) {
    let active_idx = app.active_nav.get();
    let title = if active_idx == 0 {
        PAGE_TITLE
    } else {
        NAV_ITEMS[active_idx]
    };
    let anchor_coords = remember(LayoutCoordinates::default);

    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .height(dp(TOPBAR_HEIGHT))
                .background(rgb(TOPBAR_BG)),
        )
        .children(move || {
            let app_inner = app.clone();
            boxed()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .height(dp(TOPBAR_HEIGHT - 1.0)),
                )
                .children(move || {
                    // Page title at x = 264 (24 from sidebar)
                    boxed()
                        .modifier(
                            Modifier::new()
                                .offset(dp(TOPBAR_TITLE_X - SIDEBAR_WIDTH), dp(0.0))
                                .height(dp(TOPBAR_HEIGHT - 1.0)),
                        )
                        .alignment(Alignment::CenterStart)
                        .children(move || {
                            text(title)
                                .style(text_style(TITLE_FONT + 4.0, 600, Some(24.0)))
                                .color(rgb(TEXT))
                                .single_line(true);
                        });

                    // Search input at x = 676..956, y = 14..50
                    let search = app_inner.search;
                    let search_ctrl = app_inner.search_ctrl;
                    boxed()
                        .modifier(
                            Modifier::new()
                                .offset(dp(SEARCH_X - SIDEBAR_WIDTH), dp(14.0))
                                .required_size(dp(SEARCH_WIDTH), dp(CONTROL_HEIGHT)),
                        )
                        .alignment(Alignment::CenterStart)
                        .children(move || {
                            text_field()
                                .outlined()
                                .show_indicator(false)
                                .modifier(
                                    Modifier::new()
                                        .required_size(dp(SEARCH_WIDTH), dp(CONTROL_HEIGHT)),
                                )
                                .min_width(dp(SEARCH_WIDTH))
                                .min_height(dp(CONTROL_HEIGHT))
                                .line_limit(TextFieldLineLimit::SingleLine)
                                .font_size(dp(FONT_SIZE))
                                .line_height(dp(18.0))
                                .padding(dp(8.0))
                                .horizontal_padding(dp(10.0))
                                .shape(rounded(8.0))
                                .background_color(rgb(INPUT_BG))
                                .focus_background_color(rgb(INPUT_BG))
                                .border_width(dp(1.0))
                                .border_color(rgb(INPUT_BORDER))
                                .focus_border_color(rgb(PRIMARY))
                                .focus_border_width(dp(1.0))
                                .text_color(rgb(TEXT))
                                .cursor_color(rgb(PRIMARY))
                                .placeholder(SEARCH_PLACEHOLDER)
                                .controller(search_ctrl)
                                .on_change(move |value| {
                                    search.set_if_changed(value.clone());
                                    value
                                });
                        });

                    // Live switch at x = 976..1016, y = 21..43
                    let live_enabled = app_inner.live_enabled;
                    boxed()
                        .modifier(
                            Modifier::new()
                                .offset(dp(LIVE_X - SIDEBAR_WIDTH), dp(LIVE_Y))
                                .required_size(dp(SWITCH_WIDTH), dp(SWITCH_HEIGHT)),
                        )
                        .children(move || {
                            switch(live_enabled.get())
                                .width(dp(SWITCH_WIDTH))
                                .height(dp(SWITCH_HEIGHT))
                                .track_color(rgb(SWITCH_OFF))
                                .track_checked_color(rgb(PRIMARY))
                                .track_outline_width(dp(0.0))
                                .thumb_color(Color::WHITE)
                                .thumb_checked_color(Color::WHITE)
                                .on_toggle(move |v| {
                                    live_enabled.set_if_changed(v);
                                });
                        });

                    // Spinner at x = 1040, centered on y = 32
                    live_spinner(app_inner.live_enabled);

                    // Export button + anchored menu at x = 1100..1196, y = 14..50
                    let menu_ctrl = app_inner.menu_ctrl;
                    boxed()
                        .modifier(
                            Modifier::new()
                                .offset(dp(EXPORT_X - SIDEBAR_WIDTH), dp(14.0))
                                .required_size(dp(EXPORT_WIDTH), dp(CONTROL_HEIGHT)),
                        )
                        .children(move || {
                            menu_anchor()
                                .controller(menu_ctrl)
                                .window_anchor(anchor_coords)
                                .offset([dp(0.0), dp(4.0)])
                                .shape(rounded(8.0))
                                .container_color(rgb(CARD_BG))
                                .elevation(dp(4.0))
                                .modifier(Modifier::new().width(dp(MENU_WIDTH)))
                                .anchor_content(move || {
                                    surface()
                                        .modifier(
                                            Modifier::new()
                                                .required_size(dp(EXPORT_WIDTH), dp(CONTROL_HEIGHT))
                                                .on_layout_coordinates(move |coords| {
                                                    anchor_coords.set_if_changed(coords);
                                                }),
                                        )
                                        .style(SurfaceStyle::Filled {
                                            color: rgb(PRIMARY),
                                        })
                                        .shape(rounded(8.0))
                                        .elevation(dp(1.0))
                                        .show_state_layer(false)
                                        .show_ripple(false)
                                        .content_alignment(Alignment::Center)
                                        .on_click(move || {
                                            menu_ctrl.with_mut(MenuController::toggle)
                                        })
                                        .child(move || {
                                            text(EXPORT_LABEL)
                                                .style(text_style(FONT_SIZE, 600, Some(18.0)))
                                                .color(rgb(PRIMARY_TEXT))
                                                .single_line(true);
                                        });
                                })
                                .menu_content(move |menu| {
                                    column()
                                        .modifier(
                                            Modifier::new()
                                                .width(dp(MENU_WIDTH))
                                                .padding_all(dp(MENU_PADDING)),
                                        )
                                        .children(move || {
                                            let _ = menu;
                                            for idx in 0..MENU_ITEMS.len() {
                                                export_menu_item(idx, menu_ctrl);
                                            }
                                        });
                                });
                        });

                    // Top bar avatar at x = 1220, centered on y = 32
                    boxed()
                        .modifier(
                            Modifier::new()
                                .offset(dp(TOPBAR_AVATAR_X - SIDEBAR_WIDTH), dp(14.0))
                                .size(dp(36.0), dp(36.0))
                                .background_with_shape(rgb(USER_COLOR), Shape::Ellipse),
                        )
                        .alignment(Alignment::Center)
                        .children(move || {
                            text(USER_INITIALS)
                                .style(text_style(13.0, 600, Some(16.0)))
                                .color(Color::WHITE)
                                .single_line(true);
                        });
                });

            // 1px bottom border
            boxed().modifier(
                Modifier::new()
                    .fill_max_width()
                    .height(dp(1.0))
                    .background(rgb(RULE)),
            );
        });
}

#[tessera]
fn export_menu_item(index: usize, menu_ctrl: State<MenuController>) {
    let label = MENU_ITEMS[index];
    let interaction = remember(InteractionState::new);
    let hovered = interaction.with(InteractionState::is_hovered);
    let bg = if hovered {
        rgb(MENU_HOVER)
    } else {
        rgb(CARD_BG)
    };
    surface()
        .modifier(
            Modifier::new()
                .required_size(dp(MENU_WIDTH - MENU_PADDING * 2.0), dp(MENU_ITEM_HEIGHT)),
        )
        .style(SurfaceStyle::Filled { color: bg })
        .shape(rounded(6.0))
        .show_state_layer(false)
        .show_ripple(false)
        .interaction_state(interaction)
        .content_alignment(Alignment::CenterStart)
        .on_click(move || menu_ctrl.with_mut(MenuController::close))
        .child(move || {
            boxed()
                .modifier(Modifier::new().padding_symmetric(dp(12.0), dp(0.0)))
                .children(move || {
                    text(label)
                        .style(text_style(FONT_SIZE, 400, Some(18.0)))
                        .color(rgb(TEXT))
                        .single_line(true);
                });
        });
}

#[tessera]
fn live_spinner(live_enabled: State<bool>) {
    if !live_enabled.get() {
        return;
    }
    boxed()
        .modifier(
            Modifier::new()
                .offset(dp(SPINNER_X - SIDEBAR_WIDTH), dp(20.0))
                .size(dp(SPINNER_SIZE), dp(SPINNER_SIZE)),
        )
        .alignment(Alignment::Center)
        .children(|| {
            circular_progress_indicator()
                .diameter(dp(SPINNER_SIZE))
                .stroke_width(dp(2.5))
                .color(rgb(PRIMARY))
                .track_color(Color::TRANSPARENT);
        });
}

#[tessera]
fn content_area(app: AppState) {
    let current_page = page(app.active_nav.get());
    match current_page {
        Page::Overview => {
            overview_page(app);
        }
        Page::Messages => {
            messages_page(app.all_messages);
        }
        Page::Empty => {
            empty_page();
        }
    }
}

#[tessera]
fn empty_page() {
    boxed()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .background(rgb(PAGE_BG))
                .padding(Padding::new(
                    dp(CONTENT_PADDING),
                    dp(EMPTY_TOP),
                    dp(CONTENT_PADDING),
                    dp(0.0),
                )),
        )
        .alignment(Alignment::TopCenter)
        .children(move || {
            text(EMPTY_LABEL)
                .style(text_style(FONT_SIZE, 400, Some(20.0)))
                .color(rgb(MUTED))
                .single_line(true);
        });
}

#[tessera]
fn overview_page(app: AppState) {
    let scroll = remember(ScrollableController::new);
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .background(rgb(PAGE_BG))
                .vertical_scroll(scroll)
                .padding_all(dp(CONTENT_PADDING)),
        )
        .children(move || {
            kpi_row(app.live_tick);
            spacer().modifier(Modifier::new().height(dp(GAP)));

            let app_row2 = app.clone();
            row()
                .modifier(Modifier::new().fill_max_width().height(dp(ROW2_HEIGHT)))
                .children(move || {
                    chart_card(app_row2.segment, app_row2.compare);
                    spacer().modifier(Modifier::new().width(dp(GAP)));
                    filters_card(app_row2.clone());
                });
            spacer().modifier(Modifier::new().height(dp(GAP)));

            orders_card(app.all_orders.clone(), app.shown, app.search, app.sorted);
        });
}

#[tessera]
fn orders_card(
    all_orders: Arc<Vec<Order>>,
    shown: State<[bool; 4]>,
    search: State<String>,
    sorted: State<bool>,
) {
    let shown_val = shown.get();
    let search_val = search.get();
    let is_sorted = sorted.get();
    let filtered: Vec<Order> = all_orders
        .iter()
        .filter(|o| visible(o, &shown_val, &search_val))
        .cloned()
        .collect();
    let rows = arranged(filtered, is_sorted);

    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::Filled {
            color: rgb(CARD_BG),
        })
        .shape(rounded(CARD_RADIUS))
        .elevation(dp(2.0))
        .child(move || {
            let rows = rows.clone();
            column()
                .modifier(Modifier::new().fill_max_width())
                .children(move || {
                    orders_header(sorted, true);
                    for o in &rows {
                        order_row(o.clone(), true);
                    }
                });
        });
}

#[tessera]
fn kpi_row(live_tick: State<u64>) {
    row()
        .modifier(Modifier::new().fill_max_width().height(dp(KPI_HEIGHT)))
        .children(move || {
            for k in 0..KPI_COUNT {
                if k > 0 {
                    spacer().modifier(Modifier::new().width(dp(GAP)));
                }
                kpi_card(k, live_tick);
            }
        });
}

#[tessera]
fn kpi_card(k: usize, live_tick: State<u64>) {
    let kpi = KPIS[k];
    let val = kpi_value(k, live_tick.get());
    let (pill_bg, pill_fg) = if kpi.up {
        (rgb(UP_BG), rgb(UP_TEXT))
    } else {
        (rgb(DOWN_BG), rgb(DOWN_TEXT))
    };

    surface()
        .modifier(Modifier::new().weight(1.0).height(dp(KPI_HEIGHT)))
        .style(SurfaceStyle::Filled {
            color: rgb(CARD_BG),
        })
        .shape(rounded(CARD_RADIUS))
        .elevation(dp(2.0))
        .child(move || {
            boxed()
                .modifier(Modifier::new().fill_max_size())
                .children(move || {
                    boxed()
                        .modifier(Modifier::new().offset(dp(20.0), dp(18.0)))
                        .children(move || {
                            text(kpi.label)
                                .style(text_style(13.0, 400, Some(16.0)))
                                .color(rgb(MUTED))
                                .single_line(true);
                        });
                    let val_c = val.clone();
                    boxed()
                        .modifier(Modifier::new().offset(dp(20.0), dp(40.0)))
                        .children(move || {
                            text(val_c.clone())
                                .style(text_style(24.0, 700, Some(28.0)))
                                .color(rgb(TEXT))
                                .single_line(true);
                        });
                    boxed()
                        .modifier(
                            Modifier::new()
                                .offset(dp(20.0), dp(78.0))
                                .height(dp(22.0))
                                .background_with_shape(pill_bg, rounded(11.0))
                                .padding_symmetric(dp(8.0), dp(0.0)),
                        )
                        .alignment(Alignment::Center)
                        .children(move || {
                            text(kpi.delta)
                                .style(text_style(12.0, 600, Some(14.0)))
                                .color(pill_fg)
                                .single_line(true);
                        });

                    // Sparkline bars anchored bottom-right (bottom at y = 92, right at 20px inside)
                    let spark_w = (SPARK_BARS - 1) as f32 * SPARK_STEP + SPARK_BAR_WIDTH;
                    boxed()
                        .modifier(Modifier::new().fill_max_size().padding(Padding::new(
                            dp(0.0),
                            dp(0.0),
                            dp(20.0),
                            dp(20.0),
                        )))
                        .alignment(Alignment::BottomEnd)
                        .children(move || {
                            row()
                                .modifier(Modifier::new().width(dp(spark_w)).height(dp(46.0)))
                                .cross_axis_alignment(CrossAxisAlignment::End)
                                .children(move || {
                                    for (i, &h) in kpi.spark.iter().enumerate() {
                                        if i > 0 {
                                            spacer().modifier(
                                                Modifier::new()
                                                    .width(dp(SPARK_STEP - SPARK_BAR_WIDTH)),
                                            );
                                        }
                                        boxed().modifier(
                                            Modifier::new()
                                                .size(dp(SPARK_BAR_WIDTH), dp(h))
                                                .background_with_shape(rgb(SPARK), rounded(2.0)),
                                        );
                                    }
                                });
                        });
                });
        });
}

#[tessera]
fn chart_card(segment: State<usize>, compare: State<bool>) {
    let selected = segment.get();
    let show_compare = compare.get();
    let plot_h = PLOT_BOTTOM - PLOT_TOP;

    surface()
        .modifier(Modifier::new().weight(1.0).height(dp(ROW2_HEIGHT)))
        .style(SurfaceStyle::Filled {
            color: rgb(CARD_BG),
        })
        .shape(rounded(CARD_RADIUS))
        .elevation(dp(2.0))
        .child(move || {
            column()
                .modifier(
                    Modifier::new()
                        .fill_max_size()
                        .padding_all(dp(CARD_PADDING)),
                )
                .children(move || {
                    // Header: Revenue + segmented control
                    row()
                        .modifier(Modifier::new().fill_max_width().height(dp(32.0)))
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            text(CHART_TITLE)
                                .style(text_style(TITLE_FONT, 600, Some(20.0)))
                                .color(rgb(TEXT))
                                .single_line(true);

                            row()
                                .modifier(
                                    Modifier::new()
                                        .height(dp(SEGMENT_HEIGHT + 4.0))
                                        .padding_all(dp(2.0))
                                        .background_with_shape(rgb(SEGMENT_TRACK), rounded(8.0)),
                                )
                                .children(move || {
                                    for (idx, &seg_label) in SEGMENTS.iter().enumerate() {
                                        let is_sel = selected == idx;
                                        surface()
                                            .modifier(Modifier::new().required_size(
                                                dp(SEGMENT_WIDTH),
                                                dp(SEGMENT_HEIGHT),
                                            ))
                                            .style(SurfaceStyle::Filled {
                                                color: if is_sel {
                                                    Color::WHITE
                                                } else {
                                                    Color::TRANSPARENT
                                                },
                                            })
                                            .shape(rounded(6.0))
                                            .elevation(if is_sel { dp(1.0) } else { dp(0.0) })
                                            .show_state_layer(false)
                                            .show_ripple(false)
                                            .content_alignment(Alignment::Center)
                                            .on_click(move || {
                                                segment.set_if_changed(idx);
                                            })
                                            .child(move || {
                                                text(seg_label)
                                                    .style(text_style(13.0, 600, Some(16.0)))
                                                    .color(if is_sel {
                                                        rgb(TEXT)
                                                    } else {
                                                        rgb(MUTED)
                                                    })
                                                    .single_line(true);
                                            });
                                    }
                                });
                        });

                    spacer().modifier(Modifier::new().height(dp(20.0)));

                    // Plot area (height = 228)
                    boxed()
                        .modifier(
                            Modifier::new()
                                .fill_max_width()
                                .height(dp(plot_h))
                                .clip_to_bounds(),
                        )
                        .children(move || {
                            // 4 horizontal grid lines
                            for &gy in &GRID_LINES {
                                boxed().modifier(
                                    Modifier::new()
                                        .offset(dp(0.0), dp(gy - PLOT_TOP))
                                        .fill_max_width()
                                        .height(dp(1.0))
                                        .background(rgb(GRID)),
                                );
                            }

                            // 24 bar slots
                            row()
                                .modifier(Modifier::new().fill_max_size())
                                .cross_axis_alignment(CrossAxisAlignment::End)
                                .children(move || {
                                    for i in 0..CHART_BARS {
                                        let h = bar_height(selected, i);
                                        if show_compare {
                                            let prev_h = previous_height(selected, i);
                                            boxed()
                                                .modifier(
                                                    Modifier::new()
                                                        .width(dp(CHART_SLOT))
                                                        .height(dp(plot_h)),
                                                )
                                                .children(move || {
                                                    boxed().modifier(
                                                        Modifier::new()
                                                            .offset(dp(3.0), dp(plot_h - prev_h))
                                                            .size(dp(8.0), dp(prev_h))
                                                            .background_with_shape(
                                                                rgb(BAR_PREVIOUS),
                                                                rounded_top(3.0),
                                                            ),
                                                    );
                                                    boxed().modifier(
                                                        Modifier::new()
                                                            .offset(dp(13.0), dp(plot_h - h))
                                                            .size(dp(8.0), dp(h))
                                                            .background_with_shape(
                                                                rgb(BAR),
                                                                rounded_top(3.0),
                                                            ),
                                                    );
                                                });
                                        } else {
                                            boxed()
                                                .modifier(
                                                    Modifier::new()
                                                        .width(dp(CHART_SLOT))
                                                        .height(dp(plot_h)),
                                                )
                                                .children(move || {
                                                    boxed().modifier(
                                                        Modifier::new()
                                                            .offset(dp(4.0), dp(plot_h - h))
                                                            .size(dp(17.0), dp(h))
                                                            .background_with_shape(
                                                                rgb(BAR),
                                                                rounded_top(4.0),
                                                            ),
                                                    );
                                                });
                                        }
                                    }
                                });
                        });
                });
        });
}

#[tessera]
fn filters_card(app: AppState) {
    let shown_val = app.shown.get();
    let compare_val = app.compare.get();

    surface()
        .modifier(
            Modifier::new()
                .width(dp(FILTERS_WIDTH))
                .height(dp(ROW2_HEIGHT)),
        )
        .style(SurfaceStyle::Filled {
            color: rgb(CARD_BG),
        })
        .shape(rounded(CARD_RADIUS))
        .elevation(dp(2.0))
        .child(move || {
            let app_reset = app.clone();
            column()
                .modifier(
                    Modifier::new()
                        .fill_max_size()
                        .padding_all(dp(CARD_PADDING)),
                )
                .children(move || {
                    // Title: height 36 so checkboxes start at y = 216 + 20 + 36 = 272 (CHECK_TOP)
                    boxed()
                        .modifier(Modifier::new().fill_max_width().height(dp(36.0)))
                        .alignment(Alignment::TopStart)
                        .children(move || {
                            text(FILTERS_TITLE)
                                .style(text_style(TITLE_FONT, 600, Some(20.0)))
                                .color(rgb(TEXT))
                                .single_line(true);
                        });

                    // 4 status checkboxes (32px stride, y = 272 + 32*k)
                    let shown = app_reset.shown;
                    for (k, status) in Status::ALL.iter().enumerate() {
                        row()
                            .modifier(Modifier::new().fill_max_width().height(dp(CHECK_STRIDE)))
                            .cross_axis_alignment(CrossAxisAlignment::Center)
                            .children(move || {
                                checkbox(shown_val[k])
                                    .size(dp(CHECK_SIZE))
                                    .checked_color(rgb(PRIMARY))
                                    .checkmark_color(Color::WHITE)
                                    .on_toggle(move |checked| {
                                        shown.with_mut(|s| s[k] = checked);
                                    });
                                spacer().modifier(Modifier::new().width(dp(10.0)));
                                text(status.label())
                                    .style(text_style(FONT_SIZE, 400, Some(18.0)))
                                    .color(rgb(TEXT))
                                    .single_line(true);
                            });
                    }

                    // Spacer to y = 412 (272 + 128 = 400 -> +12 = 412)
                    spacer().modifier(Modifier::new().height(dp(12.0)));

                    // Compare row (y = 412..440, height = 28)
                    let compare = app_reset.compare;
                    row()
                        .modifier(Modifier::new().fill_max_width().height(dp(28.0)))
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .cross_axis_alignment(CrossAxisAlignment::Center)
                        .children(move || {
                            text(COMPARE_LABEL)
                                .style(text_style(FONT_SIZE, 400, Some(18.0)))
                                .color(rgb(TEXT))
                                .single_line(true);
                            switch(compare_val)
                                .width(dp(SWITCH_WIDTH))
                                .height(dp(SWITCH_HEIGHT))
                                .track_color(rgb(SWITCH_OFF))
                                .track_checked_color(rgb(PRIMARY))
                                .track_outline_width(dp(0.0))
                                .thumb_color(Color::WHITE)
                                .thumb_checked_color(Color::WHITE)
                                .on_toggle(move |v| {
                                    compare.set_if_changed(v);
                                });
                        });

                    // Spacer to y = 480 (440 + 40 = 480)
                    spacer().modifier(Modifier::new().height(dp(40.0)));

                    // Reset & Apply buttons (y = 480..516, height = 36)
                    let reset_state = app_reset.clone();
                    row()
                        .modifier(Modifier::new().fill_max_width().height(dp(CONTROL_HEIGHT)))
                        .main_axis_alignment(MainAxisAlignment::End)
                        .children(move || {
                            let st = reset_state.clone();
                            surface()
                                .modifier(
                                    Modifier::new()
                                        .required_size(dp(BUTTON_WIDTH), dp(CONTROL_HEIGHT)),
                                )
                                .style(SurfaceStyle::FilledOutlined {
                                    fill_color: rgb(SECONDARY_BG),
                                    border_color: rgb(SECONDARY_BORDER),
                                    border_width: dp(1.0),
                                })
                                .shape(rounded(8.0))
                                .show_state_layer(false)
                                .show_ripple(false)
                                .content_alignment(Alignment::Center)
                                .on_click(move || {
                                    st.shown.set_if_changed([true; 4]);
                                    st.compare.set_if_changed(false);
                                    st.segment.set_if_changed(0);
                                    st.search.set_if_changed(String::new());
                                    st.search_ctrl.with_mut(|ctrl| ctrl.set_text(""));
                                })
                                .child(move || {
                                    text(RESET_LABEL)
                                        .style(text_style(FONT_SIZE, 600, Some(18.0)))
                                        .color(rgb(TEXT))
                                        .single_line(true);
                                });
                            spacer().modifier(Modifier::new().width(dp(12.0)));
                            surface()
                                .modifier(
                                    Modifier::new()
                                        .required_size(dp(BUTTON_WIDTH), dp(CONTROL_HEIGHT)),
                                )
                                .style(SurfaceStyle::Filled {
                                    color: rgb(PRIMARY),
                                })
                                .shape(rounded(8.0))
                                .elevation(dp(1.0))
                                .show_state_layer(false)
                                .show_ripple(false)
                                .content_alignment(Alignment::Center)
                                .on_click(|| {})
                                .child(move || {
                                    text(APPLY_LABEL)
                                        .style(text_style(FONT_SIZE, 600, Some(18.0)))
                                        .color(rgb(PRIMARY_TEXT))
                                        .single_line(true);
                                });
                        });
                });
        });
}

#[tessera]
fn orders_header(sorted: State<bool>, card_mode: bool) {
    let is_sorted = sorted.get();
    let bg_shape = if card_mode {
        rounded_top(CARD_RADIUS)
    } else {
        Shape::RECTANGLE
    };

    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .height(dp(TABLE_HEADER_HEIGHT))
                .background_with_shape(rgb(TABLE_HEADER_BG), bg_shape),
        )
        .children(move || {
            boxed()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .height(dp(TABLE_HEADER_HEIGHT - 1.0)),
                )
                .children(move || {
                    let cols = [
                        (COL_ORDER, COLUMNS[0]),
                        (COL_CUSTOMER, COLUMNS[1]),
                        (COL_STATUS, COLUMNS[2]),
                        (COL_PROGRESS, COLUMNS[3]),
                    ];
                    for (x, title) in cols {
                        boxed()
                            .modifier(
                                Modifier::new()
                                    .offset(dp(x), dp(0.0))
                                    .height(dp(TABLE_HEADER_HEIGHT - 1.0)),
                            )
                            .alignment(Alignment::CenterStart)
                            .children(move || {
                                text(title)
                                    .style(text_style(12.0, 600, Some(16.0)))
                                    .color(rgb(MUTED))
                                    .single_line(true);
                            });
                    }

                    // Clickable AMOUNT header
                    if card_mode {
                        boxed()
                            .modifier(
                                Modifier::new()
                                    .offset(dp(SORT_X), dp(0.0))
                                    .required_size(dp(SORT_WIDTH), dp(TABLE_HEADER_HEIGHT - 1.0))
                                    .clickable(ClickableArgs {
                                        on_click: (move || sorted.with_mut(|s| *s = !*s)).into(),
                                        ..Default::default()
                                    }),
                            )
                            .alignment(Alignment::CenterEnd)
                            .children(move || {
                                text(COLUMNS[4])
                                    .style(text_style(12.0, 600, Some(16.0)))
                                    .color(if is_sorted { rgb(PRIMARY) } else { rgb(MUTED) })
                                    .single_line(true);
                            });
                    } else {
                        boxed()
                            .modifier(Modifier::new().fill_max_size().padding(Padding::new(
                                dp(0.0),
                                dp(0.0),
                                dp(24.0),
                                dp(0.0),
                            )))
                            .alignment(Alignment::CenterEnd)
                            .children(move || {
                                boxed()
                                    .modifier(
                                        Modifier::new()
                                            .required_size(
                                                dp(SORT_WIDTH),
                                                dp(TABLE_HEADER_HEIGHT - 1.0),
                                            )
                                            .clickable(ClickableArgs {
                                                on_click: (move || sorted.with_mut(|s| *s = !*s))
                                                    .into(),
                                                ..Default::default()
                                            }),
                                    )
                                    .alignment(Alignment::CenterEnd)
                                    .children(move || {
                                        text(COLUMNS[4])
                                            .style(text_style(12.0, 600, Some(16.0)))
                                            .color(if is_sorted {
                                                rgb(PRIMARY)
                                            } else {
                                                rgb(MUTED)
                                            })
                                            .single_line(true);
                                    });
                            });
                    }
                });

            boxed().modifier(
                Modifier::new()
                    .fill_max_width()
                    .height(dp(1.0))
                    .background(rgb(RULE)),
            );
        });
}

#[tessera]
fn order_row(o: Order, card_mode: bool) {
    let interaction = remember(InteractionState::new);
    let hovered = interaction.with(InteractionState::is_hovered);
    let bg = if hovered {
        rgb(ROW_HOVER)
    } else {
        rgb(CARD_BG)
    };
    let (pill_bg, pill_fg) = o.status.colors();
    let num_text = o.number_text();
    let amount_text = o.amount();
    let fill_w = (PROGRESS_WIDTH * (o.progress as f32 / 100.0)).max(0.0);

    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .height(dp(ORDER_ROW_HEIGHT)),
        )
        .children(move || {
            let o_c = o.clone();
            let num_c = num_text.clone();
            let amt_c = amount_text.clone();
            surface()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .required_height(dp(ORDER_ROW_HEIGHT - 1.0)),
                )
                .style(SurfaceStyle::Filled { color: bg })
                .shape(Shape::RECTANGLE)
                .show_state_layer(false)
                .show_ripple(false)
                .block_input(false)
                .interaction_state(interaction)
                .on_click(|| {})
                .child(move || {
                    let o_in = o_c.clone();
                    let num_in = num_c.clone();
                    let amt_in = amt_c.clone();
                    boxed()
                        .modifier(Modifier::new().fill_max_size())
                        .children(move || {
                            // Order number
                            let n = num_in.clone();
                            boxed()
                                .modifier(
                                    Modifier::new()
                                        .offset(dp(COL_ORDER), dp(0.0))
                                        .height(dp(ORDER_ROW_HEIGHT - 1.0)),
                                )
                                .alignment(Alignment::CenterStart)
                                .children(move || {
                                    text(n.clone())
                                        .style(text_style(FONT_SIZE, 400, Some(18.0)))
                                        .color(rgb(MUTED))
                                        .single_line(true);
                                });

                            // Customer avatar + name
                            let init = o_in.initials.clone();
                            let cust = o_in.customer.clone();
                            let av_color = rgb(o_in.avatar);
                            boxed()
                                .modifier(
                                    Modifier::new()
                                        .offset(dp(COL_CUSTOMER), dp(0.0))
                                        .height(dp(ORDER_ROW_HEIGHT - 1.0)),
                                )
                                .alignment(Alignment::CenterStart)
                                .children(move || {
                                    row()
                                        .cross_axis_alignment(CrossAxisAlignment::Center)
                                        .children(move || {
                                            let init2 = init.clone();
                                            boxed()
                                                .modifier(
                                                    Modifier::new()
                                                        .size(dp(AVATAR), dp(AVATAR))
                                                        .background_with_shape(
                                                            av_color,
                                                            Shape::Ellipse,
                                                        ),
                                                )
                                                .alignment(Alignment::Center)
                                                .children(move || {
                                                    text(init2.clone())
                                                        .style(text_style(11.0, 600, Some(14.0)))
                                                        .color(Color::WHITE)
                                                        .single_line(true);
                                                });
                                            spacer().modifier(Modifier::new().width(dp(12.0)));
                                            text(cust.clone())
                                                .style(text_style(FONT_SIZE, 400, Some(18.0)))
                                                .color(rgb(TEXT))
                                                .single_line(true);
                                        });
                                });

                            // Status pill
                            let st_label = o_in.status.label();
                            boxed()
                                .modifier(
                                    Modifier::new()
                                        .offset(dp(COL_STATUS), dp(0.0))
                                        .height(dp(ORDER_ROW_HEIGHT - 1.0)),
                                )
                                .alignment(Alignment::CenterStart)
                                .children(move || {
                                    boxed()
                                        .modifier(
                                            Modifier::new()
                                                .height(dp(22.0))
                                                .background_with_shape(rgb(pill_bg), rounded(11.0))
                                                .padding_symmetric(dp(10.0), dp(0.0)),
                                        )
                                        .alignment(Alignment::Center)
                                        .children(move || {
                                            text(st_label)
                                                .style(text_style(12.0, 600, Some(14.0)))
                                                .color(rgb(pill_fg))
                                                .single_line(true);
                                        });
                                });

                            // Progress bar
                            boxed()
                                .modifier(
                                    Modifier::new()
                                        .offset(dp(COL_PROGRESS), dp(0.0))
                                        .height(dp(ORDER_ROW_HEIGHT - 1.0)),
                                )
                                .alignment(Alignment::CenterStart)
                                .children(move || {
                                    boxed()
                                        .modifier(
                                            Modifier::new()
                                                .size(dp(PROGRESS_WIDTH), dp(PROGRESS_HEIGHT))
                                                .background_with_shape(rgb(TRACK), rounded(3.0)),
                                        )
                                        .children(move || {
                                            if fill_w > 0.0 {
                                                boxed().modifier(
                                                    Modifier::new()
                                                        .size(dp(fill_w), dp(PROGRESS_HEIGHT))
                                                        .background_with_shape(
                                                            rgb(PRIMARY),
                                                            rounded(3.0),
                                                        ),
                                                );
                                            }
                                        });
                                });

                            // Amount
                            let amt2 = amt_in.clone();
                            if card_mode {
                                boxed()
                                    .modifier(Modifier::new().offset(dp(SORT_X), dp(0.0)).size(
                                        dp(COL_AMOUNT_END - SORT_X),
                                        dp(ORDER_ROW_HEIGHT - 1.0),
                                    ))
                                    .alignment(Alignment::CenterEnd)
                                    .children(move || {
                                        text(amt2.clone())
                                            .style(text_style(FONT_SIZE, 600, Some(18.0)))
                                            .color(rgb(TEXT))
                                            .single_line(true);
                                    });
                            } else {
                                boxed()
                                    .modifier(
                                        Modifier::new().fill_max_size().padding(Padding::new(
                                            dp(0.0),
                                            dp(0.0),
                                            dp(24.0),
                                            dp(0.0),
                                        )),
                                    )
                                    .alignment(Alignment::CenterEnd)
                                    .children(move || {
                                        text(amt2.clone())
                                            .style(text_style(FONT_SIZE, 600, Some(18.0)))
                                            .color(rgb(TEXT))
                                            .single_line(true);
                                    });
                            }
                        });
                });

            // 1px row rule
            boxed().modifier(
                Modifier::new()
                    .fill_max_width()
                    .height(dp(1.0))
                    .background(rgb(ROW_RULE)),
            );
        });
}

#[tessera]
fn messages_page(all_messages: Arc<Vec<dashboard::Message>>) {
    let scroll = remember(ScrollableController::new);
    column()
        .modifier(
            Modifier::new()
                .fill_max_width()
                .weight(1.0)
                .background(rgb(PAGE_BG))
                .vertical_scroll(scroll)
                .padding_all(dp(CONTENT_PADDING)),
        )
        .children(move || {
            for (idx, msg) in all_messages.iter().enumerate() {
                if idx > 0 {
                    spacer().modifier(Modifier::new().height(dp(MESSAGE_GAP)));
                }
                message_card(msg.clone());
            }
        });
}

#[tessera]
fn message_card(msg: dashboard::Message) {
    let (pad_v, pad_h) = MESSAGE_PADDING;
    surface()
        .modifier(Modifier::new().fill_max_width())
        .style(SurfaceStyle::Filled {
            color: rgb(CARD_BG),
        })
        .shape(rounded(CARD_RADIUS))
        .elevation(dp(2.0))
        .child(move || {
            let m = msg.clone();
            row()
                .modifier(
                    Modifier::new()
                        .fill_max_width()
                        .padding_symmetric(dp(pad_h), dp(pad_v)),
                )
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .children(move || {
                    let init = m.initials.clone();
                    let av_color = rgb(m.avatar);
                    boxed()
                        .modifier(
                            Modifier::new()
                                .size(dp(MESSAGE_AVATAR), dp(MESSAGE_AVATAR))
                                .background_with_shape(av_color, Shape::Ellipse),
                        )
                        .alignment(Alignment::Center)
                        .children(move || {
                            text(init.clone())
                                .style(text_style(13.0, 600, Some(16.0)))
                                .color(Color::WHITE)
                                .single_line(true);
                        });
                    spacer().modifier(
                        Modifier::new().width(dp(MESSAGE_TEXT_X - pad_h - MESSAGE_AVATAR)),
                    );
                    let author = m.author.clone();
                    let time = m.time.clone();
                    let body = m.body.clone();
                    column()
                        .modifier(Modifier::new().weight(1.0))
                        .children(move || {
                            row()
                                .modifier(Modifier::new().height(dp(MESSAGE_LINE)))
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .children(move || {
                                    text(author.clone())
                                        .style(text_style(FONT_SIZE, 600, Some(MESSAGE_LINE)))
                                        .color(rgb(TEXT))
                                        .single_line(true);
                                    spacer().modifier(Modifier::new().width(dp(8.0)));
                                    text(time.clone())
                                        .style(text_style(13.0, 400, Some(MESSAGE_LINE)))
                                        .color(rgb(MUTED))
                                        .single_line(true);
                                });
                            text(body.clone())
                                .style(text_style(FONT_SIZE, 400, Some(MESSAGE_LINE)))
                                .color(rgb(TEXT));
                        });
                });
        });
}

#[tessera]
fn virtual_list_app(count: usize) {
    let sorted = remember(|| false);
    let is_sorted = sorted.get();
    let indices = remember(|| Arc::new(list_order(count, false)));
    let sorted_indices = remember(|| Option::<Arc<Vec<u32>>>::None);
    let active_indices = if is_sorted {
        if let Some(cached) = sorted_indices.get() {
            cached
        } else {
            let built = Arc::new(list_order(count, true));
            sorted_indices.set(Some(built.clone()));
            built
        }
    } else {
        indices.get()
    };

    column()
        .modifier(Modifier::new().fill_max_size().background(rgb(CARD_BG)))
        .children(move || {
            orders_header(sorted, false);
            let idx_list = active_indices.clone();
            lazy_column()
                .modifier(Modifier::new().fill_max_width().weight(1.0))
                .estimated_item_size(dp(ORDER_ROW_HEIGHT))
                .item_spacing(Dp::ZERO)
                .content_padding(Dp::ZERO)
                .items(idx_list.len(), move |row_idx| {
                    let order_idx = idx_list[row_idx] as usize;
                    order_row(order(order_idx), false);
                });
        });
}

fn main() {
    let scenario = cli::from_env("tessera-bench");
    let _ = SCENARIO.set(scenario);

    let mut config = TesseraConfig::default();
    config.window_title = scenario.title().to_owned();
    config.window.decorations = false;

    let entry = EntryPoint::new(root)
        .config(config)
        .package(tessera_components::ComponentsPackage);

    if let Err(err) = entry.run_desktop() {
        eprintln!("tessera-bench failed: {err}");
        std::process::exit(1);
    }
}
