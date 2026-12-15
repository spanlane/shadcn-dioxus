#![forbid(unsafe_code)]

//! Thin Tailwind-styled chart shell (`ChartContainer`, `ChartStyle`,
//! `ChartTooltip`, `ChartTooltipContent`, `ChartLegend`, `ChartLegendContent`)
//! backed by the headless dual-host [`chartoxus`] charting engine.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::{cn, cn2};

pub use chartoxus::chartcore::{
    BarOrientation, CartesianLayout, ChartColor, ChartConfig, ChartDataset, ChartDatum,
    ChartSeriesConfig, ChartThemeColors, CurveKind, InteractionAction, Padding, PieSliceGeometry,
    RadarGridShape, RadialBarGeometry, StackMode, build_arc_path, build_area_path,
    build_chart_inline_style, build_chart_style_css, build_top_rounded_bar_path,
    chart_series_color_style, chart_series_color_var, compute_cartesian_hit_bands,
    compute_nice_ticks, compute_pie_slices, compute_radial_bars, compute_tooltip_translation,
    compute_visible_x_tick_indices, format_chart_number, polar_deg_to_cartesian,
    resolve_cartesian_hover_index, resolve_pie_hit, resolve_radar_spoke_hit,
    resolve_radial_ring_hit, sanitize_css_ident,
};
pub use chartoxus::{
    Arc, ArcProps, Area, AreaChart, AreaChartProps, AreaProps, Axis, AxisPlacement, AxisProps,
    AxisTickFormat, BarChart, BarChartProps, Bars, BarsProps, CenterLabel, CenterLabelProps, Chart,
    ChartContext, ChartProps, DEFAULT_INITIAL_DIMENSION, Grid, GridProps, Highlight,
    HighlightProps, KeyboardHitLayer, KeyboardHitLayerProps, KeyboardHitTarget, LabelItem, Labels,
    LabelsProps, LineChart, LineChartProps, Pie, PieChart, PieChartProps, PieProps,
    PointerHitSpec, PointerOverlay, PointerOverlayProps, Points, PointsProps, RadarChart,
    RadarChartProps, RadarGrid, RadarGridProps, RadarSeries, RadarSeriesProps, RadialChart,
    RadialChartProps, Rule, RuleProps, SeriesLinearGradient, SeriesLinearGradientProps, Spline,
    SplineProps, Svg, SvgProps, TooltipAnchor, TooltipAnchorProps, format_axis_tick,
    try_use_chart, use_chart,
};

// ---------------------------------------------------------------------------
// Legacy Export Compatibility Shims (ui/mod.rs parity)
// ---------------------------------------------------------------------------

/// Geometry alias for a single rendered bar rectangle.
pub type BarRect = chartoxus::chartcore::BarGeometry;

/// Computes grouped or stacked vertical bar rectangle geometry within a plot box.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn compute_bar_rects(
    data: &[ChartDatum],
    series_keys: &[String],
    plot_x: f64,
    plot_y: f64,
    plot_w: f64,
    plot_h: f64,
    max_val: f64,
    stacked: bool,
) -> Vec<BarRect> {
    if data.is_empty() || series_keys.is_empty() || max_val <= 0.0 || !max_val.is_finite() {
        return Vec::new();
    }
    let dataset = ChartDataset::from_datums(data.to_vec());
    let labels: Vec<String> = data.iter().map(|d| d.label.clone()).collect();
    let band = chartoxus::chartcore::BandScale::new(labels, (plot_x, plot_x + plot_w))
        .with_padding_inner(0.2)
        .with_padding_outer(0.1);
    let value = chartoxus::chartcore::LinearScale::new((0.0, max_val), (plot_y + plot_h, plot_y));
    let stack_mode = if stacked { StackMode::Stacked } else { StackMode::None };
    let params = chartoxus::chartcore::BarLayoutParams {
        orientation: BarOrientation::Vertical,
        stack_mode,
        corner_radius: 0.0,
        group_padding: 0.12,
    };
    chartoxus::chartcore::compute_bars(&dataset, series_keys, &band, &value, &params)
}

