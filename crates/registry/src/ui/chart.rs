#![forbid(unsafe_code)]

//! Pure-Rust, dual-host (Web + Blitz Native) SVG chart primitives, container,
//! theme styling, tooltip, and legend components.
//!
//! All SVG geometry uses `style="color: var(--color-{key}, var(--chart-{n}))"`
//! paired with `fill="currentColor"` / `stroke="currentColor"` so both browser
//! SVG engines and Blitz `usvg 0.50.0` resolve CSS variables and `.dark` theme
//! overrides consistently. Interactive hit targets are rendered as
//! percentage-aligned transparent HTML `<button type="button">` overlays for
//! dual-host mouse, click, and keyboard `Tab` tooltip support.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use dioxus::prelude::*;

use crate::utils::{cn, cn2};

// ---------------------------------------------------------------------------
// Configuration & Data Types
// ---------------------------------------------------------------------------

/// Light and dark mode CSS color values for a chart series.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartThemeColors {
    /// CSS color value applied in light mode.
    pub light: String,
    /// CSS color value applied under `.dark`.
    pub dark: String,
}

impl ChartThemeColors {
    /// Creates a new light/dark theme color pair.
    #[must_use]
    pub fn new(light: impl Into<String>, dark: impl Into<String>) -> Self {
        Self {
            light: light.into(),
            dark: dark.into(),
        }
    }
}

/// Series color specification: either a static CSS color or theme-aware pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChartColor {
    /// Single CSS color/variable used in both light and dark modes.
    Static(String),
    /// Distinct light and dark mode CSS colors.
    Theme(ChartThemeColors),
}

impl ChartColor {
    /// Creates a static color variant.
    #[must_use]
    pub fn static_color(color: impl Into<String>) -> Self {
        Self::Static(color.into())
    }

    /// Creates a theme-aware light/dark color variant.
    #[must_use]
    pub fn theme(light: impl Into<String>, dark: impl Into<String>) -> Self {
        Self::Theme(ChartThemeColors::new(light, dark))
    }

    /// Returns the light-mode color string.
    #[must_use]
    pub fn light_color(&self) -> &str {
        match self {
            Self::Static(color) => color.as_str(),
            Self::Theme(theme) => theme.light.as_str(),
        }
    }

    /// Returns the dark-mode color string.
    #[must_use]
    pub fn dark_color(&self) -> &str {
        match self {
            Self::Static(color) => color.as_str(),
            Self::Theme(theme) => theme.dark.as_str(),
        }
    }
}

/// Display metadata and color configuration for a single chart series.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartSeriesConfig {
    /// Human-readable label shown in tooltips and legends.
    pub label: String,
    /// Optional explicit color or light/dark theme color pair.
    pub color: Option<ChartColor>,
}

impl ChartSeriesConfig {
    /// Creates a series configuration with the given display label.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            color: None,
        }
    }

    /// Attaches a [`ChartColor`] to this series configuration.
    #[must_use]
    pub fn with_color(mut self, color: ChartColor) -> Self {
        self.color = Some(color);
        self
    }
}

/// Ordered series configuration map (`series_key -> ChartSeriesConfig`) driving
/// CSS custom properties (`--color-{key}`), tooltips, and legends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartConfig(pub BTreeMap<String, ChartSeriesConfig>);

impl ChartConfig {
    /// Creates an empty [`ChartConfig`].
    #[must_use]
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Registers a series with a static CSS color.
    #[must_use]
    pub fn with_series(
        mut self,
        key: impl Into<String>,
        label: impl Into<String>,
        color: impl Into<String>,
    ) -> Self {
        self.0.insert(
            key.into(),
            ChartSeriesConfig {
                label: label.into(),
                color: Some(ChartColor::Static(color.into())),
            },
        );
        self
    }

    /// Registers a series with distinct light and dark mode CSS colors.
    #[must_use]
    pub fn with_theme_series(
        mut self,
        key: impl Into<String>,
        label: impl Into<String>,
        light: impl Into<String>,
        dark: impl Into<String>,
    ) -> Self {
        self.0.insert(
            key.into(),
            ChartSeriesConfig {
                label: label.into(),
                color: Some(ChartColor::Theme(ChartThemeColors::new(light, dark))),
            },
        );
        self
    }

    /// Inserts or replaces a series configuration entry.
    pub fn insert(&mut self, key: impl Into<String>, config: ChartSeriesConfig) {
        self.0.insert(key.into(), config);
    }

    /// Looks up a series configuration by key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&ChartSeriesConfig> {
        self.0.get(key)
    }

    /// Returns all configured series keys in deterministic sorted order.
    #[must_use]
    pub fn series_keys(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }

    /// Returns `true` if no series are configured.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the number of configured series.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Iterates over configured `(key, config)` entries.
    pub fn iter(&self) -> std::collections::btree_map::Iter<'_, String, ChartSeriesConfig> {
        self.0.iter()
    }
}

/// A categorized data record containing a display label and ordered
/// `(series_key, value)` measurements.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartDatum {
    /// Category or slice label (for example, `"January"` or `"Chrome"`).
    pub label: String,
    /// Ordered `(series_key, numeric_value)` pairs.
    pub values: Vec<(String, f64)>,
}

impl ChartDatum {
    /// Creates a new data record with the given label and no values.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            values: Vec::new(),
        }
    }

    /// Appends a `(series_key, value)` entry to this data record.
    #[must_use]
    pub fn with_value(mut self, key: impl Into<String>, value: f64) -> Self {
        self.values.push((key.into(), value));
        self
    }

    /// Returns the finite numeric value for `key`, or `0.0` if missing/non-finite.
    #[must_use]
    pub fn value_for(&self, key: &str) -> f64 {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| if v.is_finite() { *v } else { 0.0 })
            .unwrap_or(0.0)
    }

    /// Returns the sum of all finite values in this record.
    #[must_use]
    pub fn total(&self) -> f64 {
        self.values
            .iter()
            .filter_map(|(_, v)| v.is_finite().then_some(*v))
            .sum()
    }
}

/// Visual indicator style rendered next to each row in [`ChartTooltipContent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartTooltipIndicator {
    #[default]
    Dot,
    Line,
    Dashed,
}

/// Vertical alignment for [`ChartLegendContent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartLegendAlign {
    Top,
    #[default]
    Bottom,
}

// ---------------------------------------------------------------------------
// Reactive Chart Context
// ---------------------------------------------------------------------------

/// Shared reactive state provided by [`ChartContainer`] and consumed by chart
/// primitives, [`ChartTooltip`], and [`ChartLegend`].
#[derive(Clone, Copy, PartialEq)]
pub struct ChartContext {
    /// Reactive series configuration.
    pub config: Signal<ChartConfig>,
    /// Reactive dataset synchronized from container or active chart primitive.
    pub data: Signal<Vec<ChartDatum>>,
    /// Currently hovered, focused, or clicked datum index.
    pub active_index: Signal<Option<usize>>,
    /// Currently highlighted series key (from chart hit target or legend).
    pub active_series: Signal<Option<String>>,
    /// Horizontal tooltip anchor percentage (`0.0..=100.0`).
    pub active_x_pct: Signal<f64>,
    /// Vertical tooltip anchor percentage (`0.0..=100.0`).
    pub active_y_pct: Signal<f64>,
}

impl ChartContext {
    /// Activates a datum at `(x_pct, y_pct)` with an optional series focus.
    pub fn set_active(
        &mut self,
        index: usize,
        series: Option<String>,
        x_pct: f64,
        y_pct: f64,
    ) {
        self.active_index.set(Some(index));
        self.active_series.set(series);
        self.active_x_pct.set(x_pct.clamp(0.0, 100.0));
        self.active_y_pct.set(y_pct.clamp(0.0, 100.0));
    }

    /// Clears the active datum selection if it matches `index` (or unconditionally
    /// when `index` is `None`).
    pub fn clear_active(&mut self, index: Option<usize>) {
        let should_clear = match index {
            Some(target) => *self.active_index.peek() == Some(target),
            None => true,
        };
        if should_clear {
            self.active_index.set(None);
            self.active_series.set(None);
        }
    }

    /// Toggles the active datum on click/keyboard activation.
    pub fn toggle_active(
        &mut self,
        index: usize,
        series: Option<String>,
        x_pct: f64,
        y_pct: f64,
    ) {
        if *self.active_index.peek() == Some(index) && *self.active_series.peek() == series {
            self.active_index.set(None);
            self.active_series.set(None);
        } else {
            self.set_active(index, series, x_pct, y_pct);
        }
    }
}

/// Returns the active [`ChartContext`] provided by an ancestor [`ChartContainer`].
///
/// # Panics
///
/// Panics if called outside a [`ChartContainer`].
#[must_use]
pub fn use_chart() -> ChartContext {
    use_context::<ChartContext>()
}

/// Fallibly returns the active [`ChartContext`] if inside a [`ChartContainer`].
#[must_use]
pub fn try_use_chart() -> Option<ChartContext> {
    try_consume_context::<ChartContext>()
}

// ---------------------------------------------------------------------------
// Pure Helpers: CSS, Formatting, Scaling, and SVG Geometry
// ---------------------------------------------------------------------------

/// Sanitizes an arbitrary identifier for safe use inside CSS variable names and
/// `[data-chart=...]` attribute selectors.
#[must_use]
pub fn sanitize_css_ident(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "default".to_owned()
    } else {
        cleaned
    }
}

/// Returns the CSS variable expression for a series color with fallback to
/// `--chart-1..5`.
#[must_use]
pub fn chart_series_color_var(key: &str, fallback_index: usize) -> String {
    let safe_key = sanitize_css_ident(key);
    let slot = (fallback_index % 5) + 1;
    format!("var(--color-{safe_key}, var(--chart-{slot}))")
}

/// Returns the Blitz-`usvg`-safe inline `color:` declaration for an SVG shape
/// using `fill="currentColor"` / `stroke="currentColor"`.
#[must_use]
pub fn chart_series_color_style(key: &str, fallback_index: usize) -> String {
    format!("color: {};", chart_series_color_var(key, fallback_index))
}

/// Generates scoped `<style>` CSS defining `--color-{key}` for light mode and
/// `.dark` mode under `[data-chart=<chart_id>]`.
#[must_use]
pub fn build_chart_style_css(chart_id: &str, config: &ChartConfig) -> String {
    let colored: Vec<(&String, &ChartColor)> = config
        .iter()
        .filter_map(|(key, cfg)| cfg.color.as_ref().map(|c| (key, c)))
        .collect();

    if colored.is_empty() {
        return String::new();
    }

    let safe_id = sanitize_css_ident(chart_id);
    let mut light_rules = String::new();
    let mut dark_rules = String::new();

    for (key, color) in colored {
        let safe_key = sanitize_css_ident(key);
        light_rules.push_str(&format!(
            "  --color-{safe_key}: {};\n",
            color.light_color()
        ));
        match color {
            ChartColor::Static(val) => {
                dark_rules.push_str(&format!("  --color-{safe_key}: {val};\n"));
            }
            ChartColor::Theme(theme) => {
                dark_rules.push_str(&format!(
                    "  --color-{safe_key}: {} !important;\n",
                    theme.dark
                ));
            }
        }
    }

    format!(
        "[data-chart={safe_id}] {{\n{light_rules}}}\n.dark [data-chart={safe_id}] {{\n{dark_rules}}}\n"
    )
}

/// Builds the inline `style` attribute for [`ChartContainer`], injecting
/// `--color-{key}` light defaults alongside any caller-supplied inline styles.
#[must_use]
pub fn build_chart_inline_style(config: &ChartConfig, extra: Option<&str>) -> String {
    let mut out = String::new();
    for (key, cfg) in config.iter() {
        if let Some(color) = &cfg.color {
            let safe_key = sanitize_css_ident(key);
            out.push_str(&format!("--color-{safe_key}: {}; ", color.light_color()));
        }
    }
    if let Some(extra) = extra.map(str::trim).filter(|s| !s.is_empty()) {
        out.push_str(extra);
    }
    out.trim().to_owned()
}

/// Formats a numeric value with pure-Rust ASCII thousands separators (`,`).
///
/// Whole numbers omit decimals; fractional values render up to two decimal
/// digits with trailing fractional zeros trimmed. Non-finite values render as
/// `"0"`.
#[must_use]
pub fn format_chart_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let negative = value < 0.0 && value.abs() >= 1e-9;
    let abs_val = value.abs();

    let (int_part, frac_part) = if (abs_val - abs_val.round()).abs() < 1e-6 {
        (abs_val.round() as u64, String::new())
    } else {
        let rounded = (abs_val * 100.0).round() as u64;
        let whole = rounded / 100;
        let cents = rounded % 100;
        if cents == 0 {
            (whole, String::new())
        } else if cents % 10 == 0 {
            (whole, format!(".{}", cents / 10))
        } else {
            (whole, format!(".{cents:02}"))
        }
    };

    let raw_digits = int_part.to_string();
    let mut grouped = String::with_capacity(raw_digits.len() + raw_digits.len() / 3);
    for (idx, ch) in raw_digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let int_formatted: String = grouped.chars().rev().collect();

    if negative {
        format!("-{int_formatted}{frac_part}")
    } else {
        format!("{int_formatted}{frac_part}")
    }
}

/// Computes human-friendly Y-axis tick values spanning `0.0` up to a nice upper
/// bound `>= max_value`.
#[must_use]
pub fn compute_nice_ticks(max_value: f64, target_ticks: usize) -> Vec<f64> {
    let intervals = target_ticks.clamp(2, 10) as f64;
    if !max_value.is_finite() || max_value <= 0.0 {
        return (0..=4).map(|i| i as f64).collect();
    }

    let rough_step = max_value / intervals;
    let exponent = rough_step.log10().floor();
    let magnitude = 10_f64.powf(exponent);
    let normalized = rough_step / magnitude;

    let nice_factor = if normalized <= 1.0 {
        1.0
    } else if normalized <= 2.0 {
        2.0
    } else if normalized <= 2.5 {
        2.5
    } else if normalized <= 5.0 {
        5.0
    } else {
        10.0
    };

    let step = nice_factor * magnitude;
    let tick_count = (max_value / step).ceil().max(1.0) as usize;
    (0..=tick_count).map(|i| (i as f64) * step).collect()
}

/// Geometry for a single rendered bar rectangle in [`BarChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct BarRect {
    pub datum_index: usize,
    pub series_index: usize,
    pub series_key: String,
    pub value: f64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Computes grouped or stacked bar rectangle geometry within the given plot box.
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

    let n_groups = data.len() as f64;
    let group_step = plot_w / n_groups;
    let group_pad = (group_step * 0.16).min(18.0);
    let usable_group_w = (group_step - group_pad * 2.0).max(4.0);
    let baseline_y = plot_y + plot_h;
    let mut rects = Vec::with_capacity(data.len() * series_keys.len());

    if stacked {
        for (datum_index, datum) in data.iter().enumerate() {
            let x = plot_x + (datum_index as f64) * group_step + group_pad;
            let mut running = 0.0_f64;
            for (series_index, key) in series_keys.iter().enumerate() {
                let value = datum.value_for(key).max(0.0);
                let top_val = running + value;
                let y_bottom = baseline_y - (running / max_val) * plot_h;
                let y_top = baseline_y - (top_val / max_val) * plot_h;
                let height = (y_bottom - y_top).max(0.0);
                rects.push(BarRect {
                    datum_index,
                    series_index,
                    series_key: key.clone(),
                    value,
                    x,
                    y: y_top,
                    width: usable_group_w,
                    height,
                });
                running = top_val;
            }
        }
    } else {
        let n_series = series_keys.len() as f64;
        let inner_gap = if series_keys.len() > 1 { 4.0 } else { 0.0 };
        let bar_w = ((usable_group_w - inner_gap * (n_series - 1.0)) / n_series).max(2.0);
        for (datum_index, datum) in data.iter().enumerate() {
            let group_start_x = plot_x + (datum_index as f64) * group_step + group_pad;
            for (series_index, key) in series_keys.iter().enumerate() {
                let value = datum.value_for(key).max(0.0);
                let height = ((value / max_val) * plot_h).max(0.0);
                let x = group_start_x + (series_index as f64) * (bar_w + inner_gap);
                let y = baseline_y - height;
                rects.push(BarRect {
                    datum_index,
                    series_index,
                    series_key: key.clone(),
                    value,
                    x,
                    y,
                    width: bar_w,
                    height,
                });
            }
        }
    }

    rects
}

/// Builds an SVG `<path d="...">` string connecting `points` with either linear
/// segments or monotone horizontal-tangent cubic Bezier curves.
#[must_use]
pub fn build_polyline_path(points: &[(f64, f64)], smooth: bool) -> String {
    if points.is_empty() {
        return String::new();
    }
    let mut d = format!("M {:.2} {:.2}", points[0].0, points[0].1);
    if points.len() == 1 {
        return d;
    }

    for pair in points.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if smooth {
            let dx = (x1 - x0) * 0.4;
            d.push_str(&format!(
                " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
                x0 + dx,
                y0,
                x1 - dx,
                y1,
                x1,
                y1
            ));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", x1, y1));
        }
    }

    d
}

/// Builds a closed SVG area `<path d="...">` bounded by `top_points` (left to
/// right) and `bottom_points` (left to right, traversed in reverse).
#[must_use]
pub fn build_area_path(
    top_points: &[(f64, f64)],
    bottom_points: &[(f64, f64)],
    smooth: bool,
) -> String {
    if top_points.is_empty() || top_points.len() != bottom_points.len() {
        return String::new();
    }

    let mut d = build_polyline_path(top_points, smooth);
    let last_bottom = bottom_points[bottom_points.len() - 1];
    d.push_str(&format!(" L {:.2} {:.2}", last_bottom.0, last_bottom.1));

    for idx in (1..bottom_points.len()).rev() {
        let (x0, y0) = bottom_points[idx];
        let (x1, y1) = bottom_points[idx - 1];
        if smooth {
            let dx = (x0 - x1) * 0.4;
            d.push_str(&format!(
                " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
                x0 - dx,
                y0,
                x1 + dx,
                y1,
                x1,
                y1
            ));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", x1, y1));
        }
    }

    d.push_str(" Z");
    d
}

/// Converts polar coordinates `(radius, angle_deg)` (with `0°` at 12 o'clock,
/// increasing clockwise) into SVG Cartesian `(x, y)`.
#[must_use]
pub fn polar_deg_to_cartesian(cx: f64, cy: f64, radius: f64, angle_deg: f64) -> (f64, f64) {
    let rad = (angle_deg - 90.0) * PI / 180.0;
    (cx + radius * rad.cos(), cy + radius * rad.sin())
}

/// Builds a pie or donut sector SVG `<path d="...">` with a single-slice
/// `359.99°` guard to prevent degenerate full-circle arcs.
#[must_use]
pub fn build_arc_path(
    cx: f64,
    cy: f64,
    outer_r: f64,
    inner_r: f64,
    start_deg: f64,
    end_deg: f64,
) -> String {
    if outer_r <= 0.0 || !outer_r.is_finite() {
        return String::new();
    }
    let sweep = (end_deg - start_deg).clamp(0.0, 359.99);
    if sweep <= 0.0 {
        return String::new();
    }
    let clamped_end = start_deg + sweep;
    let large_arc = if sweep > 180.0 { 1 } else { 0 };

    let (ox1, oy1) = polar_deg_to_cartesian(cx, cy, outer_r, start_deg);
    let (ox2, oy2) = polar_deg_to_cartesian(cx, cy, outer_r, clamped_end);

    if inner_r > 0.0 && inner_r < outer_r {
        let (ix1, iy1) = polar_deg_to_cartesian(cx, cy, inner_r, clamped_end);
        let (ix2, iy2) = polar_deg_to_cartesian(cx, cy, inner_r, start_deg);
        format!(
            "M {ox1:.2} {oy1:.2} A {outer_r:.2} {outer_r:.2} 0 {large_arc} 1 {ox2:.2} {oy2:.2} L {ix1:.2} {iy1:.2} A {inner_r:.2} {inner_r:.2} 0 {large_arc} 0 {ix2:.2} {iy2:.2} Z"
        )
    } else {
        format!(
            "M {cx:.2} {cy:.2} L {ox1:.2} {oy1:.2} A {outer_r:.2} {outer_r:.2} 0 {large_arc} 1 {ox2:.2} {oy2:.2} Z"
        )
    }
}

/// Geometry for a single slice in [`PieChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct PieSliceGeometry {
    pub datum_index: usize,
    pub label: String,
    pub series_key: String,
    pub value: f64,
    pub percentage: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub path: String,
    pub centroid_x: f64,
    pub centroid_y: f64,
}