/// Builds an SVG `<path d="...">` connecting `points` with linear or monotone cubic splines.
#[must_use]
pub fn build_polyline_path(points: &[(f64, f64)], smooth: bool) -> String {
    let curve = if smooth { CurveKind::MonotoneX } else { CurveKind::Linear };
    chartoxus::chartcore::build_line_path(points, curve)
}

/// Computes an SVG `<polygon points="...">` string for a regular concentric radar grid ring.
#[must_use]
pub fn build_radar_grid_polygon_points(cx: f64, cy: f64, radius: f64, sides: usize) -> String {
    if sides < 3 || radius <= 0.0 || !radius.is_finite() {
        return String::new();
    }
    let step = 360.0 / (sides as f64);
    (0..sides)
        .map(|i| {
            let (x, y) = polar_deg_to_cartesian(cx, cy, radius, (i as f64) * step);
            format!("{x:.2},{y:.2}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Computes an SVG `<polygon points="...">` string for a data series on a [`RadarChart`].
#[must_use]
pub fn build_radar_polygon_points(
    cx: f64,
    cy: f64,
    max_radius: f64,
    values: &[f64],
    max_val: f64,
) -> String {
    if values.is_empty() || max_radius <= 0.0 || max_val <= 0.0 || !max_val.is_finite() {
        return String::new();
    }
    let step = 360.0 / (values.len() as f64);
    values
        .iter()
        .enumerate()
        .map(|(i, val)| {
            let norm = if val.is_finite() { (*val / max_val).clamp(0.0, 1.0) } else { 0.0 };
            let (x, y) = polar_deg_to_cartesian(cx, cy, max_radius * norm, (i as f64) * step);
            format!("{x:.2},{y:.2}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds an open stroked circular arc SVG `<path d="...">` with a `359.99°` guard.
#[must_use]
pub fn build_radial_arc_stroke_path(cx: f64, cy: f64, radius: f64, start_deg: f64, end_deg: f64) -> String {
    let sweep = (end_deg - start_deg).clamp(0.0, 359.99);
    if radius <= 0.0 || !radius.is_finite() || sweep <= 0.0 {
        return String::new();
    }
    let large_arc = i32::from(sweep > 180.0);
    let (x1, y1) = polar_deg_to_cartesian(cx, cy, radius, start_deg);
    let (x2, y2) = polar_deg_to_cartesian(cx, cy, radius, start_deg + sweep);
    format!("M {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x2:.2} {y2:.2}")
}

// ---------------------------------------------------------------------------
// Styled Shell Enums
// ---------------------------------------------------------------------------

pub use shadcn_core::variants::{ChartTooltipIndicator, ChartLegendAlign};

// ---------------------------------------------------------------------------
// ChartContainer & ChartStyle
// ---------------------------------------------------------------------------

/// Properties for [`ChartContainer`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartContainerProps {
    /// Insertion-ordered series configuration mapping keys to labels and CSS colors.
    pub config: ChartConfig,
    /// Optional dataset shared via [`ChartContext`] for charts, tooltips, and legends.
    #[props(default)]
    pub data: Vec<ChartDatum>,
    /// Optional deterministic identifier used in `data-chart="chart-{id}"`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Fallback `(width, height)` prior to first measurement (default `(320.0, 200.0)`).
    #[props(default = DEFAULT_INITIAL_DIMENSION)]
    pub initial_dimension: (f64, f64),
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Root chart container providing [`ChartContext`], injecting `--color-{key}`
/// CSS variables + [`ChartStyle`], and dismissing active/pinned state on `Escape`.
#[component]
pub fn ChartContainer(props: ChartContainerProps) -> Element {
    let auto_id = use_hook(|| format!("chart-{}", sanitize_css_ident(&chartoxus::next_chart_id())));
    let chart_id = props
        .id
        .as_deref()
        .map_or(auto_id, |id| format!("chart-{}", sanitize_css_ident(id)));

    let mut ctx = chartoxus::provide_chart_context(
        props.config.clone(),
        ChartDataset::from_datums(props.data.clone()),
        Some(chart_id.clone()),
        props.initial_dimension,
    );
    let mut prev_props_data = use_hook(|| CopyValue::new(props.data.clone()));

    let (prop_id, prop_config, prop_data, init_dim) = (
        chart_id.clone(),
        props.config.clone(),
        props.data.clone(),
        props.initial_dimension,
    );
    use_effect(use_reactive!(|(prop_id, prop_config, prop_data, init_dim)| {
        if *ctx.id.peek() != prop_id {
            ctx.id.set(prop_id);
        }
        if *ctx.config.peek() != prop_config {
            ctx.config.set(prop_config);
        }
        let changed = *prev_props_data.peek() != prop_data;
        if changed {
            prev_props_data.set(prop_data.clone());
        }
        if (changed || !prop_data.is_empty()) && ctx.dataset.peek().rows != prop_data {
            let len = prop_data.len();
            ctx.dataset.set(ChartDataset::from_datums(prop_data));
            ctx.dispatch(InteractionAction::ClampToLen(len));
        }
        if !*ctx.measured.read()
            && init_dim.0.is_finite()
            && init_dim.1.is_finite()
            && init_dim.0 > 0.0
            && init_dim.1 > 0.0
            && *ctx.canvas_size.peek() != init_dim
        {
            ctx.canvas_size.set(init_dim);
        }
    }));

    let merged_class = cn2(
        "cn-chart relative flex aspect-video w-full flex-col justify-center text-xs [&_[data-chart-highlight-band]]:fill-muted [&_[data-chart-highlight-line]]:stroke-border",
        props.class.as_deref(),
    );
    let base_inline = build_chart_inline_style(&props.config, props.style.as_deref());
    let inline_style = if base_inline.is_empty() {
        "position: relative;".to_owned()
    } else {
        format!("position: relative; {base_inline}")
    };
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "chart", None, false),
            Attribute::new("data-chart", chart_id.clone(), None, false),
            Attribute::new("class", merged_class, None, false),
            Attribute::new("style", inline_style, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                ctx.container_handle.set(Some(evt.data()));
                ctx.sync_plot_offset();
            },
            onresize: move |_| ctx.sync_plot_offset(),
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    ctx.dispatch(InteractionAction::Escape);
                }
            },
            ..merged,
            ChartStyle { id: chart_id.clone(), config: props.config.clone() }
            {props.children}
        }
    }
}

/// Properties for [`ChartStyle`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartStyleProps {
    #[props(into)]
    pub id: String,
    pub config: ChartConfig,
}

/// Emits a scoped `<style>` element defining `--color-{key}` for light and `.dark` themes.
#[component]
pub fn ChartStyle(props: ChartStyleProps) -> Element {
    let css = build_chart_style_css(&props.id, &props.config);
    if css.is_empty() { rsx! {} } else { rsx! { style { "{css}" } } }
}

// ---------------------------------------------------------------------------
// ChartTooltip & ChartTooltipContent
// ---------------------------------------------------------------------------

/// Properties for [`ChartTooltip`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartTooltipProps {
    #[props(default = true)]
    pub cursor: bool,
    #[props(default = true)]
    pub animate_on_enter: bool,
    #[props(default)]
    pub indicator: ChartTooltipIndicator,
    #[props(default)]
    pub hide_label: bool,
    #[props(default)]
    pub hide_indicator: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub label_class: Option<String>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Reactive floating tooltip overlay delegating pixel positioning, edge
/// flip/clamp, and `onresize` size measurement to [`TooltipAnchor`].
#[component]
pub fn ChartTooltip(props: ChartTooltipProps) -> Element {
    let Some(mut ctx) = try_use_chart() else {
        return rsx! {};
    };
    let cursor = props.cursor;
    use_effect(use_reactive!(|(cursor,)| {
        ctx.set_tooltip_cursor(Some(cursor));
    }));
    let mut ctx_drop = ctx;
    use_drop(move || {
        ctx_drop.set_tooltip_cursor(None);
    });

    let active_idx = ctx.active_index();

    rsx! {
        TooltipAnchor {
            animate_on_enter: props.animate_on_enter,
            "data-slot": "chart-tooltip",
            class: "pointer-events-none absolute z-30",
            if let Some(active_idx) = active_idx {
                if let Some(children) = props.children {
                    {children}
                } else {
                    ChartTooltipContent {
                        active: true,
                        datum_index: Some(active_idx),
                        indicator: props.indicator,
                        hide_label: props.hide_label,
                        hide_indicator: props.hide_indicator,
                        class: props.class.clone(),
                        label_class: props.label_class.clone(),
                    }
                }
            }
        }
    }
}

/// Properties for [`ChartTooltipContent`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartTooltipContentProps {
    #[props(default = true)]
    pub active: bool,
    #[props(default)]
    pub datum_index: Option<usize>,
    #[props(default)]
    pub default_index: Option<usize>,
    #[props(default)]
    pub datum: Option<ChartDatum>,
    #[props(default)]
    pub indicator: ChartTooltipIndicator,
    #[props(default)]
    pub hide_label: bool,
    #[props(default)]
    pub hide_indicator: bool,
    #[props(default, into)]
    pub label: Option<String>,
    #[props(default, into)]
    pub label_key: Option<String>,
    #[props(default, into)]
    pub name_key: Option<String>,
    #[props(default, into)]
    pub color: Option<String>,
    #[props(default)]
    pub label_formatter: Option<Callback<(String, ChartDatum), String>>,
    #[props(default)]
    pub formatter: Option<Callback<(String, f64, ChartDatum), String>>,
    #[props(default)]
    pub icon_renderer: Option<Callback<String, Element>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub label_class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled tooltip card preserving `.cn-chart-tooltip` and `data-slot="chart-tooltip-content"`.
#[component]
pub fn ChartTooltipContent(props: ChartTooltipContentProps) -> Element {
    if !props.active {
        return rsx! {};
    }

    let ctx = try_use_chart();
    let config_snapshot = ctx.map(|c| c.config.read().clone());
    let resolved_datum = props.datum.clone().or_else(|| {
        let c = ctx?;
        let idx = props
            .datum_index
            .or_else(|| c.active_index())
            .or(props.default_index)?;
        c.dataset.read().rows.get(idx).cloned()
    });

    let Some(datum) = resolved_datum else {
        return rsx! {};
    };
    if datum.values.is_empty() {
        return rsx! {};
    }

    let merged_class = cn2("cn-chart-tooltip grid min-w-32 items-start", props.class.as_deref());
    let label_cls = cn2("font-medium", props.label_class.as_deref());

    let base_header_label = if let Some(explicit) = props.label.clone() {
        explicit
    } else if let Some(ref lk) = props.label_key {
        config_snapshot
            .as_ref()
            .and_then(|cfg| cfg.get(lk))
            .map(|entry| entry.label.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| datum.label.clone())
    } else {
        datum.label.clone()
    };
    let header_label = match props.label_formatter {
        Some(fmt) => fmt.call((base_header_label, datum.clone())),
        None => base_header_label,
    };

    let color_override = props
        .color
        .as_deref()
        .and_then(chartoxus::chartcore::sanitize_css_value);
    let nest_label = datum.values.len() == 1 && props.indicator != ChartTooltipIndicator::Dot;
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "chart-tooltip-content", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            if !props.hide_label && !nest_label && !header_label.is_empty() {
                div { class: "{label_cls}", "{header_label}" }
            }
            div { class: "grid gap-1.5",
                for (idx, (key, value)) in datum.values.iter().enumerate() {
                    {
                        let lookup_key = props.name_key.as_deref().unwrap_or(key.as_str());
                        let series_cfg = config_snapshot
                            .as_ref()
                            .and_then(|c| c.get(lookup_key).or_else(|| c.get(key)));
                        let series_label = series_cfg
                            .map(|c| c.label.clone())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| key.clone());
                        let color_var = color_override
                            .clone()
                            .unwrap_or_else(|| chart_series_color_var(key, idx));
                        let formatted_val = match props.formatter {
                            Some(fmt) => fmt.call((key.clone(), *value, datum.clone())),
                            None => format_chart_number(*value),
                        };
                        let icon_id = series_cfg
                            .and_then(|c| c.icon_key.as_deref())
                            .unwrap_or(lookup_key)
                            .to_owned();
                        let row_cls = cn([
                            "flex w-full flex-wrap items-stretch gap-2 [&>svg]:h-2.5 [&>svg]:w-2.5 [&>svg]:text-muted-foreground",
                            if props.indicator == ChartTooltipIndicator::Dot { "items-center" } else { "" },
                        ]);
                        let (ind_cls, ind_style) = match props.indicator {
                            ChartTooltipIndicator::Dot => (
                                "h-2.5 w-2.5 shrink-0 rounded-[2px]",
                                format!("background-color: {color_var};"),
                            ),
                            ChartTooltipIndicator::Line => (
                                "w-1 shrink-0 self-stretch rounded-[2px]",
                                format!("background-color: {color_var};"),
                            ),
                            ChartTooltipIndicator::Dashed => (
                                if nest_label {
                                    "my-0.5 w-0 shrink-0 self-stretch border-[1.5px] border-dashed bg-transparent"
                                } else {
                                    "w-0 shrink-0 self-stretch border-[1.5px] border-dashed bg-transparent"
                                },
                                format!("border-color: {color_var};"),
                            ),
                        };
                        let body_cls = cn([
                            "flex flex-1 justify-between leading-none",
                            if nest_label { "items-end" } else { "items-center" },
                        ]);

                        rsx! {
                            div {
                                key: "{key}-{idx}",
                                class: "{row_cls}",
                                if !props.hide_indicator {
                                    if let Some(render_icon) = props.icon_renderer {
                                        span {
                                            "data-slot": "chart-tooltip-icon",
                                            class: "inline-flex shrink-0 items-center justify-center",
                                            style: "color: {color_var};",
                                            {render_icon.call(icon_id)}
                                        }
                                    } else {
                                        div { class: "{ind_cls}", style: "{ind_style}" }
                                    }
                                }
                                div { class: "{body_cls}",
                                    div { class: "grid gap-1.5",
                                        if !props.hide_label && nest_label && !header_label.is_empty() {
                                            div { class: "{label_cls}", "{header_label}" }
                                        }
                                        span { class: "text-muted-foreground", "{series_label}" }
                                    }
                                    span { class: "font-mono font-medium text-foreground tabular-nums",
                                        "{formatted_val}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// ChartLegend & ChartLegendContent
// ---------------------------------------------------------------------------

/// Properties for [`ChartLegend`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartLegendProps {
    #[props(default)]
    pub align: ChartLegendAlign,
    #[props(default)]
    pub hide_icon: bool,
    #[props(default, into)]
    pub name_key: Option<String>,
    #[props(default)]
    pub icon_renderer: Option<Callback<String, Element>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Legend slot component rendering [`ChartLegendContent`] (or custom children).
#[component]
pub fn ChartLegend(props: ChartLegendProps) -> Element {
    if let Some(children) = props.children {
        return children;
    }
    rsx! {
        ChartLegendContent {
            align: props.align,
            hide_icon: props.hide_icon,
            name_key: props.name_key,
            icon_renderer: props.icon_renderer,
            class: props.class,
        }
    }
}

/// Properties for [`ChartLegendContent`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartLegendContentProps {
    #[props(default)]
    pub align: ChartLegendAlign,
    #[props(default)]
    pub hide_icon: bool,
    #[props(default, into)]
    pub name_key: Option<String>,
    #[props(default)]
    pub icon_renderer: Option<Callback<String, Element>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Interactive legend bar dispatching `LegendHover`, `LegendLeave`, and
/// `LegendClick` so click-pinned series survive pointer leave until a second
/// click or `Escape`.
#[component]
pub fn ChartLegendContent(props: ChartLegendContentProps) -> Element {
    let Some(ctx) = try_use_chart() else {
        return rsx! {};
    };
    let config = ctx.config.read().clone();
    let keys = config.series_keys();
    if keys.is_empty() {
        return rsx! {};
    }

    let active_series = ctx.active_series();
    let pinned_series = ctx.interaction.read().pinned_series.clone();
    let align_cls = match props.align {
        ChartLegendAlign::Top => "order-first pb-3",
        ChartLegendAlign::Bottom => "pt-3",
    };
    let merged_class = cn([
        "flex shrink-0 flex-wrap items-center justify-center gap-4",
        align_cls,
        props.class.as_deref().unwrap_or(""),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "chart-legend", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );
    let align = props.align;

    rsx! {
        div {
            onresize: move |_| {
                if align == ChartLegendAlign::Top {
                    ctx.sync_plot_offset();
                }
            },
            ..merged,
            for (idx, key) in keys.into_iter().enumerate() {
                {
                    let lookup_key = props.name_key.as_deref().unwrap_or(key.as_str());
                    let series_cfg = config.get(lookup_key).or_else(|| config.get(&key));
                    let label = series_cfg
                        .map(|c| c.label.clone())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| key.clone());
                    let icon_id = series_cfg
                        .and_then(|c| c.icon_key.as_deref())
                        .unwrap_or(lookup_key)
                        .to_owned();
                    let color_var = chart_series_color_var(&key, idx);
                    let is_pinned = pinned_series.as_deref() == Some(key.as_str());
                    let is_dimmed = active_series
                        .as_deref()
                        .is_some_and(|active| active != key.as_str());
                    let item_cls = cn([
                        "flex items-center gap-1.5 rounded-xs bg-transparent text-xs text-foreground transition-opacity cursor-pointer focus-visible:outline-2 focus-visible:outline-ring",
                        if is_dimmed { "opacity-40" } else { "opacity-100" },
                    ]);

                    let (mut ctx_enter, mut ctx_leave) = (ctx, ctx);
                    let (mut ctx_focus, mut ctx_blur, mut ctx_click) = (ctx, ctx, ctx);
                    let (key_enter, key_focus, key_click) = (key.clone(), key.clone(), key.clone());

                    rsx! {
                        button {
                            key: "{key}",
                            r#type: "button",
                            "data-slot": "chart-legend-item",
                            "data-series": "{key}",
                            "data-pinned": if is_pinned { "true" } else { "false" },
                            "aria-pressed": if is_pinned { "true" } else { "false" },
                            class: "{item_cls}",
                            onmouseenter: move |_| {
                                ctx_enter.dispatch(InteractionAction::LegendHover { series: key_enter.clone() });
                            },
                            onmouseleave: move |_| {
                                ctx_leave.dispatch(InteractionAction::LegendLeave);
                            },
                            onfocus: move |_| {
                                ctx_focus.dispatch(InteractionAction::LegendHover { series: key_focus.clone() });
                            },
                            onblur: move |_| {
                                ctx_blur.dispatch(InteractionAction::LegendLeave);
                            },
                            onclick: move |_| {
                                ctx_click.dispatch(InteractionAction::LegendClick { series: key_click.clone() });
                            },
                            if !props.hide_icon {
                                if let Some(render_icon) = props.icon_renderer {
                                    span {
                                        "data-slot": "chart-legend-icon",
                                        class: "inline-flex shrink-0 items-center justify-center",
                                        style: "color: {color_var};",
                                        {render_icon.call(icon_id)}
                                    }
                                } else {
                                    span {
                                        class: "h-2 w-2 shrink-0 rounded-[2px]",
                                        style: "background-color: {color_var};",
                                    }
                                }
                            }
                            span { "{label}" }
                        }
                    }
                }
            }
        }
    }
}

pub use self::{
    ChartContainer as Container,
    ChartContainerProps as ContainerProps,
    ChartStyle as Style,
    ChartStyleProps as StyleProps,
    ChartTooltip as Tooltip,
    ChartTooltipProps as TooltipProps,
    ChartTooltipContent as TooltipContent,
    ChartTooltipContentProps as TooltipContentProps,
    ChartLegend as Legend,
    ChartLegendProps as LegendProps,
    ChartLegendContent as LegendContent,
    ChartLegendContentProps as LegendContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> ChartConfig {
        ChartConfig::new()
            .with_series("desktop", "Desktop", "var(--chart-1)")
            .with_theme_series("mobile", "Mobile", "#10b981", "#34d399")
    }

    fn sample_data() -> Vec<ChartDatum> {
        vec![
            ChartDatum::new("Jan").with_value("desktop", 186.0).with_value("mobile", 80.0),
            ChartDatum::new("Feb").with_value("desktop", 305.0).with_value("mobile", 200.0),
            ChartDatum::new("Mar").with_value("desktop", 237.0).with_value("mobile", 120.0),
        ]
    }

    fn collect_vdom_tokens(app: fn() -> Element) -> (Vec<String>, Vec<(String, String)>) {
        let mut dom = VirtualDom::new(app);
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        dom.render_immediate(&mut mutations);

        let mut texts = Vec::new();
        let mut attrs = Vec::new();
        for edit in &mutations.edits {
            match edit {
                dioxus::core::Mutation::CreateText { value }
                | dioxus::core::Mutation::SetText { value } => texts.push(value.clone()),
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } => attrs.push((name.clone(), val.clone())),
                _ => {}
            }
        }
        (texts, attrs)
    }

    #[test]
    fn chart_config_preserves_insertion_order_and_emits_style_css() {
        let cfg = ChartConfig::new()
            .with_series("chrome", "Chrome", "var(--chart-1)")
            .with_series("safari", "Safari", "var(--chart-2)")
            .with_series("firefox", "Firefox", "var(--chart-3)")
            .with_theme_series("edge", "Edge", "#2563eb", "#60a5fa");

        assert_eq!(cfg.series_keys(), vec!["chrome", "safari", "firefox", "edge"]);
        let css = build_chart_style_css("chart-browsers", &cfg);
        assert!(css.contains(r#"[data-chart="chart-browsers"]"#), "got css: {css}");
        assert!(css.contains("--color-chrome: var(--chart-1);"));
        assert!(css.contains(r#".dark [data-chart="chart-browsers"]"#));
        assert!(css.contains("--color-edge: #60a5fa"));
    }

    #[test]
    fn compat_shims_delegate_cleanly_to_chartcore() {
        let data = sample_data();
        let keys = vec!["desktop".to_owned(), "mobile".to_owned()];
        assert_eq!(compute_bar_rects(&data, &keys, 48.0, 12.0, 400.0, 200.0, 400.0, false).len(), 6);
        assert_eq!(compute_bar_rects(&data, &keys, 48.0, 12.0, 400.0, 200.0, 600.0, true).len(), 6);
        let poly = build_polyline_path(&[(0.0, 100.0), (50.0, 60.0), (100.0, 80.0)], true);
        assert!(poly.starts_with('M') && poly.contains('C'), "got poly: {poly}");
        assert!(!build_radar_grid_polygon_points(100.0, 100.0, 60.0, 5).is_empty());
        assert!(!build_radar_polygon_points(100.0, 100.0, 60.0, &[20.0, 50.0, 80.0], 100.0).is_empty());
        assert!(!build_radial_arc_stroke_path(100.0, 100.0, 50.0, 0.0, 270.0).is_empty());
    }

    #[test]
    fn chart_tooltip_content_supports_default_index_formatters_color_and_icons() {
        #[component]
        fn TooltipShellApp() -> Element {
            let mut cfg = ChartConfig::new();
            cfg.insert(
                "desktop",
                ChartSeriesConfig::new("Desktop Traffic")
                    .with_color(ChartColor::static_color("#3b82f6"))
                    .with_icon_key("monitor"),
            );
            cfg.insert("summary", ChartSeriesConfig::new("Monthly Summary"));
            let data = vec![
                ChartDatum::new("Jan").with_value("desktop", 186.0),
                ChartDatum::new("Feb").with_value("desktop", 305.0),
            ];
            rsx! {
                ChartContainer {
                    id: "tooltip-shell",
                    config: cfg,
                    data: data,
                    ChartTooltipContent {
                        default_index: Some(1),
                        label_key: "summary",
                        color: "#ef4444",
                        label_formatter: Callback::new(|(lbl, d): (String, ChartDatum)| format!("{lbl} ({})", d.label)),
                        formatter: Callback::new(|(_k, v, _d): (String, f64, ChartDatum)| format!("{v:.0} visits")),
                        icon_renderer: Callback::new(|icon: String| rsx! { span { "data-icon": "{icon}", "*" } }),
                    }
                }
            }
        }

        let (texts, attrs) = collect_vdom_tokens(TooltipShellApp);
        assert!(attrs.iter().any(|(k, v)| k == "data-slot" && v == "chart-tooltip-content"));
        assert!(attrs.iter().any(|(k, v)| k == "class" && v.contains("cn-chart-tooltip")));
        assert!(attrs.iter().any(|(k, v)| k == "data-icon" && v == "monitor"));
        assert!(attrs.iter().any(|(k, v)| k == "style" && v.contains("#ef4444")));
        assert!(texts.iter().any(|t| t == "Monthly Summary (Feb)"));
        assert!(texts.iter().any(|t| t == "Desktop Traffic"));
        assert!(texts.iter().any(|t| t == "305 visits"));
    }

    #[test]
    fn chart_legend_click_pin_survives_legend_leave_and_clears_on_escape_defect_6() {
        #[component]
        fn LegendPinApp() -> Element {
            rsx! {
                ChartContainer {
                    id: "legend-pin",
                    config: sample_config(),
                    data: sample_data(),
                    LegendProbe {}
                    ChartLegend { ChartLegendContent {} }
                }
            }
        }

        #[component]
        fn LegendProbe() -> Element {
            let mut ctx = use_chart();
            let mut snapshot = use_signal(String::new);
            use_hook(move || {
                ctx.dispatch(InteractionAction::LegendClick { series: "desktop".to_owned() });
                ctx.dispatch(InteractionAction::LegendLeave);
                let after_leave = ctx.active_series();
                let pinned_after_leave = ctx.is_pinned();
                ctx.dispatch(InteractionAction::Escape);
                let after_escape = ctx.active_series();
                snapshot.set(format!("leave={after_leave:?}|pinned={pinned_after_leave}|escape={after_escape:?}"));
            });
            rsx! { div { "data-probe": "{snapshot}" } }
        }

        let (_texts, attrs) = collect_vdom_tokens(LegendPinApp);
        assert!(attrs.iter().any(|(k, v)| k == "data-slot" && v == "chart-legend"));
        assert!(attrs.iter().any(|(k, v)| k == "data-slot" && v == "chart-legend-item"));
        assert!(
            attrs.iter().any(|(k, v)| k == "data-probe" && v == r#"leave=Some("desktop")|pinned=true|escape=None"#),
            "expected click-pinned series to survive LegendLeave and clear on Escape; attrs={attrs:?}"
        );
    }

    #[test]
    fn all_six_charts_mount_inside_chart_container_with_tooltip_and_legend() {
        #[component]
        fn AllSixChartsApp() -> Element {
            let cfg = sample_config();
            let data = sample_data();
            let polar_cfg = ChartConfig::new()
                .with_series("chrome", "Chrome", "var(--chart-1)")
                .with_series("safari", "Safari", "var(--chart-2)");
            let polar_data = vec![
                ChartDatum::new("Chrome").with_value("chrome", 275.0),
                ChartDatum::new("Safari").with_value("safari", 200.0),
            ];
            rsx! {
                ChartContainer { id: "s9-bar", config: cfg.clone(), data: data.clone(),
                    BarChart { data: data.clone() }
                    ChartTooltip {}
                    ChartLegend {}
                }
                ChartContainer { id: "s9-line", config: cfg.clone(), data: data.clone(),
                    LineChart { data: data.clone() }
                }
                ChartContainer { id: "s9-area", config: cfg.clone(), data: data.clone(),
                    AreaChart { data: data.clone(), stacked: true }
                }
                ChartContainer { id: "s9-pie", config: polar_cfg.clone(), data: polar_data.clone(),
                    PieChart { data: polar_data.clone(), inner_radius: 40.0 }
                }
                ChartContainer { id: "s9-radar", config: cfg, data: data.clone(),
                    RadarChart { data: data }
                }
                ChartContainer { id: "s9-radial", config: polar_cfg, data: polar_data.clone(),
                    RadialChart { data: polar_data }
                }
            }
        }

        let (_texts, attrs) = collect_vdom_tokens(AllSixChartsApp);
        for slot in [
            "chart",
            "chart-bar",
            "chart-line",
            "chart-area",
            "chart-pie",
            "chart-radar",
            "chart-radial",
            "chart-pointer-layer",
            "chart-hit-target",
            "chart-legend",
        ] {
            assert!(
                attrs.iter().any(|(k, v)| k == "data-slot" && v == slot),
                "missing data-slot=\"{slot}\""
            );
        }
    }
}