/// Computes pie or donut slice paths and centroids with zero-sum and
/// single-slice `359.99°` guards.
#[must_use]
pub fn compute_pie_slices(
    data: &[ChartDatum],
    value_key: Option<&str>,
    cx: f64,
    cy: f64,
    outer_r: f64,
    inner_r: f64,
) -> Vec<PieSliceGeometry> {
    let extracted: Vec<(usize, String, String, f64)> = data
        .iter()
        .enumerate()
        .map(|(idx, datum)| {
            let (series_key, raw_val) = match value_key {
                Some(k) => (k.to_owned(), datum.value_for(k)),
                None => datum
                    .values
                    .first()
                    .map(|(k, v)| (k.clone(), if v.is_finite() { *v } else { 0.0 }))
                    .unwrap_or_else(|| (datum.label.clone(), 0.0)),
            };
            (idx, datum.label.clone(), series_key, raw_val.max(0.0))
        })
        .collect();

    let total: f64 = extracted.iter().map(|(_, _, _, v)| *v).sum();
    if total <= 0.0 || !total.is_finite() {
        return Vec::new();
    }

    let mid_r = if inner_r > 0.0 && inner_r < outer_r {
        (outer_r + inner_r) * 0.5
    } else {
        outer_r * 0.62
    };

    let mut angle = 0.0_f64;
    let mut slices = Vec::with_capacity(extracted.len());
    for (datum_index, label, series_key, value) in extracted {
        if value <= 0.0 {
            continue;
        }
        let ratio = value / total;
        let sweep = (ratio * 360.0).min(359.99);
        let start_angle = angle;
        let end_angle = angle + sweep;
        let mid_angle = start_angle + sweep * 0.5;
        let (centroid_x, centroid_y) = polar_deg_to_cartesian(cx, cy, mid_r, mid_angle);
        let path = build_arc_path(cx, cy, outer_r, inner_r, start_angle, end_angle);

        slices.push(PieSliceGeometry {
            datum_index,
            label,
            series_key,
            value,
            percentage: ratio * 100.0,
            start_angle,
            end_angle,
            path,
            centroid_x,
            centroid_y,
        });
        angle = end_angle;
    }

    slices
}

/// Computes an SVG `<polygon points="...">` string for a regular concentric
/// radar grid ring with `sides` vertices.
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

/// Computes an SVG `<polygon points="...">` string for a data series on a
/// [`RadarChart`].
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
            let norm = if val.is_finite() {
                (*val / max_val).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (x, y) = polar_deg_to_cartesian(cx, cy, max_radius * norm, (i as f64) * step);
            format!("{x:.2},{y:.2}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Builds an open stroked circular arc SVG `<path d="...">` for [`RadialChart`]
/// with a `359.99°` guard.
#[must_use]
pub fn build_radial_arc_stroke_path(
    cx: f64,
    cy: f64,
    radius: f64,
    start_deg: f64,
    end_deg: f64,
) -> String {
    if radius <= 0.0 || !radius.is_finite() {
        return String::new();
    }
    let sweep = (end_deg - start_deg).clamp(0.0, 359.99);
    if sweep <= 0.0 {
        return String::new();
    }
    let clamped_end = start_deg + sweep;
    let large_arc = if sweep > 180.0 { 1 } else { 0 };
    let (x1, y1) = polar_deg_to_cartesian(cx, cy, radius, start_deg);
    let (x2, y2) = polar_deg_to_cartesian(cx, cy, radius, clamped_end);
    format!("M {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x2:.2} {y2:.2}")
}

/// Geometry for a single concentric ring in [`RadialChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct RadialBarGeometry {
    pub datum_index: usize,
    pub label: String,
    pub series_key: String,
    pub value: f64,
    pub ratio: f64,
    pub radius: f64,
    pub stroke_width: f64,
    pub track_path: String,
    pub value_path: String,
    pub tip_x: f64,
    pub tip_y: f64,
}

/// Computes concentric radial bar track and foreground arc geometry.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn compute_radial_bars(
    data: &[ChartDatum],
    value_key: Option<&str>,
    cx: f64,
    cy: f64,
    outer_r: f64,
    inner_r: f64,
    max_value: Option<f64>,
    start_angle: f64,
    end_angle: f64,
) -> Vec<RadialBarGeometry> {
    if data.is_empty() || outer_r <= inner_r || !outer_r.is_finite() || !inner_r.is_finite() {
        return Vec::new();
    }

    let extracted: Vec<(usize, String, String, f64)> = data
        .iter()
        .enumerate()
        .map(|(idx, datum)| {
            let (series_key, raw_val) = match value_key {
                Some(k) => (k.to_owned(), datum.value_for(k)),
                None => datum
                    .values
                    .first()
                    .map(|(k, v)| (k.clone(), if v.is_finite() { *v } else { 0.0 }))
                    .unwrap_or_else(|| (datum.label.clone(), 0.0)),
            };
            (idx, datum.label.clone(), series_key, raw_val.max(0.0))
        })
        .collect();

    let resolved_max = max_value
        .filter(|m| m.is_finite() && *m > 0.0)
        .unwrap_or_else(|| {
            extracted
                .iter()
                .map(|(_, _, _, v)| *v)
                .fold(0.0_f64, f64::max)
        });
    if resolved_max <= 0.0 {
        return Vec::new();
    }

    let count = extracted.len();
    let band_span = (outer_r - inner_r) / (count as f64);
    let stroke_width = (band_span * 0.65).clamp(4.0, 20.0);
    let total_sweep = (end_angle - start_angle).clamp(1.0, 359.99);

    extracted
        .into_iter()
        .enumerate()
        .map(|(ring_idx, (datum_index, label, series_key, value))| {
            let radius = outer_r - (ring_idx as f64 + 0.5) * band_span;
            let ratio = (value / resolved_max).clamp(0.0, 1.0);
            let value_end = start_angle + total_sweep * ratio;
            let track_path =
                build_radial_arc_stroke_path(cx, cy, radius, start_angle, start_angle + total_sweep);
            let value_path = build_radial_arc_stroke_path(cx, cy, radius, start_angle, value_end);
            let hit_angle = start_angle + total_sweep * (ratio * 0.5).max(0.15);
            let (tip_x, tip_y) = polar_deg_to_cartesian(cx, cy, radius, hit_angle);

            RadialBarGeometry {
                datum_index,
                label,
                series_key,
                value,
                ratio,
                radius,
                stroke_width,
                track_path,
                value_path,
                tip_x,
                tip_y,
            }
        })
        .collect()
}

fn resolve_series_keys(
    data: &[ChartDatum],
    config: Option<&ChartConfig>,
    explicit: &[String],
) -> Vec<String> {
    if !explicit.is_empty() {
        return explicit.to_vec();
    }
    if let Some(cfg) = config {
        if !cfg.is_empty() {
            return cfg.series_keys();
        }
    }
    let mut keys = Vec::new();
    for datum in data {
        for (k, _) in &datum.values {
            if !keys.contains(k) {
                keys.push(k.clone());
            }
        }
    }
    keys
}

fn sync_context_data(ctx: Option<ChartContext>, data: &[ChartDatum]) {
    if let Some(mut ctx) = ctx {
        if !data.is_empty() && *ctx.data.peek() != data {
            ctx.data.set(data.to_vec());
        }
    }
}

fn format_datum_aria_label(datum: &ChartDatum, config: Option<&ChartConfig>) -> String {
    let parts: Vec<String> = datum
        .values
        .iter()
        .map(|(key, val)| {
            let label = config
                .and_then(|c| c.get(key))
                .map(|c| c.label.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(key.as_str());
            format!("{label}: {}", format_chart_number(*val))
        })
        .collect();
    if parts.is_empty() {
        datum.label.clone()
    } else {
        format!("{}: {}", datum.label, parts.join(", "))
    }
}

// ---------------------------------------------------------------------------
// Container, Style, Tooltip, and Legend Components
// ---------------------------------------------------------------------------

/// Properties for [`ChartContainer`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartContainerProps {
    /// Series configuration mapping keys to labels and light/dark CSS colors.
    pub config: ChartConfig,
    /// Optional dataset shared via [`ChartContext`] for tooltips and legends.
    #[props(default)]
    pub data: Vec<ChartDatum>,
    /// Optional deterministic identifier used in `data-chart="chart-{id}"`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline styles appended after `--color-*` declarations.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Chart primitive, tooltip, and legend children.
    #[props(default)]
    pub children: Element,
}

/// Root chart container that provides [`ChartContext`], injects `--color-{key}`
/// CSS variables, and scopes `.dark` theme overrides via [`ChartStyle`].
#[component]
pub fn ChartContainer(props: ChartContainerProps) -> Element {
    let mut config_sig = use_signal(|| props.config.clone());
    if *config_sig.peek() != props.config {
        config_sig.set(props.config.clone());
    }

    let mut data_sig = use_signal(|| props.data.clone());
    if !props.data.is_empty() && *data_sig.peek() != props.data {
        data_sig.set(props.data.clone());
    }

    let active_index = use_signal(|| Option::<usize>::None);
    let active_series = use_signal(|| Option::<String>::None);
    let active_x_pct = use_signal(|| 50.0_f64);
    let active_y_pct = use_signal(|| 20.0_f64);

    use_context_provider(|| ChartContext {
        config: config_sig,
        data: data_sig,
        active_index,
        active_series,
        active_x_pct,
        active_y_pct,
    });

    let chart_id = format!(
        "chart-{}",
        sanitize_css_ident(props.id.as_deref().unwrap_or("default"))
    );
    let merged_class = cn2(
        "relative flex aspect-video w-full flex-col justify-center text-xs",
        props.class.as_deref(),
    );
    let inline_style = build_chart_inline_style(&props.config, props.style.as_deref());

    rsx! {
        div {
            "data-slot": "chart",
            "data-chart": "{chart_id}",
            class: "{merged_class}",
            style: "{inline_style}",
            ..props.attributes,
            ChartStyle {
                id: chart_id.clone(),
                config: props.config.clone(),
            }
            {props.children}
        }
    }
}

/// Properties for [`ChartStyle`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartStyleProps {
    /// Scoped `data-chart` identifier (for example, `"chart-revenue"`).
    #[props(into)]
    pub id: String,
    /// Series configuration whose colors are emitted as CSS custom properties.
    pub config: ChartConfig,
}

/// Emits a scoped `<style>` element defining `--color-{key}` for both light and
/// `.dark` themes.
#[component]
pub fn ChartStyle(props: ChartStyleProps) -> Element {
    let css = build_chart_style_css(&props.id, &props.config);
    if css.is_empty() {
        return rsx! {};
    }
    rsx! {
        style { "{css}" }
    }
}

/// Properties for [`ChartTooltip`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartTooltipProps {
    /// Series swatch indicator style.
    #[props(default)]
    pub indicator: ChartTooltipIndicator,
    /// Hides the category label header when `true`.
    #[props(default)]
    pub hide_label: bool,
    /// Hides series color indicators when `true`.
    #[props(default)]
    pub hide_indicator: bool,
    /// Additional CSS classes forwarded to [`ChartTooltipContent`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional CSS classes for the tooltip label element.
    #[props(default, into)]
    pub label_class: Option<String>,
    /// Optional custom tooltip content overriding the default [`ChartTooltipContent`].
    #[props(default)]
    pub children: Option<Element>,
}

/// Reactive floating tooltip overlay driven by [`ChartContext`]'s active datum
/// and pointer/focus anchor percentages.
#[component]
pub fn ChartTooltip(props: ChartTooltipProps) -> Element {
    let Some(ctx) = try_use_chart() else {
        return rsx! {};
    };
    let Some(active_idx) = (ctx.active_index)() else {
        return rsx! {};
    };

    let x_pct = (ctx.active_x_pct)().clamp(14.0, 86.0);
    let y_pct = (ctx.active_y_pct)().clamp(10.0, 85.0);
    let pos_style = format!(
        "position: absolute; left: {x_pct:.1}%; top: {y_pct:.1}%; transform: translate(-50%, -105%); pointer-events: none; z-index: 20;"
    );

    rsx! {
        div {
            "data-slot": "chart-tooltip",
            class: "pointer-events-none absolute z-20",
            style: "{pos_style}",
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

/// Properties for [`ChartTooltipContent`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartTooltipContentProps {
    /// Whether the tooltip card should render.
    #[props(default = true)]
    pub active: bool,
    /// Optional datum index looked up in [`ChartContext::data`].
    #[props(default)]
    pub datum_index: Option<usize>,
    /// Optional explicit datum rendered without reading [`ChartContext::data`].
    #[props(default)]
    pub datum: Option<ChartDatum>,
    /// Series swatch indicator style (`Dot`, `Line`, or `Dashed`).
    #[props(default)]
    pub indicator: ChartTooltipIndicator,
    /// Hides the category label header when `true`.
    #[props(default)]
    pub hide_label: bool,
    /// Hides the series color indicator when `true`.
    #[props(default)]
    pub hide_indicator: bool,
    /// Optional explicit header label overriding `datum.label`.
    #[props(default, into)]
    pub label: Option<String>,
    /// Additional CSS classes merged with `.cn-chart-tooltip`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional CSS classes for the tooltip label element.
    #[props(default, into)]
    pub label_class: Option<String>,
    /// Additional HTML attributes forwarded onto the tooltip `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled tooltip card using the `.cn-chart-tooltip` style-map marker and
/// thousands-formatted numeric values.
#[component]
pub fn ChartTooltipContent(props: ChartTooltipContentProps) -> Element {
    if !props.active {
        return rsx! {};
    }

    let ctx = try_use_chart();
    let config_snapshot = ctx.map(|c| (c.config)());
    let resolved_datum = props.datum.clone().or_else(|| {
        let c = ctx?;
        let idx = props.datum_index.or_else(|| (c.active_index)())?;
        (c.data)().get(idx).cloned()
    });

    let Some(datum) = resolved_datum else {
        return rsx! {};
    };
    if datum.values.is_empty() {
        return rsx! {};
    }

    let merged_class = cn2("cn-chart-tooltip grid min-w-32 items-start", props.class.as_deref());
    let label_cls = cn2("font-medium", props.label_class.as_deref());
    let header_label = props
        .label
        .clone()
        .unwrap_or_else(|| datum.label.clone());
    let nest_label = datum.values.len() == 1 && props.indicator != ChartTooltipIndicator::Dot;

    rsx! {
        div {
            "data-slot": "chart-tooltip-content",
            class: "{merged_class}",
            ..props.attributes,
            if !props.hide_label && !nest_label && !header_label.is_empty() {
                div { class: "{label_cls}", "{header_label}" }
            }
            div { class: "grid gap-1.5",
                for (idx, (key, value)) in datum.values.iter().enumerate() {
                    {
                        let color_var = chart_series_color_var(key, idx);
                        let series_label = config_snapshot
                            .as_ref()
                            .and_then(|c| c.get(key))
                            .map(|c| c.label.clone())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| key.clone());
                        let formatted_val = format_chart_number(*value);
                        let row_cls = cn([
                            "flex w-full flex-wrap items-stretch gap-2",
                            if props.indicator == ChartTooltipIndicator::Dot {
                                "items-center"
                            } else {
                                ""
                            },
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
                                "my-0.5 w-0 shrink-0 self-stretch border-[1.5px] border-dashed bg-transparent",
                                format!("border-color: {color_var};"),
                            ),
                        };
                        let body_cls = cn([
                            "flex flex-1 justify-between gap-4 leading-none",
                            if nest_label { "items-end" } else { "items-center" },
                        ]);

                        rsx! {
                            div {
                                key: "{key}-{idx}",
                                class: "{row_cls}",
                                if !props.hide_indicator {
                                    div {
                                        class: "{ind_cls}",
                                        style: "{ind_style}",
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

/// Properties for [`ChartLegend`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartLegendProps {
    /// Vertical placement alignment (`Top` or `Bottom`).
    #[props(default)]
    pub align: ChartLegendAlign,
    /// Hides the colored swatch box when `true`.
    #[props(default)]
    pub hide_icon: bool,
    /// Additional CSS classes forwarded to [`ChartLegendContent`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Optional custom legend content overriding [`ChartLegendContent`].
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
            class: props.class,
        }
    }
}

/// Properties for [`ChartLegendContent`].
#[derive(Props, Clone, PartialEq)]
pub struct ChartLegendContentProps {
    /// Vertical placement alignment (`Top` or `Bottom`).
    #[props(default)]
    pub align: ChartLegendAlign,
    /// Hides the colored swatch box when `true`.
    #[props(default)]
    pub hide_icon: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the legend `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Interactive legend bar displaying configured series swatches and updating
/// [`ChartContext::active_series`] on hover, focus, or click.
#[component]
pub fn ChartLegendContent(props: ChartLegendContentProps) -> Element {
    let Some(ctx) = try_use_chart() else {
        return rsx! {};
    };
    let config = (ctx.config)();
    let keys = config.series_keys();
    if keys.is_empty() {
        return rsx! {};
    }

    let active_series = (ctx.active_series)();
    let align_cls = match props.align {
        ChartLegendAlign::Top => "pb-3",
        ChartLegendAlign::Bottom => "pt-3",
    };
    let merged_class = cn([
        "flex flex-wrap items-center justify-center gap-4",
        align_cls,
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "chart-legend",
            class: "{merged_class}",
            ..props.attributes,
            for (idx, key) in keys.into_iter().enumerate() {
                {
                    let label = config
                        .get(&key)
                        .map(|c| c.label.clone())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| key.clone());
                    let color_var = chart_series_color_var(&key, idx);
                    let is_dimmed = active_series
                        .as_deref()
                        .is_some_and(|active| active != key.as_str());
                    let item_cls = cn([
                        "flex items-center gap-1.5 rounded-xs bg-transparent text-xs text-foreground transition-opacity cursor-pointer focus-visible:outline-2 focus-visible:outline-ring",
                        if is_dimmed { "opacity-40" } else { "opacity-100" },
                    ]);

                    let mut ctx_enter = ctx;
                    let key_enter = key.clone();
                    let mut ctx_leave = ctx;
                    let key_leave = key.clone();
                    let mut ctx_focus = ctx;
                    let key_focus = key.clone();
                    let mut ctx_blur = ctx;
                    let key_blur = key.clone();
                    let mut ctx_click = ctx;
                    let key_click = key.clone();

                    rsx! {
                        button {
                            key: "{key}",
                            r#type: "button",
                            "data-slot": "chart-legend-item",
                            "data-series": "{key}",
                            class: "{item_cls}",
                            onmouseenter: move |_| {
                                ctx_enter.active_series.set(Some(key_enter.clone()));
                            },
                            onmouseleave: move |_| {
                                if ctx_leave.active_series.peek().as_deref() == Some(key_leave.as_str()) {
                                    ctx_leave.active_series.set(None);
                                }
                            },
                            onfocus: move |_| {
                                ctx_focus.active_series.set(Some(key_focus.clone()));
                            },
                            onblur: move |_| {
                                if ctx_blur.active_series.peek().as_deref() == Some(key_blur.as_str()) {
                                    ctx_blur.active_series.set(None);
                                }
                            },
                            onclick: move |_| {
                                if ctx_click.active_series.peek().as_deref() == Some(key_click.as_str()) {
                                    ctx_click.active_series.set(None);
                                } else {
                                    ctx_click.active_series.set(Some(key_click.clone()));
                                }
                            },
                            if !props.hide_icon {
                                span {
                                    class: "h-2 w-2 shrink-0 rounded-[2px]",
                                    style: "background-color: {color_var};",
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

// ---------------------------------------------------------------------------
// 1. BarChart
// ---------------------------------------------------------------------------

/// Properties for [`BarChart`].
#[derive(Props, Clone, PartialEq)]
pub struct BarChartProps {
    /// Categorized series dataset.
    pub data: Vec<ChartDatum>,
    /// Explicit ordered series keys; defaults to [`ChartConfig`] or dataset keys.
    #[props(default)]
    pub series: Vec<String>,
    /// Renders stacked vertical bars when `true`, or grouped bars when `false`.
    #[props(default)]
    pub stacked: bool,
    /// Corner radius applied to bar rectangles in viewBox units.
    #[props(default = 4.0)]
    pub bar_radius: f64,
    /// Renders horizontal cartesian grid lines when `true`.
    #[props(default = true)]
    pub show_grid: bool,
    /// Renders X-axis category labels when `true`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders Y-axis tick labels when `true`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Additional CSS classes merged onto the chart wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the chart wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dual-host pure RSX SVG bar chart supporting grouped and stacked modes.
#[component]
pub fn BarChart(props: BarChartProps) -> Element {
    const W: f64 = 600.0;
    const H: f64 = 300.0;
    const PLOT_X: f64 = 48.0;
    const PLOT_Y: f64 = 16.0;
    const PLOT_W: f64 = 536.0;
    const PLOT_H: f64 = 244.0;

    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let max_raw = if props.stacked {
        props
            .data
            .iter()
            .map(|d| {
                series_keys
                    .iter()
                    .map(|k| d.value_for(k).max(0.0))
                    .sum::<f64>()
            })
            .fold(0.0_f64, f64::max)
    } else {
        props
            .data
            .iter()
            .flat_map(|d| series_keys.iter().map(|k| d.value_for(k).max(0.0)))
            .fold(0.0_f64, f64::max)
    };

    let ticks = compute_nice_ticks(max_raw, 4);
    let max_val = ticks.last().copied().unwrap_or(1.0).max(1.0);
    let bars = compute_bar_rects(
        &props.data,
        &series_keys,
        PLOT_X,
        PLOT_Y,
        PLOT_W,
        PLOT_H,
        max_val,
        props.stacked,
    );

    let n_groups = props.data.len().max(1) as f64;
    let group_step = PLOT_W / n_groups;
    let wrapper_class = cn2("relative w-full h-full", props.class.as_deref());
    let rx = props.bar_radius.max(0.0);
    let plot_x_end = PLOT_X + PLOT_W;
    let y_label_x = PLOT_X - 8.0;

    rsx! {
        div {
            "data-slot": "chart-bar",
            class: "{wrapper_class}",
            style: "position: relative; width: 100%; height: 100%;",
            ..props.attributes,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 600 300",
                class: "h-full w-full block",
                if props.show_grid {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = PLOT_Y + PLOT_H - (*tick / max_val) * PLOT_H;
                                rsx! {
                                    line {
                                        key: "grid-{idx}",
                                        x1: "{PLOT_X:.2}",
                                        y1: "{y:.2}",
                                        x2: "{plot_x_end:.2}",
                                        y2: "{y:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        "stroke-dasharray": "3 3",
                                        style: "color: var(--border);",
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_y_axis {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = PLOT_Y + PLOT_H - (*tick / max_val) * PLOT_H;
                                let label = format_chart_number(*tick);
                                rsx! {
                                    text {
                                        key: "ytick-{idx}",
                                        x: "{y_label_x:.2}",
                                        y: "{y:.2}",
                                        "text-anchor": "end",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
                g {
                    for bar in bars.iter() {
                        {
                            let color_style =
                                chart_series_color_style(&bar.series_key, bar.series_index);
                            let opacity = if active_series
                                .as_deref()
                                .is_some_and(|s| s != bar.series_key.as_str())
                            {
                                "0.25"
                            } else {
                                "1"
                            };
                            let (bx, by, bw, bh) = (bar.x, bar.y, bar.width, bar.height);
                            let (d_idx, s_idx) = (bar.datum_index, bar.series_index);
                            rsx! {
                                rect {
                                    key: "bar-{d_idx}-{s_idx}",
                                    x: "{bx:.2}",
                                    y: "{by:.2}",
                                    width: "{bw:.2}",
                                    height: "{bh:.2}",
                                    rx: "{rx:.2}",
                                    ry: "{rx:.2}",
                                    fill: "currentColor",
                                    "fill-opacity": "{opacity}",
                                    style: "{color_style}",
                                }
                            }
                        }
                    }
                }
                if props.show_x_axis {
                    g {
                        for (idx, datum) in props.data.iter().enumerate() {
                            {
                                let cx = PLOT_X + (idx as f64 + 0.5) * group_step;
                                let y = PLOT_Y + PLOT_H + 18.0;
                                rsx! {
                                    text {
                                        key: "xtick-{idx}",
                                        x: "{cx:.2}",
                                        y: "{y:.2}",
                                        "text-anchor": "middle",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{datum.label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let left_pct = ((PLOT_X + (idx as f64) * group_step) / W) * 100.0;
                    let width_pct = (group_step / W) * 100.0;
                    let top_pct = (PLOT_Y / H) * 100.0;
                    let height_pct = (PLOT_H / H) * 100.0;
                    let anchor_x_pct = left_pct + width_pct * 0.5;
                    let peak = if props.stacked {
                        series_keys.iter().map(|k| datum.value_for(k).max(0.0)).sum::<f64>()
                    } else {
                        series_keys
                            .iter()
                            .map(|k| datum.value_for(k).max(0.0))
                            .fold(0.0_f64, f64::max)
                    };
                    let anchor_y_pct =
                        ((PLOT_Y + PLOT_H - (peak / max_val) * PLOT_H) / H) * 100.0;
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_pct:.2}%; top: {top_pct:.2}%; width: {width_pct:.2}%; height: {height_pct:.2}%; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "bar-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "absolute cursor-pointer rounded-xs bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onmouseenter: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 2. LineChart
// ---------------------------------------------------------------------------

/// Properties for [`LineChart`].
#[derive(Props, Clone, PartialEq)]
pub struct LineChartProps {
    /// Categorized series dataset.
    pub data: Vec<ChartDatum>,
    /// Explicit ordered series keys; defaults to [`ChartConfig`] or dataset keys.
    #[props(default)]
    pub series: Vec<String>,
    /// Uses smooth cubic Bezier curves when `true`, or linear segments when `false`.
    #[props(default = true)]
    pub smooth: bool,
    /// Renders circular point markers on each vertex when `true`.
    #[props(default = true)]
    pub show_dots: bool,
    /// Renders horizontal cartesian grid lines when `true`.
    #[props(default = true)]
    pub show_grid: bool,
    /// Renders X-axis category labels when `true`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders Y-axis tick labels when `true`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Line stroke thickness in viewBox units.
    #[props(default = 2.0)]
    pub stroke_width: f64,
    /// Additional CSS classes merged onto the chart wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the chart wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dual-host pure RSX SVG line chart supporting smooth curves, linear segments,
/// and interactive vertex dots.
#[component]
pub fn LineChart(props: LineChartProps) -> Element {
    const W: f64 = 600.0;
    const H: f64 = 300.0;
    const PLOT_X: f64 = 48.0;
    const PLOT_Y: f64 = 16.0;
    const PLOT_W: f64 = 536.0;
    const PLOT_H: f64 = 244.0;

    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let active_index = ctx.and_then(|c| (c.active_index)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let max_raw = props
        .data
        .iter()
        .flat_map(|d| series_keys.iter().map(|k| d.value_for(k).max(0.0)))
        .fold(0.0_f64, f64::max);
    let ticks = compute_nice_ticks(max_raw, 4);
    let max_val = ticks.last().copied().unwrap_or(1.0).max(1.0);

    let count = props.data.len();
    let x_for_idx = |idx: usize| -> f64 {
        if count <= 1 {
            PLOT_X + PLOT_W * 0.5
        } else {
            PLOT_X + (idx as f64 / (count - 1) as f64) * PLOT_W
        }
    };

    let series_paths: Vec<(usize, String, String, Vec<(f64, f64)>)> = series_keys
        .iter()
        .enumerate()
        .map(|(s_idx, key)| {
            let pts: Vec<(f64, f64)> = props
                .data
                .iter()
                .enumerate()
                .map(|(d_idx, datum)| {
                    let x = x_for_idx(d_idx);
                    let y = PLOT_Y + PLOT_H - (datum.value_for(key).max(0.0) / max_val) * PLOT_H;
                    (x, y)
                })
                .collect();
            let path = build_polyline_path(&pts, props.smooth);
            (s_idx, key.clone(), path, pts)
        })
        .collect();

    let wrapper_class = cn2("relative w-full h-full", props.class.as_deref());
    let hit_col_w = if count <= 1 {
        PLOT_W
    } else {
        PLOT_W / (count as f64)
    };
    let plot_x_end = PLOT_X + PLOT_W;
    let plot_y_end = PLOT_Y + PLOT_H;
    let y_label_x = PLOT_X - 8.0;
    let sw = props.stroke_width;
    let active_cursor_x = active_index.filter(|&i| i < count).map(&x_for_idx);

    rsx! {
        div {
            "data-slot": "chart-line",
            class: "{wrapper_class}",
            style: "position: relative; width: 100%; height: 100%;",
            ..props.attributes,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 600 300",
                class: "h-full w-full block",
                if props.show_grid {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = PLOT_Y + PLOT_H - (*tick / max_val) * PLOT_H;
                                rsx! {
                                    line {
                                        key: "grid-{idx}",
                                        x1: "{PLOT_X:.2}",
                                        y1: "{y:.2}",
                                        x2: "{plot_x_end:.2}",
                                        y2: "{y:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        "stroke-dasharray": "3 3",
                                        style: "color: var(--border);",
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_y_axis {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = PLOT_Y + PLOT_H - (*tick / max_val) * PLOT_H;
                                let label = format_chart_number(*tick);
                                rsx! {
                                    text {
                                        key: "ytick-{idx}",
                                        x: "{y_label_x:.2}",
                                        y: "{y:.2}",
                                        "text-anchor": "end",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(cx) = active_cursor_x {
                    line {
                        x1: "{cx:.2}",
                        y1: "{PLOT_Y:.2}",
                        x2: "{cx:.2}",
                        y2: "{plot_y_end:.2}",
                        stroke: "currentColor",
                        stroke_width: "1",
                        style: "color: var(--border);",
                    }
                }
                for (s_idx, key, path, pts) in series_paths.iter() {
                    {
                        let color_style = chart_series_color_style(key, *s_idx);
                        let opacity = if active_series
                            .as_deref()
                            .is_some_and(|s| s != key.as_str())
                        {
                            "0.25"
                        } else {
                            "1"
                        };
                        rsx! {
                            g { key: "line-series-{key}",
                                if !path.is_empty() {
                                    path {
                                        d: "{path}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "{sw:.2}",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "stroke-opacity": "{opacity}",
                                        style: "{color_style}",
                                    }
                                }
                                if props.show_dots {
                                    for (d_idx, (px, py)) in pts.iter().enumerate() {
                                        {
                                            let r = if active_index == Some(d_idx) { 5.0 } else { 3.5 };
                                            rsx! {
                                                circle {
                                                    key: "dot-{key}-{d_idx}",
                                                    cx: "{px:.2}",
                                                    cy: "{py:.2}",
                                                    r: "{r:.2}",
                                                    fill: "currentColor",
                                                    "fill-opacity": "{opacity}",
                                                    style: "{color_style}",
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_x_axis {
                    g {
                        for (idx, datum) in props.data.iter().enumerate() {
                            {
                                let cx = x_for_idx(idx);
                                let y = PLOT_Y + PLOT_H + 18.0;
                                rsx! {
                                    text {
                                        key: "xtick-{idx}",
                                        x: "{cx:.2}",
                                        y: "{y:.2}",
                                        "text-anchor": "middle",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{datum.label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let cx = x_for_idx(idx);
                    let left_px = (cx - hit_col_w * 0.5).max(PLOT_X);
                    let right_px = (cx + hit_col_w * 0.5).min(PLOT_X + PLOT_W);
                    let left_pct = (left_px / W) * 100.0;
                    let width_pct = ((right_px - left_px).max(12.0) / W) * 100.0;
                    let top_pct = (PLOT_Y / H) * 100.0;
                    let height_pct = (PLOT_H / H) * 100.0;
                    let anchor_x_pct = (cx / W) * 100.0;
                    let peak = series_keys
                        .iter()
                        .map(|k| datum.value_for(k).max(0.0))
                        .fold(0.0_f64, f64::max);
                    let anchor_y_pct =
                        ((PLOT_Y + PLOT_H - (peak / max_val) * PLOT_H) / H) * 100.0;
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_pct:.2}%; top: {top_pct:.2}%; width: {width_pct:.2}%; height: {height_pct:.2}%; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "line-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "absolute cursor-pointer rounded-xs bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onmouseenter: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 3. AreaChart
// ---------------------------------------------------------------------------

/// Properties for [`AreaChart`].
#[derive(Props, Clone, PartialEq)]
pub struct AreaChartProps {
    /// Categorized series dataset.
    pub data: Vec<ChartDatum>,
    /// Explicit ordered series keys; defaults to [`ChartConfig`] or dataset keys.
    #[props(default)]
    pub series: Vec<String>,
    /// Stacks areas cumulatively when `true`, or overlays them from baseline when `false`.
    #[props(default)]
    pub stacked: bool,
    /// Uses smooth cubic Bezier curves when `true`, or linear segments when `false`.
    #[props(default = true)]
    pub smooth: bool,
    /// Renders horizontal cartesian grid lines when `true`.
    #[props(default = true)]
    pub show_grid: bool,
    /// Renders X-axis category labels when `true`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders Y-axis tick labels when `true`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Opacity applied to the shaded area fill (`0.0..=1.0`).
    #[props(default = 0.25)]
    pub fill_opacity: f64,
    /// Top stroke thickness in viewBox units.
    #[props(default = 2.0)]
    pub stroke_width: f64,
    /// Additional CSS classes merged onto the chart wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the chart wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dual-host pure RSX SVG area chart supporting stacked and smooth variants.
#[component]
pub fn AreaChart(props: AreaChartProps) -> Element {
    const W: f64 = 600.0;
    const H: f64 = 300.0;
    const PLOT_X: f64 = 48.0;
    const PLOT_Y: f64 = 16.0;
    const PLOT_W: f64 = 536.0;
    const PLOT_H: f64 = 244.0;
    const BASELINE_Y: f64 = PLOT_Y + PLOT_H;

    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let active_index = ctx.and_then(|c| (c.active_index)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let max_raw = if props.stacked {
        props
            .data
            .iter()
            .map(|d| {
                series_keys
                    .iter()
                    .map(|k| d.value_for(k).max(0.0))
                    .sum::<f64>()
            })
            .fold(0.0_f64, f64::max)
    } else {
        props
            .data
            .iter()
            .flat_map(|d| series_keys.iter().map(|k| d.value_for(k).max(0.0)))
            .fold(0.0_f64, f64::max)
    };
    let ticks = compute_nice_ticks(max_raw, 4);
    let max_val = ticks.last().copied().unwrap_or(1.0).max(1.0);

    let count = props.data.len();
    let x_for_idx = |idx: usize| -> f64 {
        if count <= 1 {
            PLOT_X + PLOT_W * 0.5
        } else {
            PLOT_X + (idx as f64 / (count - 1) as f64) * PLOT_W
        }
    };

    let mut cumulative = vec![0.0_f64; count];
    let mut series_areas: Vec<(usize, String, String, String)> =
        Vec::with_capacity(series_keys.len());

    for (s_idx, key) in series_keys.iter().enumerate() {
        let mut top_pts = Vec::with_capacity(count);
        let mut bottom_pts = Vec::with_capacity(count);
        for (d_idx, datum) in props.data.iter().enumerate() {
            let x = x_for_idx(d_idx);
            let val = datum.value_for(key).max(0.0);
            let base_val = if props.stacked { cumulative[d_idx] } else { 0.0 };
            let top_val = base_val + val;
            if props.stacked {
                cumulative[d_idx] = top_val;
            }
            let y_bottom = BASELINE_Y - (base_val / max_val) * PLOT_H;
            let y_top = BASELINE_Y - (top_val / max_val) * PLOT_H;
            bottom_pts.push((x, y_bottom));
            top_pts.push((x, y_top));
        }
        let area_d = build_area_path(&top_pts, &bottom_pts, props.smooth);
        let stroke_d = build_polyline_path(&top_pts, props.smooth);
        series_areas.push((s_idx, key.clone(), area_d, stroke_d));
    }

    let wrapper_class = cn2("relative w-full h-full", props.class.as_deref());
    let hit_col_w = if count <= 1 {
        PLOT_W
    } else {
        PLOT_W / (count as f64)
    };
    let base_fill_opacity = props.fill_opacity.clamp(0.0, 1.0);
    let plot_x_end = PLOT_X + PLOT_W;
    let y_label_x = PLOT_X - 8.0;
    let sw = props.stroke_width;
    let active_cursor_x = active_index.filter(|&i| i < count).map(&x_for_idx);

    rsx! {
        div {
            "data-slot": "chart-area",
            class: "{wrapper_class}",
            style: "position: relative; width: 100%; height: 100%;",
            ..props.attributes,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 600 300",
                class: "h-full w-full block",
                if props.show_grid {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = BASELINE_Y - (*tick / max_val) * PLOT_H;
                                rsx! {
                                    line {
                                        key: "grid-{idx}",
                                        x1: "{PLOT_X:.2}",
                                        y1: "{y:.2}",
                                        x2: "{plot_x_end:.2}",
                                        y2: "{y:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        "stroke-dasharray": "3 3",
                                        style: "color: var(--border);",
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_y_axis {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = BASELINE_Y - (*tick / max_val) * PLOT_H;
                                let label = format_chart_number(*tick);
                                rsx! {
                                    text {
                                        key: "ytick-{idx}",
                                        x: "{y_label_x:.2}",
                                        y: "{y:.2}",
                                        "text-anchor": "end",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
                for (s_idx, key, area_d, stroke_d) in series_areas.iter() {
                    {
                        let color_style = chart_series_color_style(key, *s_idx);
                        let dimmed = active_series
                            .as_deref()
                            .is_some_and(|s| s != key.as_str());
                        let fill_op = if dimmed {
                            base_fill_opacity * 0.25
                        } else {
                            base_fill_opacity
                        };
                        let stroke_op = if dimmed { "0.25" } else { "1" };

                        rsx! {
                            g { key: "area-series-{key}",
                                if !area_d.is_empty() {
                                    path {
                                        d: "{area_d}",
                                        fill: "currentColor",
                                        "fill-opacity": "{fill_op:.2}",
                                        stroke: "none",
                                        style: "{color_style}",
                                    }
                                }
                                if !stroke_d.is_empty() {
                                    path {
                                        d: "{stroke_d}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "{sw:.2}",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "stroke-opacity": "{stroke_op}",
                                        style: "{color_style}",
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(cx) = active_cursor_x {
                    line {
                        x1: "{cx:.2}",
                        y1: "{PLOT_Y:.2}",
                        x2: "{cx:.2}",
                        y2: "{BASELINE_Y:.2}",
                        stroke: "currentColor",
                        stroke_width: "1",
                        style: "color: var(--border);",
                    }
                }
                if props.show_x_axis {
                    g {
                        for (idx, datum) in props.data.iter().enumerate() {
                            {
                                let cx = x_for_idx(idx);
                                let y = BASELINE_Y + 18.0;
                                rsx! {
                                    text {
                                        key: "xtick-{idx}",
                                        x: "{cx:.2}",
                                        y: "{y:.2}",
                                        "text-anchor": "middle",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{datum.label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let cx = x_for_idx(idx);
                    let left_px = (cx - hit_col_w * 0.5).max(PLOT_X);
                    let right_px = (cx + hit_col_w * 0.5).min(PLOT_X + PLOT_W);
                    let left_pct = (left_px / W) * 100.0;
                    let width_pct = ((right_px - left_px).max(12.0) / W) * 100.0;
                    let top_pct = (PLOT_Y / H) * 100.0;
                    let height_pct = (PLOT_H / H) * 100.0;
                    let anchor_x_pct = (cx / W) * 100.0;
                    let peak = if props.stacked {
                        series_keys.iter().map(|k| datum.value_for(k).max(0.0)).sum::<f64>()
                    } else {
                        series_keys
                            .iter()
                            .map(|k| datum.value_for(k).max(0.0))
                            .fold(0.0_f64, f64::max)
                    };
                    let anchor_y_pct =
                        ((BASELINE_Y - (peak / max_val) * PLOT_H) / H) * 100.0;
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_pct:.2}%; top: {top_pct:.2}%; width: {width_pct:.2}%; height: {height_pct:.2}%; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "area-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "absolute cursor-pointer rounded-xs bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onmouseenter: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 4. PieChart
// ---------------------------------------------------------------------------

/// Properties for [`PieChart`].
#[derive(Props, Clone, PartialEq)]
pub struct PieChartProps {
    /// Slice dataset; each datum contributes one slice.
    pub data: Vec<ChartDatum>,
    /// Optional series key to read from each datum; defaults to each datum's first value.
    #[props(default, into)]
    pub value_key: Option<String>,
    /// Inner cutout radius in viewBox units (`0.0` for pie, `> 0.0` for donut).
    #[props(default = 0.0)]
    pub inner_radius: f64,
    /// Outer radius in viewBox units.
    #[props(default = 100.0)]
    pub outer_radius: f64,
    /// Renders percentage labels near slice centroids when `true`.
    #[props(default = true)]
    pub show_labels: bool,
    /// Additional CSS classes merged onto the chart wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the chart wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dual-host pure RSX SVG pie and donut chart with centroid hit targets.
#[component]
pub fn PieChart(props: PieChartProps) -> Element {
    const W: f64 = 320.0;
    const H: f64 = 260.0;
    const CX: f64 = 160.0;
    const CY: f64 = 130.0;

    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());

    let slices = compute_pie_slices(
        &props.data,
        props.value_key.as_deref(),
        CX,
        CY,
        props.outer_radius.clamp(16.0, 120.0),
        props.inner_radius.max(0.0),
    );
    let wrapper_class = cn2("relative w-full h-full", props.class.as_deref());

    rsx! {
        div {
            "data-slot": "chart-pie",
            class: "{wrapper_class}",
            style: "position: relative; width: 100%; height: 100%;",
            ..props.attributes,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 320 260",
                class: "h-full w-full block",
                g {
                    for (slice_idx, slice) in slices.iter().enumerate() {
                        {
                            let color_style =
                                chart_series_color_style(&slice.series_key, slice_idx);
                            let opacity = if active_series
                                .as_deref()
                                .is_some_and(|s| s != slice.series_key.as_str())
                            {
                                "0.3"
                            } else {
                                "1"
                            };
                            rsx! {
                                path {
                                    key: "pie-slice-{slice.datum_index}",
                                    d: "{slice.path}",
                                    fill: "currentColor",
                                    "fill-opacity": "{opacity}",
                                    style: "{color_style}",
                                }
                            }
                        }
                    }
                }
                if props.show_labels {
                    g {
                        for slice in slices.iter() {
                            if slice.percentage >= 8.0 {
                                {
                                    let d_idx = slice.datum_index;
                                    let cx = slice.centroid_x;
                                    let cy = slice.centroid_y;
                                    let pct_text = format!("{:.0}%", slice.percentage);
                                    rsx! {
                                        text {
                                            key: "pie-label-{d_idx}",
                                            x: "{cx:.2}",
                                            y: "{cy:.2}",
                                            "text-anchor": "middle",
                                            "dominant-baseline": "middle",
                                            "font-size": "11",
                                            fill: "currentColor",
                                            style: "color: var(--background);",
                                            "{pct_text}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for slice in slices.iter() {
                {
                    let idx = slice.datum_index;
                    let anchor_x_pct = (slice.centroid_x / W) * 100.0;
                    let anchor_y_pct = (slice.centroid_y / H) * 100.0;
                    let left_pct = (anchor_x_pct - 8.0).clamp(0.0, 84.0);
                    let top_pct = (anchor_y_pct - 8.0).clamp(0.0, 84.0);
                    let aria_label = props
                        .data
                        .get(idx)
                        .map(|d| format_datum_aria_label(d, config.as_ref()))
                        .unwrap_or_else(|| slice.label.clone());
                    let series_for_enter = slice.series_key.clone();
                    let series_for_focus = slice.series_key.clone();
                    let series_for_click = slice.series_key.clone();
                    let btn_style = format!(
                        "position: absolute; left: {left_pct:.2}%; top: {top_pct:.2}%; width: 16%; height: 16%; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "pie-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "absolute cursor-pointer rounded-full bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onmouseenter: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(
                                        idx,
                                        Some(series_for_enter.clone()),
                                        anchor_x_pct,
                                        anchor_y_pct,
                                    );
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(
                                        idx,
                                        Some(series_for_focus.clone()),
                                        anchor_x_pct,
                                        anchor_y_pct,
                                    );
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(
                                        idx,
                                        Some(series_for_click.clone()),
                                        anchor_x_pct,
                                        anchor_y_pct,
                                    );
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 5. RadarChart
// ---------------------------------------------------------------------------

/// Properties for [`RadarChart`].
#[derive(Props, Clone, PartialEq)]
pub struct RadarChartProps {
    /// Axis dataset; each datum forms one polar axis spoke.
    pub data: Vec<ChartDatum>,
    /// Explicit ordered series keys; defaults to [`ChartConfig`] or dataset keys.
    #[props(default)]
    pub series: Vec<String>,
    /// Number of concentric grid rings.
    #[props(default = 4)]
    pub grid_levels: usize,
    /// Renders concentric polar polygon grid rings and spokes when `true`.
    #[props(default = true)]
    pub show_grid: bool,
    /// Renders axis labels around the outer perimeter when `true`.
    #[props(default = true)]
    pub show_labels: bool,
    /// Opacity applied to each series polygon fill (`0.0..=1.0`).
    #[props(default = 0.25)]
    pub fill_opacity: f64,
    /// Additional CSS classes merged onto the chart wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the chart wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dual-host pure RSX SVG radar chart with concentric polar grid, spokes,
/// series polygons, and vertex hit targets.
#[component]
pub fn RadarChart(props: RadarChartProps) -> Element {
    const W: f64 = 320.0;
    const H: f64 = 260.0;
    const CX: f64 = 160.0;
    const CY: f64 = 130.0;
    const MAX_R: f64 = 90.0;

    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let sides = props.data.len();
    let max_val = props
        .data
        .iter()
        .flat_map(|d| series_keys.iter().map(|k| d.value_for(k).max(0.0)))
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let levels = props.grid_levels.clamp(1, 8);
    let angle_step = if sides > 0 { 360.0 / sides as f64 } else { 0.0 };
    let base_fill_op = props.fill_opacity.clamp(0.0, 1.0);
    let wrapper_class = cn2("relative w-full h-full", props.class.as_deref());

    rsx! {
        div {
            "data-slot": "chart-radar",
            class: "{wrapper_class}",
            style: "position: relative; width: 100%; height: 100%;",
            ..props.attributes,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 320 260",
                class: "h-full w-full block",
                if props.show_grid && sides >= 3 {
                    g {
                        for lvl in 1..=levels {
                            {
                                let r = MAX_R * (lvl as f64 / levels as f64);
                                let pts = build_radar_grid_polygon_points(CX, CY, r, sides);
                                rsx! {
                                    polygon {
                                        key: "radar-ring-{lvl}",
                                        points: "{pts}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        style: "color: var(--border);",
                                    }
                                }
                            }
                        }
                        for idx in 0..sides {
                            {
                                let (sx, sy) =
                                    polar_deg_to_cartesian(CX, CY, MAX_R, (idx as f64) * angle_step);
                                rsx! {
                                    line {
                                        key: "radar-spoke-{idx}",
                                        x1: "{CX:.2}",
                                        y1: "{CY:.2}",
                                        x2: "{sx:.2}",
                                        y2: "{sy:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        style: "color: var(--border);",
                                    }
                                }
                            }
                        }
                    }
                }
                if sides >= 3 {
                    g {
                        for (s_idx, key) in series_keys.iter().enumerate() {
                            {
                                let vals: Vec<f64> = props
                                    .data
                                    .iter()
                                    .map(|d| d.value_for(key).max(0.0))
                                    .collect();
                                let pts = build_radar_polygon_points(CX, CY, MAX_R, &vals, max_val);
                                let color_style = chart_series_color_style(key, s_idx);
                                let dimmed = active_series
                                    .as_deref()
                                    .is_some_and(|s| s != key.as_str());
                                let fill_op = if dimmed { base_fill_op * 0.25 } else { base_fill_op };
                                let stroke_op = if dimmed { "0.25" } else { "1" };

                                rsx! {
                                    polygon {
                                        key: "radar-series-{key}",
                                        points: "{pts}",
                                        fill: "currentColor",
                                        "fill-opacity": "{fill_op:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        "stroke-opacity": "{stroke_op}",
                                        style: "{color_style}",
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_labels && sides > 0 {
                    g {
                        for (idx, datum) in props.data.iter().enumerate() {
                            {
                                let (lx, ly) = polar_deg_to_cartesian(
                                    CX,
                                    CY,
                                    MAX_R + 18.0,
                                    (idx as f64) * angle_step,
                                );
                                rsx! {
                                    text {
                                        key: "radar-label-{idx}",
                                        x: "{lx:.2}",
                                        y: "{ly:.2}",
                                        "text-anchor": "middle",
                                        "dominant-baseline": "middle",
                                        "font-size": "11",
                                        fill: "currentColor",
                                        style: "color: var(--muted-foreground);",
                                        "{datum.label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let (vx, vy) = polar_deg_to_cartesian(
                        CX,
                        CY,
                        MAX_R * 0.72,
                        (idx as f64) * angle_step,
                    );
                    let anchor_x_pct = (vx / W) * 100.0;
                    let anchor_y_pct = (vy / H) * 100.0;
                    let left_pct = (anchor_x_pct - 7.0).clamp(0.0, 86.0);
                    let top_pct = (anchor_y_pct - 7.0).clamp(0.0, 86.0);
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_pct:.2}%; top: {top_pct:.2}%; width: 14%; height: 14%; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "radar-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "absolute cursor-pointer rounded-full bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onmouseenter: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(idx, None, anchor_x_pct, anchor_y_pct);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 6. RadialChart
// ---------------------------------------------------------------------------

/// Properties for [`RadialChart`].
#[derive(Props, Clone, PartialEq)]
pub struct RadialChartProps {
    /// Concentric ring dataset; each datum contributes one radial arc.
    pub data: Vec<ChartDatum>,
    /// Optional series key to read from each datum; defaults to each datum's first value.
    #[props(default, into)]
    pub value_key: Option<String>,
    /// Optional explicit scale ceiling; defaults to the maximum datum value.
    #[props(default)]
    pub max_value: Option<f64>,
    /// Innermost ring radius in viewBox units.
    #[props(default = 44.0)]
    pub inner_radius: f64,
    /// Outermost ring radius in viewBox units.
    #[props(default = 104.0)]
    pub outer_radius: f64,
    /// Starting sweep angle in degrees (`0°` at 12 o'clock).
    #[props(default = 0.0)]
    pub start_angle: f64,
    /// Ending sweep angle in degrees (`360°` for full circle).
    #[props(default = 360.0)]
    pub end_angle: f64,
    /// Renders muted background tracks behind each radial arc when `true`.
    #[props(default = true)]
    pub show_track: bool,
    /// Additional CSS classes merged onto the chart wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the chart wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dual-host pure RSX SVG concentric radial bar chart.
#[component]
pub fn RadialChart(props: RadialChartProps) -> Element {
    const W: f64 = 320.0;
    const H: f64 = 260.0;
    const CX: f64 = 160.0;
    const CY: f64 = 130.0;

    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());

    let bars = compute_radial_bars(
        &props.data,
        props.value_key.as_deref(),
        CX,
        CY,
        props.outer_radius.clamp(24.0, 120.0),
        props.inner_radius.clamp(12.0, 110.0),
        props.max_value,
        props.start_angle,
        props.end_angle,
    );
    let wrapper_class = cn2("relative w-full h-full", props.class.as_deref());

    rsx! {
        div {
            "data-slot": "chart-radial",
            class: "{wrapper_class}",
            style: "position: relative; width: 100%; height: 100%;",
            ..props.attributes,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 320 260",
                class: "h-full w-full block",
                for (ring_idx, bar) in bars.iter().enumerate() {
                    {
                        let color_style = chart_series_color_style(&bar.series_key, ring_idx);
                        let opacity = if active_series
                            .as_deref()
                            .is_some_and(|s| s != bar.series_key.as_str())
                        {
                            "0.3"
                        } else {
                            "1"
                        };
                        let d_idx = bar.datum_index;
                        let sw = bar.stroke_width;
                        let track_d = bar.track_path.as_str();
                        let value_d = bar.value_path.as_str();
                        rsx! {
                            g { key: "radial-ring-{d_idx}",
                                if props.show_track && !track_d.is_empty() {
                                    path {
                                        d: "{track_d}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "{sw:.2}",
                                        stroke_linecap: "round",
                                        style: "color: var(--muted);",
                                    }
                                }
                                if !value_d.is_empty() {
                                    path {
                                        d: "{value_d}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "{sw:.2}",
                                        stroke_linecap: "round",
                                        "stroke-opacity": "{opacity}",
                                        style: "{color_style}",
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for bar in bars.iter() {
                {
                    let idx = bar.datum_index;
                    let anchor_x_pct = (bar.tip_x / W) * 100.0;
                    let anchor_y_pct = (bar.tip_y / H) * 100.0;
                    let left_pct = (anchor_x_pct - 7.0).clamp(0.0, 86.0);
                    let top_pct = (anchor_y_pct - 7.0).clamp(0.0, 86.0);
                    let aria_label = props
                        .data
                        .get(idx)
                        .map(|d| format_datum_aria_label(d, config.as_ref()))
                        .unwrap_or_else(|| bar.label.clone());
                    let series_for_enter = bar.series_key.clone();
                    let series_for_focus = bar.series_key.clone();
                    let series_for_click = bar.series_key.clone();
                    let btn_style = format!(
                        "position: absolute; left: {left_pct:.2}%; top: {top_pct:.2}%; width: 14%; height: 14%; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "radial-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "absolute cursor-pointer rounded-full bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onmouseenter: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(
                                        idx,
                                        Some(series_for_enter.clone()),
                                        anchor_x_pct,
                                        anchor_y_pct,
                                    );
                                }
                            },
                            onmouseleave: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(
                                        idx,
                                        Some(series_for_focus.clone()),
                                        anchor_x_pct,
                                        anchor_y_pct,
                                    );
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active(
                                        idx,
                                        Some(series_for_click.clone()),
                                        anchor_x_pct,
                                        anchor_y_pct,
                                    );
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> ChartConfig {
        ChartConfig::new()
            .with_series("desktop", "Desktop", "var(--chart-1)")
            .with_theme_series("mobile", "Mobile", "#2563eb", "#60a5fa")
    }

    fn sample_data() -> Vec<ChartDatum> {
        vec![
            ChartDatum::new("Jan")
                .with_value("desktop", 186.0)
                .with_value("mobile", 80.0),
            ChartDatum::new("Feb")
                .with_value("desktop", 305.0)
                .with_value("mobile", 200.0),
            ChartDatum::new("Mar")
                .with_value("desktop", 237.0)
                .with_value("mobile", 120.0),
        ]
    }

    #[test]
    fn compute_nice_ticks_handles_normal_and_edge_values() {
        let ticks = compute_nice_ticks(305.0, 4);
        assert_eq!(ticks.first().copied(), Some(0.0));
        assert!(ticks.last().copied().unwrap_or(0.0) >= 305.0);
        assert!(ticks.len() >= 3);

        let zero_ticks = compute_nice_ticks(0.0, 4);
        assert_eq!(zero_ticks, vec![0.0, 1.0, 2.0, 3.0, 4.0]);

        let nan_ticks = compute_nice_ticks(f64::NAN, 4);
        assert_eq!(nan_ticks, vec![0.0, 1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn format_chart_number_adds_thousands_separators_and_handles_decimals() {
        assert_eq!(format_chart_number(0.0), "0");
        assert_eq!(format_chart_number(999.0), "999");
        assert_eq!(format_chart_number(1_234.0), "1,234");
        assert_eq!(format_chart_number(1_234_567.0), "1,234,567");
        assert_eq!(format_chart_number(-12_500.0), "-12,500");
        assert_eq!(format_chart_number(1_234.5), "1,234.5");
        assert_eq!(format_chart_number(1_234.56), "1,234.56");
        assert_eq!(format_chart_number(f64::NAN), "0");
    }

    #[test]
    fn compute_bar_rects_supports_grouped_and_stacked_modes() {
        let data = sample_data();
        let keys = vec!["desktop".to_owned(), "mobile".to_owned()];

        let grouped = compute_bar_rects(&data, &keys, 48.0, 16.0, 536.0, 244.0, 400.0, false);
        assert_eq!(grouped.len(), 6);
        assert!(grouped[0].x < grouped[1].x);
        assert!(grouped[0].height > grouped[1].height);

        let stacked = compute_bar_rects(&data, &keys, 48.0, 16.0, 536.0, 244.0, 600.0, true);
        assert_eq!(stacked.len(), 6);
        assert!((stacked[0].x - stacked[1].x).abs() < 1e-6);
        assert!(stacked[1].y < stacked[0].y);

        assert!(compute_bar_rects(&[], &keys, 0.0, 0.0, 100.0, 100.0, 100.0, false).is_empty());
    }

    #[test]
    fn polyline_and_area_path_builders_emit_linear_and_smooth_commands() {
        let pts = vec![(0.0, 100.0), (50.0, 40.0), (100.0, 80.0)];
        let linear = build_polyline_path(&pts, false);
        assert!(linear.starts_with("M 0.00 100.00"));
        assert!(linear.contains(" L 50.00 40.00"));

        let smooth = build_polyline_path(&pts, true);
        assert!(smooth.starts_with("M 0.00 100.00"));
        assert!(smooth.contains(" C "));

        let bottom = vec![(0.0, 200.0), (50.0, 200.0), (100.0, 200.0)];
        let area = build_area_path(&pts, &bottom, true);
        assert!(area.ends_with(" Z"));
        assert!(area.contains("200.00"));

        assert!(build_polyline_path(&[], false).is_empty());
        assert!(build_area_path(&pts, &bottom[..2], false).is_empty());
    }

    #[test]
    fn pie_and_donut_geometry_guards_single_slice_and_zero_sum() {
        let single = vec![ChartDatum::new("Only").with_value("only", 100.0)];
        let slices = compute_pie_slices(&single, None, 160.0, 130.0, 100.0, 0.0);
        assert_eq!(slices.len(), 1);
        assert!((slices[0].end_angle - slices[0].start_angle) <= 359.99 + 1e-6);
        assert!(slices[0].path.contains(" A 100.00 100.00 0 1 1 "));

        let donut = compute_pie_slices(&single, None, 160.0, 130.0, 100.0, 50.0);
        assert_eq!(donut.len(), 1);
        assert!(donut[0].path.contains(" A 50.00 50.00 0 1 0 "));

        let zero_data = vec![ChartDatum::new("Empty").with_value("v", 0.0)];
        assert!(compute_pie_slices(&zero_data, None, 160.0, 130.0, 100.0, 0.0).is_empty());
    }

    #[test]
    fn radar_and_radial_geometry_helpers_produce_valid_svg_strings() {
        let grid = build_radar_grid_polygon_points(160.0, 130.0, 80.0, 6);
        assert_eq!(grid.split_whitespace().count(), 6);

        let poly = build_radar_polygon_points(160.0, 130.0, 80.0, &[40.0, 80.0, 60.0], 100.0);
        assert_eq!(poly.split_whitespace().count(), 3);

        let radial_data = vec![
            ChartDatum::new("Chrome").with_value("chrome", 275.0),
            ChartDatum::new("Safari").with_value("safari", 200.0),
        ];
        let rings = compute_radial_bars(&radial_data, None, 160.0, 130.0, 104.0, 44.0, None, 0.0, 360.0);
        assert_eq!(rings.len(), 2);
        assert!(rings[0].radius > rings[1].radius);
        assert!(rings[0].track_path.contains(" A "));
        assert!(rings[0].value_path.contains(" A "));
    }

    #[test]
    fn chart_style_css_and_inline_style_emit_light_and_dark_vars() {
        let cfg = sample_config();
        let css = build_chart_style_css("chart-sales", &cfg);
        assert!(css.contains("[data-chart=chart-sales]"));
        assert!(css.contains(".dark [data-chart=chart-sales]"));
        assert!(css.contains("--color-desktop: var(--chart-1);"));
        assert!(css.contains("--color-mobile: #2563eb;"));
        assert!(css.contains("--color-mobile: #60a5fa !important;"));

        let inline = build_chart_inline_style(&cfg, Some("min-height: 240px;"));
        assert!(inline.contains("--color-desktop: var(--chart-1);"));
        assert!(inline.contains("min-height: 240px;"));

        assert!(build_chart_style_css("chart-empty", &ChartConfig::new()).is_empty());
    }

    #[test]
    fn all_six_chart_primitives_tooltip_and_legend_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            let cfg = sample_config();
            let data = sample_data();
            let pie_data = vec![
                ChartDatum::new("Chrome").with_value("desktop", 275.0),
                ChartDatum::new("Safari").with_value("mobile", 200.0),
            ];
            let radar_data = vec![
                ChartDatum::new("Jan")
                    .with_value("desktop", 186.0)
                    .with_value("mobile", 80.0),
                ChartDatum::new("Feb")
                    .with_value("desktop", 305.0)
                    .with_value("mobile", 200.0),
                ChartDatum::new("Mar")
                    .with_value("desktop", 237.0)
                    .with_value("mobile", 120.0),
                ChartDatum::new("Apr")
                    .with_value("desktop", 173.0)
                    .with_value("mobile", 190.0),
            ];

            rsx! {
                div {
                    ChartContainer {
                        id: "bar-test",
                        config: cfg.clone(),
                        data: data.clone(),
                        class: "tracking-wide",
                        BarChart { data: data.clone(), stacked: false }
                        ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                        ChartLegend { align: ChartLegendAlign::Bottom }
                    }
                    ChartContainer {
                        id: "line-test",
                        config: cfg.clone(),
                        LineChart { data: data.clone(), smooth: true }
                        ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    }
                    ChartContainer {
                        id: "area-test",
                        config: cfg.clone(),
                        AreaChart { data: data.clone(), stacked: true }
                        ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    }
                    ChartContainer {
                        id: "pie-test",
                        config: cfg.clone(),
                        PieChart { data: pie_data.clone(), inner_radius: 48.0 }
                    }
                    ChartContainer {
                        id: "radar-test",
                        config: cfg.clone(),
                        RadarChart { data: radar_data.clone() }
                    }
                    ChartContainer {
                        id: "radial-test",
                        config: cfg.clone(),
                        RadialChart { data: pie_data.clone() }
                        ChartLegend { align: ChartLegendAlign::Top }
                    }
                    ChartContainer {
                        id: "tooltip-direct",
                        config: cfg,
                        ChartTooltipContent {
                            active: true,
                            datum: data.first().cloned(),
                            class: "tracking-wide",
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();

        let merged_tooltip = cn2("cn-chart-tooltip grid min-w-32 items-start", Some("tracking-wide"));
        let tokens: Vec<&str> = merged_tooltip.split_whitespace().collect();
        assert!(tokens.contains(&"grid"), "got: {merged_tooltip}");
        assert!(tokens.contains(&"tracking-wide"), "got: {merged_tooltip}");

        let merged_legend = cn(["flex items-center justify-center gap-4", "pt-3"]);
        let legend_tokens: Vec<&str> = merged_legend.split_whitespace().collect();
        assert!(legend_tokens.contains(&"flex"), "got: {merged_legend}");
    }
}
