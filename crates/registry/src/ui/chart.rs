#![forbid(unsafe_code)]

//! Pure-Rust, dual-host (Web + Blitz Native) SVG chart primitives, container,
//! theme styling, tooltip, and legend components.
//!
//! All SVG geometry uses `style="color: var(--color-{key}, var(--chart-{n}))"`
//! paired with `fill="currentColor"` / `stroke="currentColor"` so both browser
//! SVG engines and Blitz `usvg 0.50.0` resolve CSS variables and `.dark` theme
//! overrides consistently. Pointer hover and scrub hit-testing runs through a
//! childless `chart-pointer-layer` overlay reading `evt.element_coordinates()`
//! in 1:1 CSS pixel space, paired with pixel-positioned `pointer-events: none`
//! keyboard-accessible `chart-hit-target` `<button type="button">` elements for
//! dual-host mouse, click, and keyboard `Tab` tooltip support.

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::{cn, cn2};

static NEXT_CHART_ID: AtomicUsize = AtomicUsize::new(1);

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
    /// Measured chart canvas size `(width, height)` in CSS pixels.
    pub canvas_size: Signal<(f64, f64)>,
    /// Active plot area bounds `(plot_x, plot_y, plot_w, plot_h)` in CSS pixels.
    pub plot_bounds: Signal<(f64, f64, f64, f64)>,
    /// Horizontal tooltip anchor coordinate in CSS pixels.
    pub active_x_px: Signal<f64>,
    /// Vertical tooltip anchor coordinate in CSS pixels.
    pub active_y_px: Signal<f64>,
    /// Whether [`ChartTooltip`] uses pixel-space positioning (`true`) or legacy
    /// percentage positioning (`false`).
    pub use_pixel_coords: Signal<bool>,
    /// Measured `(offset_x, offset_y)` of the inner chart plot wrapper relative to
    /// [`ChartContainer`] in CSS pixels (e.g. accounting for `ChartLegend { align: Top }`).
    pub plot_offset: Signal<(f64, f64)>,
    container_handle: CopyValue<Option<Rc<MountedData>>>,
    plot_handle: CopyValue<Option<Rc<MountedData>>>,
}

impl ChartContext {
    /// Updates the measured inner plot wrapper offset `(offset_x, offset_y)`
    /// relative to [`ChartContainer`] when changed by at least `0.5px`.
    pub fn set_plot_offset(&mut self, offset_x: f64, offset_y: f64) {
        if !offset_x.is_finite() || !offset_y.is_finite() {
            return;
        }
        let ox = offset_x.max(0.0);
        let oy = offset_y.max(0.0);
        let current = self.plot_offset.try_peek().ok().map(|cur| *cur);
        if let Some((cur_x, cur_y)) = current
            && ((cur_x - ox).abs() >= 0.5 || (cur_y - oy).abs() >= 0.5)
        {
            let _ = self.plot_offset.try_write().map(|mut slot| *slot = (ox, oy));
        }
    }

    /// Synchronizes [`Self::plot_offset`] by comparing the live client rects of the
    /// mounted [`ChartContainer`] and inner chart plot wrapper.
    pub fn sync_plot_offset(mut self) {
        let container_h = self
            .container_handle
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        let plot_h = self.plot_handle.try_peek().ok().and_then(|g| g.clone());
        let (Some(ch), Some(ph)) = (container_h, plot_h) else {
            return;
        };
        spawn(async move {
            if let (Ok(c_rect), Ok(p_rect)) =
                (ch.get_client_rect().await, ph.get_client_rect().await)
            {
                let dx = p_rect.origin.x - c_rect.origin.x;
                let dy = p_rect.origin.y - c_rect.origin.y;
                self.set_plot_offset(dx, dy);
            }
        });
    }
    /// Updates the measured chart canvas dimensions in CSS pixels when changed
    /// by at least `0.5px`.
    pub fn set_canvas_size(&mut self, width: f64, height: f64) {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return;
        }
        let (cur_w, cur_h) = *self.canvas_size.peek();
        if (cur_w - width).abs() >= 0.5 || (cur_h - height).abs() >= 0.5 {
            self.canvas_size.set((width, height));
        }
    }

    /// Updates the active plot area bounds `(plot_x, plot_y, plot_w, plot_h)` in
    /// CSS pixels when any component changes by at least `0.5px`.
    pub fn set_plot_bounds(&mut self, plot_x: f64, plot_y: f64, plot_w: f64, plot_h: f64) {
        if !plot_x.is_finite()
            || !plot_y.is_finite()
            || !plot_w.is_finite()
            || !plot_h.is_finite()
            || plot_w <= 0.0
            || plot_h <= 0.0
        {
            return;
        }
        let (cur_x, cur_y, cur_w, cur_h) = *self.plot_bounds.peek();
        if (cur_x - plot_x).abs() >= 0.5
            || (cur_y - plot_y).abs() >= 0.5
            || (cur_w - plot_w).abs() >= 0.5
            || (cur_h - plot_h).abs() >= 0.5
        {
            self.plot_bounds.set((plot_x, plot_y, plot_w, plot_h));
        }
    }

    /// Activates a datum using CSS pixel coordinates relative to the chart
    /// canvas and updates legacy percentage anchors for backward compatibility.
    pub fn set_active_px(
        &mut self,
        index: usize,
        x_px: f64,
        y_px: f64,
        plot: (f64, f64, f64, f64),
    ) {
        let x_safe = if x_px.is_finite() { x_px } else { 0.0 };
        let y_safe = if y_px.is_finite() { y_px } else { 0.0 };
        let (cw, ch) = *self.canvas_size.peek();
        let x_pct = if cw.is_finite() && cw > 0.0 {
            (x_safe / cw * 100.0).clamp(0.0, 100.0)
        } else {
            50.0
        };
        let y_pct = if ch.is_finite() && ch > 0.0 {
            (y_safe / ch * 100.0).clamp(0.0, 100.0)
        } else {
            20.0
        };

        let was_inactive = self.active_index.peek().is_none();
        self.active_index.set(Some(index));
        self.active_x_px.set(x_safe);
        self.active_y_px.set(y_safe);
        let plot_changed = *self.plot_bounds.peek() != plot;
        if plot_changed {
            self.plot_bounds.set(plot);
        }
        self.use_pixel_coords.set(true);
        self.active_x_pct.set(x_pct);
        self.active_y_pct.set(y_pct);
        if was_inactive {
            self.sync_plot_offset();
        }
    }

    /// Activates a datum at `(x_pct, y_pct)` with an optional series focus.
    pub fn set_active(&mut self, index: usize, series: Option<String>, x_pct: f64, y_pct: f64) {
        let was_inactive = self.active_index.peek().is_none();
        self.active_index.set(Some(index));
        self.active_series.set(series);
        self.active_x_pct.set(x_pct.clamp(0.0, 100.0));
        self.active_y_pct.set(y_pct.clamp(0.0, 100.0));
        self.use_pixel_coords.set(false);
        if was_inactive {
            self.sync_plot_offset();
        }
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
    pub fn toggle_active(&mut self, index: usize, series: Option<String>, x_pct: f64, y_pct: f64) {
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
        light_rules.push_str(&format!("  --color-{safe_key}: {};\n", color.light_color()));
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
            let track_path = build_radial_arc_stroke_path(
                cx,
                cy,
                radius,
                start_angle,
                start_angle + total_sweep,
            );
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

/// Computed pixel layout metrics for cartesian charts (`BarChart`, `LineChart`,
/// and `AreaChart`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CartesianLayout {
    pub width: f64,
    pub height: f64,
    pub plot_x: f64,
    pub plot_y: f64,
    pub plot_w: f64,
    pub plot_h: f64,
}

impl CartesianLayout {
    /// Computes clamped cartesian canvas and plot bounds from measured pixel
    /// dimensions and axis visibility flags.
    #[must_use]
    pub fn compute(width: f64, height: f64, show_x_axis: bool, show_y_axis: bool) -> Self {
        let w = if width.is_finite() {
            width.max(120.0)
        } else {
            120.0
        };
        let h = if height.is_finite() {
            height.max(80.0)
        } else {
            80.0
        };
        let left = if show_y_axis { 48.0 } else { 12.0 };
        let right = 12.0;
        let top = 12.0;
        let bottom = if show_x_axis { 28.0 } else { 10.0 };
        let plot_w = (w - left - right).max(16.0);
        let plot_h = (h - top - bottom).max(16.0);
        Self {
            width: w,
            height: h,
            plot_x: left,
            plot_y: top,
            plot_w,
            plot_h,
        }
    }
}

/// Computes contiguous horizontal hit-testing bands `[start, end]` across the
/// plot area by bisecting midpoints between adjacent datum X coordinates.
#[must_use]
pub fn compute_cartesian_hit_bands(xs: &[f64], plot_x: f64, plot_w: f64) -> Vec<(f64, f64)> {
    let n = xs.len();
    if n == 0 {
        return Vec::new();
    }
    let plot_end = plot_x + plot_w;
    if n == 1 {
        return vec![(plot_x, plot_end)];
    }
    let mut bands = Vec::with_capacity(n);
    for i in 0..n {
        let start = if i == 0 {
            plot_x
        } else {
            (xs[i - 1] + xs[i]) * 0.5
        };
        let end = if i + 1 == n {
            plot_end
        } else {
            (xs[i] + xs[i + 1]) * 0.5
        };
        bands.push((start, end));
    }
    bands
}

/// Resolves the hovered datum index for a pointer position `(rel_x, rel_y)`
/// within a [`CartesianLayout`], returning `None` outside the plot bounds.
#[must_use]
pub fn resolve_cartesian_hover_index(
    rel_x: f64,
    rel_y: f64,
    layout: &CartesianLayout,
    xs: &[f64],
) -> Option<usize> {
    if xs.is_empty()
        || !rel_x.is_finite()
        || !rel_y.is_finite()
        || rel_x < layout.plot_x
        || rel_x > layout.plot_x + layout.plot_w
        || rel_y < layout.plot_y
        || rel_y > layout.plot_y + layout.plot_h
    {
        return None;
    }

    let bands = compute_cartesian_hit_bands(xs, layout.plot_x, layout.plot_w);
    for (idx, &(start, end)) in bands.iter().enumerate() {
        let lo = start.min(end);
        let hi = start.max(end);
        if rel_x >= lo && rel_x <= hi {
            return Some(idx);
        }
    }

    xs.iter()
        .enumerate()
        .filter(|(_, x)| x.is_finite())
        .min_by(|(_, a), (_, b)| {
            let da = (*a - rel_x).abs();
            let db = (*b - rel_x).abs();
            da.total_cmp(&db)
        })
        .map(|(idx, _)| idx)
}

/// Selects non-overlapping X-axis tick indices given tick X coordinates,
/// labels, and minimum inter-label gap in CSS pixels.
#[must_use]
pub fn compute_visible_x_tick_indices(
    xs: &[f64],
    labels: &[&str],
    min_tick_gap: f64,
) -> Vec<usize> {
    let n = xs.len().min(labels.len());
    if n == 0 {
        return Vec::new();
    }
    let gap = if min_tick_gap.is_finite() {
        min_tick_gap.max(0.0)
    } else {
        0.0
    };
    let estimate_width =
        |label: &str| -> f64 { ((label.chars().count().max(1) as f64) * 6.5).max(18.0) };

    let mut visible = Vec::with_capacity(n);
    visible.push(0);
    let mut last_idx = 0usize;
    let mut last_w = estimate_width(labels[0]);

    for (i, (&x, &label)) in xs.iter().zip(labels.iter()).enumerate().skip(1) {
        let cur_w = estimate_width(label);
        if (x - xs[last_idx]).abs() >= (last_w + cur_w) * 0.5 + gap {
            visible.push(i);
            last_idx = i;
            last_w = cur_w;
        }
    }

    visible
}

/// Computes the CSS pixel `(tx, ty)` translation for a floating tooltip box so
/// it flips away from the right/bottom edges of `plot` and clamps within
/// `(plot_x, plot_y)`.
#[must_use]
pub fn compute_tooltip_translation(
    anchor_x: f64,
    anchor_y: f64,
    tooltip_w: f64,
    tooltip_h: f64,
    plot: (f64, f64, f64, f64),
    offset: f64,
) -> (f64, f64) {
    let (px, py, pw, ph) = plot;
    let pos_x = anchor_x + offset;
    let tx = if pos_x + tooltip_w > px + pw {
        (anchor_x - tooltip_w - offset).max(px)
    } else {
        pos_x.max(px)
    };
    let pos_y = anchor_y + offset;
    let ty = if pos_y + tooltip_h > py + ph {
        (anchor_y - tooltip_h - offset).max(py)
    } else {
        pos_y.max(py)
    };
    (tx, ty)
}

/// Resolves the hovered datum index for a pointer position `(rel_x, rel_y)`
/// over a pie or donut chart using polar distance and clockwise angle from
/// 12 o'clock (matching [`compute_pie_slices`]).
#[must_use]
pub fn resolve_pie_hit(
    rel_x: f64,
    rel_y: f64,
    cx: f64,
    cy: f64,
    inner_r: f64,
    outer_r: f64,
    slices: &[PieSliceGeometry],
) -> Option<usize> {
    if slices.is_empty()
        || !rel_x.is_finite()
        || !rel_y.is_finite()
        || !cx.is_finite()
        || !cy.is_finite()
        || !outer_r.is_finite()
        || outer_r <= 0.0
    {
        return None;
    }
    let min_r = if inner_r.is_finite() {
        inner_r.max(0.0)
    } else {
        0.0
    };
    let dx = rel_x - cx;
    let dy = rel_y - cy;
    let d = dx.hypot(dy);
    if d < min_r || d > outer_r {
        return None;
    }

    let angle_deg = (dy.atan2(dx).to_degrees() + 90.0).rem_euclid(360.0);
    if let Some(slice) = slices
        .iter()
        .find(|s| angle_deg >= s.start_angle && angle_deg <= s.end_angle)
    {
        return Some(slice.datum_index);
    }

    if let Some(last) = slices.last() {
        if last.end_angle >= 359.98 && angle_deg > last.end_angle {
            return Some(last.datum_index);
        }
    }

    None
}

/// Resolves the hovered spoke index for a pointer position `(rel_x, rel_y)`
/// over a radar chart, matching clockwise spoke angles starting at 12 o'clock.
#[must_use]
pub fn resolve_radar_spoke_hit(
    rel_x: f64,
    rel_y: f64,
    cx: f64,
    cy: f64,
    outer_r: f64,
    count: usize,
) -> Option<usize> {
    if count == 0
        || !rel_x.is_finite()
        || !rel_y.is_finite()
        || !cx.is_finite()
        || !cy.is_finite()
        || !outer_r.is_finite()
        || outer_r <= 0.0
    {
        return None;
    }
    let dx = rel_x - cx;
    let dy = rel_y - cy;
    let d = dx.hypot(dy);
    if d > outer_r + 8.0 {
        return None;
    }
    let angle_from_top = (dy.atan2(dx).to_degrees() + 90.0).rem_euclid(360.0);
    let step = 360.0 / (count as f64);
    Some(((angle_from_top / step).round() as usize) % count)
}

/// Resolves the hovered datum index for a pointer position `(rel_x, rel_y)`
/// over concentric radial bars by selecting the nearest ring within
/// `stroke_width * 0.65` of its radius.
#[must_use]
pub fn resolve_radial_ring_hit(
    rel_x: f64,
    rel_y: f64,
    cx: f64,
    cy: f64,
    bars: &[RadialBarGeometry],
    stroke_width: f64,
) -> Option<usize> {
    if bars.is_empty()
        || !rel_x.is_finite()
        || !rel_y.is_finite()
        || !cx.is_finite()
        || !cy.is_finite()
        || !stroke_width.is_finite()
        || stroke_width <= 0.0
    {
        return None;
    }
    let d = (rel_x - cx).hypot(rel_y - cy);
    let tolerance = stroke_width * 0.65;

    bars.iter()
        .filter_map(|bar| {
            let delta = (d - bar.radius).abs();
            (delta <= tolerance).then_some((bar.datum_index, delta))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(datum_index, _)| datum_index)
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
        let data_changed = *ctx.data.peek() != data;
        if data_changed {
            ctx.data.set(data.to_vec());
        }
        let out_of_bounds = ctx.active_index.peek().is_some_and(|idx| idx >= data.len());
        if out_of_bounds {
            ctx.active_index.set(None);
            ctx.active_series.set(None);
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

fn chart_container_class(class: Option<&str>) -> String {
    cn2(
        "cn-chart relative flex aspect-video w-full flex-col justify-center text-xs",
        class,
    )
}

#[allow(clippy::too_many_arguments)]
fn compute_tooltip_style(
    use_pixel_coords: bool,
    active_x_px: f64,
    active_y_px: f64,
    active_x_pct: f64,
    active_y_pct: f64,
    tooltip_size: (f64, f64),
    plot_bounds: (f64, f64, f64, f64),
    canvas_size: (f64, f64),
    plot_offset: (f64, f64),
) -> (String, &'static str) {
    let (ox, oy) = plot_offset;
    let ox = if ox.is_finite() { ox.max(0.0) } else { 0.0 };
    let oy = if oy.is_finite() { oy.max(0.0) } else { 0.0 };

    if use_pixel_coords {
        let (tw, th) = tooltip_size;
        let (tx, ty) =
            compute_tooltip_translation(active_x_px, active_y_px, tw, th, plot_bounds, 12.0);
        let abs_x = ox + tx;
        let abs_y = oy + ty;
        (
            format!(
                "position: absolute; top: 0; left: 0; transform: translate({abs_x:.1}px, {abs_y:.1}px); transition: transform 150ms cubic-bezier(0.22, 1, 0.36, 1); pointer-events: none; z-index: 30;"
            ),
            "pointer-events-none absolute z-30",
        )
    } else {
        let x_pct = active_x_pct.clamp(14.0, 86.0);
        let y_pct = active_y_pct.clamp(10.0, 85.0);
        let (cw, ch) = canvas_size;
        if (ox >= 0.5 || oy >= 0.5) && cw.is_finite() && ch.is_finite() && cw > 0.0 && ch > 0.0 {
            let left_px = ox + (x_pct / 100.0) * cw;
            let top_px = oy + (y_pct / 100.0) * ch;
            (
                format!(
                    "position: absolute; left: {left_px:.1}px; top: {top_px:.1}px; transform: translate(-50%, -105%); pointer-events: none; z-index: 20;"
                ),
                "pointer-events-none absolute z-20",
            )
        } else {
            (
                format!(
                    "position: absolute; left: {x_pct:.1}%; top: {y_pct:.1}%; transform: translate(-50%, -105%); pointer-events: none; z-index: 20;"
                ),
                "pointer-events-none absolute z-20",
            )
        }
    }
}

/// Root chart container that provides [`ChartContext`], injects `--color-{key}`
/// CSS variables, and scopes `.dark` theme overrides via [`ChartStyle`].
#[component]
pub fn ChartContainer(props: ChartContainerProps) -> Element {
    let auto_id = use_hook(|| format!("chart-{}", NEXT_CHART_ID.fetch_add(1, Ordering::Relaxed)));

    let mut config_sig = use_signal(|| props.config.clone());
    let config_changed = *config_sig.peek() != props.config;
    if config_changed {
        config_sig.set(props.config.clone());
    }

    let mut data_sig = use_signal(|| props.data.clone());
    let mut prev_props_data = use_signal(|| props.data.clone());
    let mut active_index = use_signal(|| Option::<usize>::None);
    let mut active_series = use_signal(|| Option::<String>::None);
    let active_x_pct = use_signal(|| 50.0_f64);
    let active_y_pct = use_signal(|| 20.0_f64);
    let canvas_size = use_signal(|| (600.0_f64, 300.0_f64));
    let plot_bounds = use_signal(|| (48.0_f64, 12.0_f64, 540.0_f64, 256.0_f64));
    let active_x_px = use_signal(|| 0.0_f64);
    let active_y_px = use_signal(|| 0.0_f64);
    let use_pixel_coords = use_signal(|| false);
    let plot_offset = use_signal(|| (0.0_f64, 0.0_f64));
    let container_handle = use_hook(|| CopyValue::new(None));
    let plot_handle = use_hook(|| CopyValue::new(None));

    let props_data_changed = *prev_props_data.peek() != props.data;
    if props_data_changed {
        prev_props_data.set(props.data.clone());
        let data_changed = *data_sig.peek() != props.data;
        if data_changed {
            data_sig.set(props.data.clone());
        }
    } else if !props.data.is_empty() {
        let data_changed = *data_sig.peek() != props.data;
        if data_changed {
            data_sig.set(props.data.clone());
        }
    }
    let current_len = data_sig.peek().len();
    let active_out_of_bounds = active_index.peek().is_some_and(|idx| idx >= current_len);
    if active_out_of_bounds {
        active_index.set(None);
        active_series.set(None);
    }

    let mut ctx = use_context_provider(|| ChartContext {
        config: config_sig,
        data: data_sig,
        active_index,
        active_series,
        active_x_pct,
        active_y_pct,
        canvas_size,
        plot_bounds,
        active_x_px,
        active_y_px,
        use_pixel_coords,
        plot_offset,
        container_handle,
        plot_handle,
    });

    let chart_id = match props.id.as_deref() {
        Some(id) => format!("chart-{}", sanitize_css_ident(id)),
        None => auto_id,
    };
    let merged_class = chart_container_class(props.class.as_deref());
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
            onresize: move |_| {
                ctx.sync_plot_offset();
            },
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    let has_active =
                        ctx.active_index.peek().is_some() || ctx.active_series.peek().is_some();
                    if has_active {
                        ctx.clear_active(None);
                    }
                }
            },
            ..merged,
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
    let mut tooltip_size = use_signal(|| (150.0_f64, 84.0_f64));
    let Some(ctx) = try_use_chart() else {
        return rsx! {};
    };
    let Some(active_idx) = (ctx.active_index)() else {
        return rsx! {};
    };

    let (pos_style, wrapper_class) = compute_tooltip_style(
        (ctx.use_pixel_coords)(),
        (ctx.active_x_px)(),
        (ctx.active_y_px)(),
        (ctx.active_x_pct)(),
        (ctx.active_y_pct)(),
        tooltip_size(),
        (ctx.plot_bounds)(),
        (ctx.canvas_size)(),
        (ctx.plot_offset)(),
    );

    rsx! {
        div {
            "data-slot": "chart-tooltip",
            class: "{wrapper_class}",
            style: "{pos_style}",
            onresize: move |evt: ResizeEvent| {
                if let Ok(size) = evt.data().get_border_box_size() {
                    if size.width.is_finite()
                        && size.height.is_finite()
                        && size.width > 0.0
                        && size.height > 0.0
                    {
                        let (cur_w, cur_h) = *tooltip_size.peek();
                        if (cur_w - size.width).abs() >= 0.5
                            || (cur_h - size.height).abs() >= 0.5
                        {
                            tooltip_size.set((size.width, size.height));
                        }
                    }
                }
            },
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

    let merged_class = cn2(
        "cn-chart-tooltip grid min-w-32 items-start",
        props.class.as_deref(),
    );
    let label_cls = cn2("font-medium", props.label_class.as_deref());
    let header_label = props.label.clone().unwrap_or_else(|| datum.label.clone());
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

/// Builds an SVG `<path d="...">` for a vertical bar rectangle with only its
/// top-left and top-right corners rounded by `r` (clamped to `w * 0.5` and `h`).
#[must_use]
pub fn build_top_rounded_bar_path(x: f64, y: f64, w: f64, h: f64, r: f64) -> String {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0
    {
        return String::new();
    }
    let radius = if r.is_finite() {
        r.max(0.0).min(w * 0.5).min(h)
    } else {
        0.0
    };
    let x_right = x + w;
    let y_bottom = y + h;
    if radius <= 0.001 {
        format!(
            "M {x:.2} {y_bottom:.2} L {x:.2} {y:.2} L {x_right:.2} {y:.2} L {x_right:.2} {y_bottom:.2} Z"
        )
    } else {
        let x_left_arc = x + radius;
        let x_right_arc = x_right - radius;
        let y_arc = y + radius;
        format!(
            "M {x:.2} {y_bottom:.2} L {x:.2} {y_arc:.2} A {radius:.2} {radius:.2} 0 0 1 {x_left_arc:.2} {y:.2} L {x_right_arc:.2} {y:.2} A {radius:.2} {radius:.2} 0 0 1 {x_right:.2} {y_arc:.2} L {x_right:.2} {y_bottom:.2} Z"
        )
    }
}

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
    /// Corner radius applied to top corners of bar rectangles in CSS pixels.
    #[props(default = 4.0)]
    pub bar_radius: f64,
    /// Renders horizontal cartesian grid lines when `true`.
    #[props(default = true)]
    pub show_grid: bool,
    /// Renders dashed horizontal grid lines when `true`, or solid lines when `false`.
    #[props(default = false)]
    pub grid_dashed: bool,
    /// Renders X-axis category labels when `true`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders Y-axis tick labels when `true`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Minimum horizontal pixel gap between rendered X-axis tick labels.
    #[props(default = 32.0)]
    pub min_tick_gap: f64,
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
    let mut size = use_signal(|| (600.0_f64, 300.0_f64));
    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let active_index = ctx.and_then(|c| (c.active_index)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let (raw_w, raw_h) = size();
    let layout = CartesianLayout::compute(raw_w, raw_h, props.show_x_axis, props.show_y_axis);
    let w = layout.width;
    let h = layout.height;
    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_w = layout.plot_w;
    let plot_h = layout.plot_h;
    let plot = (plot_x, plot_y, plot_w, plot_h);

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
        plot_x,
        plot_y,
        plot_w,
        plot_h,
        max_val,
        props.stacked,
    );

    let count = props.data.len();
    let group_w = plot_w / (count.max(1) as f64);
    let xs: Vec<f64> = (0..count)
        .map(|i| plot_x + (i as f64 + 0.5) * group_w)
        .collect();
    let x_labels: Vec<&str> = props.data.iter().map(|d| d.label.as_str()).collect();
    let visible_x_ticks = compute_visible_x_tick_indices(&xs, &x_labels, props.min_tick_gap);
    let hit_bands = compute_cartesian_hit_bands(&xs, plot_x, plot_w);

    let top_stacked_series: Vec<Option<usize>> = if props.stacked {
        (0..count)
            .map(|d_idx| {
                bars.iter()
                    .filter(|b| b.datum_index == d_idx && b.height > 0.0)
                    .map(|b| b.series_index)
                    .max()
            })
            .collect()
    } else {
        Vec::new()
    };

    let wrapper_class = cn2("relative flex-1 min-h-0 w-full", props.class.as_deref());
    let wrapper_attrs = merge_props(
        vec![
            Attribute::new("data-slot", "chart-bar", None, false),
            Attribute::new("class", wrapper_class, None, false),
            Attribute::new(
                "style",
                "position: relative; width: 100%; height: 100%; min-height: 0;",
                None,
                false,
            ),
        ],
        props.attributes,
    );
    let rx = props.bar_radius.max(0.0);
    let plot_x_end = plot_x + plot_w;
    let baseline_y = plot_y + plot_h;
    let y_label_x = plot_x - 8.0;
    let x_label_y = baseline_y + 18.0;
    let view_box = format!("0 0 {w:.0} {h:.0}");
    let show_x_axis = props.show_x_axis;
    let show_y_axis = props.show_y_axis;
    let xs_move = xs.clone();
    let xs_click = xs.clone();

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                if let Some(mut c) = ctx {
                    c.plot_handle.set(Some(evt.data()));
                    c.sync_plot_offset();
                }
            },
            onresize: move |evt: ResizeEvent| {
                let measured = evt
                    .data()
                    .get_content_box_size()
                    .ok()
                    .filter(|s| {
                        s.width.is_finite()
                            && s.height.is_finite()
                            && s.width > 0.0
                            && s.height > 0.0
                    })
                    .or_else(|| {
                        evt.data().get_border_box_size().ok().filter(|s| {
                            s.width.is_finite()
                                && s.height.is_finite()
                                && s.width > 0.0
                                && s.height > 0.0
                        })
                    });
                if let Some(box_size) = measured {
                    let nw = box_size.width;
                    let nh = box_size.height;
                    let (cur_w, cur_h) = *size.peek();
                    if (cur_w - nw).abs() >= 0.5 || (cur_h - nh).abs() >= 0.5 {
                        size.set((nw, nh));
                        if let Some(mut c) = ctx {
                            c.set_canvas_size(nw, nh);
                            let next_layout =
                                CartesianLayout::compute(nw, nh, show_x_axis, show_y_axis);
                            c.set_plot_bounds(
                                next_layout.plot_x,
                                next_layout.plot_y,
                                next_layout.plot_w,
                                next_layout.plot_h,
                            );
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.sync_plot_offset();
                }
            },
            ..wrapper_attrs,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{view_box}",
                class: "block h-full w-full",
                style: "width: 100%; height: 100%; display: block; pointer-events: none;",
                if props.show_grid {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = baseline_y - (*tick / max_val) * plot_h;
                                rsx! {
                                    line {
                                        key: "grid-{idx}",
                                        x1: "{plot_x:.2}",
                                        y1: "{y:.2}",
                                        x2: "{plot_x_end:.2}",
                                        y2: "{y:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        "stroke-dasharray": props.grid_dashed.then_some("3 3"),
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
                                let y = baseline_y - (*tick / max_val) * plot_h;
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
                if let Some(active_idx) = active_index.filter(|&i| i < count) {
                    rect {
                        "data-slot": "chart-bar-cursor",
                        x: format!("{:.2}", plot_x + (active_idx as f64) * group_w),
                        y: "{plot_y:.2}",
                        width: "{group_w:.2}",
                        height: "{plot_h:.2}",
                        fill: "currentColor",
                        "fill-opacity": "0.4",
                        style: "color: var(--muted);",
                    }
                }
                g {
                    for bar in bars.iter() {
                        {
                            let bar_r = if props.stacked {
                                if top_stacked_series
                                    .get(bar.datum_index)
                                    .copied()
                                    .flatten()
                                    == Some(bar.series_index)
                                {
                                    rx
                                } else {
                                    0.0
                                }
                            } else {
                                rx
                            };
                            let bar_path = build_top_rounded_bar_path(
                                bar.x,
                                bar.y,
                                bar.width,
                                bar.height,
                                bar_r,
                            );
                            if bar_path.is_empty() {
                                rsx! {}
                            } else {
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
                                let (d_idx, s_idx) = (bar.datum_index, bar.series_index);
                                rsx! {
                                    path {
                                        key: "bar-{d_idx}-{s_idx}",
                                        d: "{bar_path}",
                                        fill: "currentColor",
                                        "fill-opacity": "{opacity}",
                                        style: "{color_style}",
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_x_axis {
                    g {
                        for &idx in visible_x_ticks.iter() {
                            {
                                if let (Some(datum), Some(&cx)) =
                                    (props.data.get(idx), xs.get(idx))
                                {
                                    rsx! {
                                        text {
                                            key: "xtick-{idx}",
                                            x: "{cx:.2}",
                                            y: "{x_label_y:.2}",
                                            "text-anchor": "middle",
                                            "dominant-baseline": "middle",
                                            "font-size": "11",
                                            fill: "currentColor",
                                            style: "color: var(--muted-foreground);",
                                            "{datum.label}"
                                        }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let (band_start, band_end) = hit_bands
                        .get(idx)
                        .copied()
                        .unwrap_or((plot_x, plot_x_end));
                    let left_px = band_start;
                    let width_px = (band_end - band_start).max(1.0);
                    let anchor_x = xs.get(idx).copied().unwrap_or(plot_x + plot_w * 0.5);
                    let peak = if props.stacked {
                        series_keys
                            .iter()
                            .map(|k| datum.value_for(k).max(0.0))
                            .sum::<f64>()
                    } else {
                        series_keys
                            .iter()
                            .map(|k| datum.value_for(k).max(0.0))
                            .fold(0.0_f64, f64::max)
                    };
                    let anchor_y = (baseline_y - (peak / max_val) * plot_h)
                        .clamp(plot_y, baseline_y);
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_px:.2}px; top: {plot_y:.2}px; width: {width_px:.2}px; height: {plot_h:.2}px; z-index: 5; pointer-events: none; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "bar-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "pointer-events-none absolute rounded-xs bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                        }
                    }
                }
            }
            div {
                "data-slot": "chart-pointer-layer",
                style: "position: absolute; inset: 0; z-index: 10; cursor: default;",
                onmousemove: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        match resolve_cartesian_hover_index(coords.x, coords.y, &layout, &xs_move) {
                            Some(idx) => {
                                c.set_active_px(idx, xs_move[idx], coords.y, plot);
                            }
                            None => {
                                if c.active_index.peek().is_some() {
                                    c.clear_active(None);
                                }
                            }
                        }
                    }
                },
                onmouseleave: move |_| {
                    if let Some(mut c) = ctx {
                        if c.active_index.peek().is_some() {
                            c.clear_active(None);
                        }
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        if let Some(idx) =
                            resolve_cartesian_hover_index(coords.x, coords.y, &layout, &xs_click)
                        {
                            c.set_active_px(idx, xs_click[idx], coords.y, plot);
                        }
                    }
                },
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
    /// Renders dashed horizontal grid lines when `true`, or solid lines when `false`.
    #[props(default = false)]
    pub grid_dashed: bool,
    /// Renders X-axis category labels when `true`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders Y-axis tick labels when `true`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Minimum horizontal pixel gap between rendered X-axis tick labels.
    #[props(default = 32.0)]
    pub min_tick_gap: f64,
    /// Renders a vertical hover cursor line at the active datum when `true`.
    #[props(default = true)]
    pub show_cursor: bool,
    /// Line stroke thickness in CSS pixels.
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
    struct LineSeriesGeometry {
        index: usize,
        key: String,
        path: String,
        pts: Vec<(f64, f64)>,
    }

    let mut size = use_signal(|| (600.0_f64, 300.0_f64));
    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let active_index = ctx.and_then(|c| (c.active_index)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let (raw_w, raw_h) = size();
    let layout = CartesianLayout::compute(raw_w, raw_h, props.show_x_axis, props.show_y_axis);
    let w = layout.width;
    let h = layout.height;
    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_w = layout.plot_w;
    let plot_h = layout.plot_h;
    let plot = (plot_x, plot_y, plot_w, plot_h);
    let plot_x_end = plot_x + plot_w;
    let baseline_y = plot_y + plot_h;

    let max_raw = props
        .data
        .iter()
        .flat_map(|d| series_keys.iter().map(|k| d.value_for(k).max(0.0)))
        .fold(0.0_f64, f64::max);
    let ticks = compute_nice_ticks(max_raw, 4);
    let max_val = ticks.last().copied().unwrap_or(1.0).max(1.0);

    let count = props.data.len();
    let xs: Vec<f64> = (0..count)
        .map(|i| {
            if count <= 1 {
                plot_x + plot_w * 0.5
            } else {
                plot_x + (i as f64 / (count - 1) as f64) * plot_w
            }
        })
        .collect();
    let x_labels: Vec<&str> = props.data.iter().map(|d| d.label.as_str()).collect();
    let visible_x_ticks = compute_visible_x_tick_indices(&xs, &x_labels, props.min_tick_gap);
    let hit_bands = compute_cartesian_hit_bands(&xs, plot_x, plot_w);

    let series_paths: Vec<LineSeriesGeometry> = series_keys
        .iter()
        .enumerate()
        .map(|(s_idx, key)| {
            let pts: Vec<(f64, f64)> = props
                .data
                .iter()
                .enumerate()
                .map(|(d_idx, datum)| {
                    let x = xs[d_idx];
                    let y = baseline_y - (datum.value_for(key).max(0.0) / max_val) * plot_h;
                    (x, y)
                })
                .collect();
            let path = build_polyline_path(&pts, props.smooth);
            LineSeriesGeometry {
                index: s_idx,
                key: key.clone(),
                path,
                pts,
            }
        })
        .collect();

    let wrapper_class = cn2("relative flex-1 min-h-0 w-full", props.class.as_deref());
    let wrapper_attrs = merge_props(
        vec![
            Attribute::new("data-slot", "chart-line", None, false),
            Attribute::new("class", wrapper_class, None, false),
            Attribute::new(
                "style",
                "position: relative; width: 100%; height: 100%; min-height: 0;",
                None,
                false,
            ),
        ],
        props.attributes,
    );
    let y_label_x = plot_x - 8.0;
    let x_label_y = baseline_y + 18.0;
    let sw = props.stroke_width;
    let view_box = format!("0 0 {w:.0} {h:.0}");
    let active_cursor_x = if props.show_cursor {
        active_index.and_then(|i| xs.get(i).copied())
    } else {
        None
    };
    let show_x_axis = props.show_x_axis;
    let show_y_axis = props.show_y_axis;
    let xs_move = xs.clone();
    let xs_click = xs.clone();

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                if let Some(mut c) = ctx {
                    c.plot_handle.set(Some(evt.data()));
                    c.sync_plot_offset();
                }
            },
            onresize: move |evt: ResizeEvent| {
                let measured = evt
                    .data()
                    .get_content_box_size()
                    .ok()
                    .filter(|s| {
                        s.width.is_finite()
                            && s.height.is_finite()
                            && s.width > 0.0
                            && s.height > 0.0
                    })
                    .or_else(|| {
                        evt.data().get_border_box_size().ok().filter(|s| {
                            s.width.is_finite()
                                && s.height.is_finite()
                                && s.width > 0.0
                                && s.height > 0.0
                        })
                    });
                if let Some(box_size) = measured {
                    let nw = box_size.width;
                    let nh = box_size.height;
                    let (cur_w, cur_h) = *size.peek();
                    if (cur_w - nw).abs() >= 0.5 || (cur_h - nh).abs() >= 0.5 {
                        size.set((nw, nh));
                        if let Some(mut c) = ctx {
                            c.set_canvas_size(nw, nh);
                            let next_layout =
                                CartesianLayout::compute(nw, nh, show_x_axis, show_y_axis);
                            c.set_plot_bounds(
                                next_layout.plot_x,
                                next_layout.plot_y,
                                next_layout.plot_w,
                                next_layout.plot_h,
                            );
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.sync_plot_offset();
                }
            },
            ..wrapper_attrs,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{view_box}",
                class: "block h-full w-full",
                style: "width: 100%; height: 100%; display: block; pointer-events: none;",
                if props.show_grid {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = baseline_y - (*tick / max_val) * plot_h;
                                rsx! {
                                    line {
                                        key: "grid-{idx}",
                                        x1: "{plot_x:.2}",
                                        y1: "{y:.2}",
                                        x2: "{plot_x_end:.2}",
                                        y2: "{y:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        "stroke-dasharray": props.grid_dashed.then_some("3 3"),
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
                                let y = baseline_y - (*tick / max_val) * plot_h;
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
                        y1: "{plot_y:.2}",
                        x2: "{cx:.2}",
                        y2: "{baseline_y:.2}",
                        stroke: "currentColor",
                        stroke_width: "1",
                        style: "color: var(--border);",
                    }
                }
                for series in series_paths.iter() {
                    {
                        let color_style = chart_series_color_style(&series.key, series.index);
                        let opacity = if active_series
                            .as_deref()
                            .is_some_and(|s| s != series.key.as_str())
                        {
                            "0.25"
                        } else {
                            "1"
                        };
                        let key = series.key.as_str();
                        let path_d = series.path.as_str();
                        rsx! {
                            g { key: "line-series-{key}",
                                if !path_d.is_empty() {
                                    path {
                                        d: "{path_d}",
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
                                    for (d_idx, (px, py)) in series.pts.iter().enumerate() {
                                        {
                                            if active_index == Some(d_idx) {
                                                rsx! {}
                                            } else {
                                                rsx! {
                                                    circle {
                                                        key: "dot-{key}-{d_idx}",
                                                        cx: "{px:.2}",
                                                        cy: "{py:.2}",
                                                        r: "3.5",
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
                }
                if let Some(a_idx) = active_index {
                    g {
                        for series in series_paths.iter() {
                            {
                                if let Some(&(ax, ay)) = series.pts.get(a_idx) {
                                    let color_style =
                                        chart_series_color_style(&series.key, series.index);
                                    let opacity = if active_series
                                        .as_deref()
                                        .is_some_and(|s| s != series.key.as_str())
                                    {
                                        "0.25"
                                    } else {
                                        "1"
                                    };
                                    let key = series.key.as_str();
                                    rsx! {
                                        g {
                                            key: "line-active-dot-{key}",
                                            circle {
                                                cx: "{ax:.2}",
                                                cy: "{ay:.2}",
                                                r: "6",
                                                fill: "currentColor",
                                                "fill-opacity": "{opacity}",
                                                style: "color: var(--background);",
                                            }
                                            circle {
                                                cx: "{ax:.2}",
                                                cy: "{ay:.2}",
                                                r: "4",
                                                fill: "currentColor",
                                                "fill-opacity": "{opacity}",
                                                style: "{color_style}",
                                            }
                                        }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                        }
                    }
                }
                if props.show_x_axis {
                    g {
                        for &idx in visible_x_ticks.iter() {
                            {
                                if let (Some(datum), Some(&cx)) =
                                    (props.data.get(idx), xs.get(idx))
                                {
                                    let anchor = if count > 1 && idx == 0 && !props.show_y_axis {
                                        "start"
                                    } else if count > 1 && idx + 1 == count {
                                        "end"
                                    } else {
                                        "middle"
                                    };
                                    rsx! {
                                        text {
                                            key: "xtick-{idx}",
                                            x: "{cx:.2}",
                                            y: "{x_label_y:.2}",
                                            "text-anchor": "{anchor}",
                                            "dominant-baseline": "middle",
                                            "font-size": "11",
                                            fill: "currentColor",
                                            style: "color: var(--muted-foreground);",
                                            "{datum.label}"
                                        }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let (band_start, band_end) = hit_bands
                        .get(idx)
                        .copied()
                        .unwrap_or((plot_x, plot_x_end));
                    let left_px = band_start;
                    let width_px = (band_end - band_start).max(1.0);
                    let anchor_x = xs.get(idx).copied().unwrap_or(plot_x + plot_w * 0.5);
                    let peak = series_keys
                        .iter()
                        .map(|k| datum.value_for(k).max(0.0))
                        .fold(0.0_f64, f64::max);
                    let anchor_y = (baseline_y - (peak / max_val) * plot_h)
                        .clamp(plot_y, baseline_y);
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_px:.2}px; top: {plot_y:.2}px; width: {width_px:.2}px; height: {plot_h:.2}px; z-index: 5; pointer-events: none; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "line-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "pointer-events-none absolute rounded-xs bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                        }
                    }
                }
            }
            div {
                "data-slot": "chart-pointer-layer",
                style: "position: absolute; inset: 0; z-index: 10; cursor: default;",
                onmousemove: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        match resolve_cartesian_hover_index(coords.x, coords.y, &layout, &xs_move) {
                            Some(idx) => {
                                c.set_active_px(idx, xs_move[idx], coords.y, plot);
                            }
                            None => {
                                if c.active_index.peek().is_some() {
                                    c.clear_active(None);
                                }
                            }
                        }
                    }
                },
                onmouseleave: move |_| {
                    if let Some(mut c) = ctx {
                        if c.active_index.peek().is_some() {
                            c.clear_active(None);
                        }
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        if let Some(idx) =
                            resolve_cartesian_hover_index(coords.x, coords.y, &layout, &xs_click)
                        {
                            c.set_active_px(idx, xs_click[idx], coords.y, plot);
                        }
                    }
                },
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
    /// Renders dashed horizontal grid lines when `true`, or solid lines when `false`.
    #[props(default = false)]
    pub grid_dashed: bool,
    /// Renders X-axis category labels when `true`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders Y-axis tick labels when `true`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Minimum horizontal pixel gap between rendered X-axis tick labels.
    #[props(default = 32.0)]
    pub min_tick_gap: f64,
    /// Applies a vertical linear gradient fill to each series area when `true`.
    #[props(default = true)]
    pub gradient: bool,
    /// Renders a vertical hover cursor line at the active datum when `true`.
    #[props(default = true)]
    pub show_cursor: bool,
    /// Opacity applied to the shaded area fill when `gradient` is `false` (`0.0..=1.0`).
    #[props(default = 0.25)]
    pub fill_opacity: f64,
    /// Top stroke thickness in CSS pixels.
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
    struct AreaSeriesGeometry {
        index: usize,
        key: String,
        area_d: String,
        stroke_d: String,
        top_pts: Vec<(f64, f64)>,
    }

    let chart_id = use_hook(|| format!("area-{}", NEXT_CHART_ID.fetch_add(1, Ordering::Relaxed)));
    let mut size = use_signal(|| (600.0_f64, 300.0_f64));
    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let active_index = ctx.and_then(|c| (c.active_index)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let (raw_w, raw_h) = size();
    let layout = CartesianLayout::compute(raw_w, raw_h, props.show_x_axis, props.show_y_axis);
    let w = layout.width;
    let h = layout.height;
    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_w = layout.plot_w;
    let plot_h = layout.plot_h;
    let plot = (plot_x, plot_y, plot_w, plot_h);
    let plot_x_end = plot_x + plot_w;
    let baseline_y = plot_y + plot_h;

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
    let xs: Vec<f64> = (0..count)
        .map(|i| {
            if count <= 1 {
                plot_x + plot_w * 0.5
            } else {
                plot_x + (i as f64 / (count - 1) as f64) * plot_w
            }
        })
        .collect();
    let x_labels: Vec<&str> = props.data.iter().map(|d| d.label.as_str()).collect();
    let visible_x_ticks = compute_visible_x_tick_indices(&xs, &x_labels, props.min_tick_gap);
    let hit_bands = compute_cartesian_hit_bands(&xs, plot_x, plot_w);

    let mut cumulative = vec![0.0_f64; count];
    let mut series_areas: Vec<AreaSeriesGeometry> = Vec::with_capacity(series_keys.len());

    for (s_idx, key) in series_keys.iter().enumerate() {
        let mut top_pts = Vec::with_capacity(count);
        let mut bottom_pts = Vec::with_capacity(count);
        for (d_idx, datum) in props.data.iter().enumerate() {
            let x = xs[d_idx];
            let val = datum.value_for(key).max(0.0);
            let base_val = if props.stacked {
                cumulative[d_idx]
            } else {
                0.0
            };
            let top_val = base_val + val;
            if props.stacked {
                cumulative[d_idx] = top_val;
            }
            let y_bottom = baseline_y - (base_val / max_val) * plot_h;
            let y_top = baseline_y - (top_val / max_val) * plot_h;
            bottom_pts.push((x, y_bottom));
            top_pts.push((x, y_top));
        }
        let area_d = build_area_path(&top_pts, &bottom_pts, props.smooth);
        let stroke_d = build_polyline_path(&top_pts, props.smooth);
        series_areas.push(AreaSeriesGeometry {
            index: s_idx,
            key: key.clone(),
            area_d,
            stroke_d,
            top_pts,
        });
    }

    let wrapper_class = cn2("relative flex-1 min-h-0 w-full", props.class.as_deref());
    let wrapper_attrs = merge_props(
        vec![
            Attribute::new("data-slot", "chart-area", None, false),
            Attribute::new("class", wrapper_class, None, false),
            Attribute::new(
                "style",
                "position: relative; width: 100%; height: 100%; min-height: 0;",
                None,
                false,
            ),
        ],
        props.attributes,
    );
    let base_fill_opacity = props.fill_opacity.clamp(0.0, 1.0);
    let y_label_x = plot_x - 8.0;
    let x_label_y = baseline_y + 18.0;
    let sw = props.stroke_width;
    let view_box = format!("0 0 {w:.0} {h:.0}");
    let active_cursor_x = if props.show_cursor {
        active_index.and_then(|i| xs.get(i).copied())
    } else {
        None
    };
    let show_x_axis = props.show_x_axis;
    let show_y_axis = props.show_y_axis;
    let xs_move = xs.clone();
    let xs_click = xs.clone();

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                if let Some(mut c) = ctx {
                    c.plot_handle.set(Some(evt.data()));
                    c.sync_plot_offset();
                }
            },
            onresize: move |evt: ResizeEvent| {
                let measured = evt
                    .data()
                    .get_content_box_size()
                    .ok()
                    .filter(|s| {
                        s.width.is_finite()
                            && s.height.is_finite()
                            && s.width > 0.0
                            && s.height > 0.0
                    })
                    .or_else(|| {
                        evt.data().get_border_box_size().ok().filter(|s| {
                            s.width.is_finite()
                                && s.height.is_finite()
                                && s.width > 0.0
                                && s.height > 0.0
                        })
                    });
                if let Some(box_size) = measured {
                    let nw = box_size.width;
                    let nh = box_size.height;
                    let (cur_w, cur_h) = *size.peek();
                    if (cur_w - nw).abs() >= 0.5 || (cur_h - nh).abs() >= 0.5 {
                        size.set((nw, nh));
                        if let Some(mut c) = ctx {
                            c.set_canvas_size(nw, nh);
                            let next_layout =
                                CartesianLayout::compute(nw, nh, show_x_axis, show_y_axis);
                            c.set_plot_bounds(
                                next_layout.plot_x,
                                next_layout.plot_y,
                                next_layout.plot_w,
                                next_layout.plot_h,
                            );
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.sync_plot_offset();
                }
            },
            ..wrapper_attrs,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{view_box}",
                class: "block h-full w-full",
                style: "width: 100%; height: 100%; display: block; pointer-events: none;",
                if props.gradient {
                    defs {
                        for (s_idx, key) in series_keys.iter().enumerate() {
                            {
                                let grad_id =
                                    format!("fill-{chart_id}-{}", sanitize_css_ident(key));
                                let color = chart_series_color_var(key, s_idx);
                                let stop_style = format!("color: {color};");
                                rsx! {
                                    linearGradient {
                                        key: "grad-{grad_id}",
                                        id: "{grad_id}",
                                        x1: "0",
                                        y1: "0",
                                        x2: "0",
                                        y2: "1",
                                        stop {
                                            offset: "5%",
                                            style: "{stop_style}",
                                            "stop-color": "currentColor",
                                            "stop-opacity": "0.8",
                                        }
                                        stop {
                                            offset: "95%",
                                            style: "{stop_style}",
                                            "stop-color": "currentColor",
                                            "stop-opacity": "0.1",
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if props.show_grid {
                    g {
                        for (idx, tick) in ticks.iter().enumerate() {
                            {
                                let y = baseline_y - (*tick / max_val) * plot_h;
                                rsx! {
                                    line {
                                        key: "grid-{idx}",
                                        x1: "{plot_x:.2}",
                                        y1: "{y:.2}",
                                        x2: "{plot_x_end:.2}",
                                        y2: "{y:.2}",
                                        stroke: "currentColor",
                                        stroke_width: "1",
                                        "stroke-dasharray": props.grid_dashed.then_some("3 3"),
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
                                let y = baseline_y - (*tick / max_val) * plot_h;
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
                for series in series_areas.iter() {
                    {
                        let key = series.key.as_str();
                        let area_d = series.area_d.as_str();
                        let stroke_d = series.stroke_d.as_str();
                        let color_style = chart_series_color_style(key, series.index);
                        let dimmed = active_series
                            .as_deref()
                            .is_some_and(|s| s != key);
                        let area_fill = if props.gradient {
                            format!("url(#fill-{chart_id}-{})", sanitize_css_ident(key))
                        } else {
                            "currentColor".to_owned()
                        };
                        let fill_op = if props.gradient {
                            if dimmed {
                                "0.25".to_owned()
                            } else {
                                "1".to_owned()
                            }
                        } else {
                            let op = if dimmed {
                                base_fill_opacity * 0.25
                            } else {
                                base_fill_opacity
                            };
                            format!("{op:.2}")
                        };
                        let stroke_op = if dimmed { "0.25" } else { "1" };

                        rsx! {
                            g { key: "area-series-{key}",
                                if !area_d.is_empty() {
                                    path {
                                        d: "{area_d}",
                                        fill: "{area_fill}",
                                        "fill-opacity": "{fill_op}",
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
                        y1: "{plot_y:.2}",
                        x2: "{cx:.2}",
                        y2: "{baseline_y:.2}",
                        stroke: "currentColor",
                        stroke_width: "1",
                        style: "color: var(--border);",
                    }
                }
                if let Some(a_idx) = active_index {
                    g {
                        for series in series_areas.iter() {
                            {
                                if let Some(&(ax, ay)) = series.top_pts.get(a_idx) {
                                    let key = series.key.as_str();
                                    let color_style =
                                        chart_series_color_style(key, series.index);
                                    let opacity = if active_series
                                        .as_deref()
                                        .is_some_and(|s| s != key)
                                    {
                                        "0.25"
                                    } else {
                                        "1"
                                    };
                                    rsx! {
                                        g {
                                            key: "area-active-dot-{key}",
                                            circle {
                                                cx: "{ax:.2}",
                                                cy: "{ay:.2}",
                                                r: "5.5",
                                                fill: "currentColor",
                                                "fill-opacity": "{opacity}",
                                                style: "color: var(--background);",
                                            }
                                            circle {
                                                cx: "{ax:.2}",
                                                cy: "{ay:.2}",
                                                r: "3.5",
                                                fill: "currentColor",
                                                "fill-opacity": "{opacity}",
                                                style: "{color_style}",
                                            }
                                        }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                        }
                    }
                }
                if props.show_x_axis {
                    g {
                        for &idx in visible_x_ticks.iter() {
                            {
                                if let (Some(datum), Some(&cx)) =
                                    (props.data.get(idx), xs.get(idx))
                                {
                                    let anchor = if count > 1 && idx == 0 && !props.show_y_axis {
                                        "start"
                                    } else if count > 1 && idx + 1 == count {
                                        "end"
                                    } else {
                                        "middle"
                                    };
                                    rsx! {
                                        text {
                                            key: "xtick-{idx}",
                                            x: "{cx:.2}",
                                            y: "{x_label_y:.2}",
                                            "text-anchor": "{anchor}",
                                            "dominant-baseline": "middle",
                                            "font-size": "11",
                                            fill: "currentColor",
                                            style: "color: var(--muted-foreground);",
                                            "{datum.label}"
                                        }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                        }
                    }
                }
            }
            for (idx, datum) in props.data.iter().enumerate() {
                {
                    let (band_start, band_end) = hit_bands
                        .get(idx)
                        .copied()
                        .unwrap_or((plot_x, plot_x_end));
                    let left_px = band_start;
                    let width_px = (band_end - band_start).max(1.0);
                    let anchor_x = xs.get(idx).copied().unwrap_or(plot_x + plot_w * 0.5);
                    let peak = if props.stacked {
                        series_keys
                            .iter()
                            .map(|k| datum.value_for(k).max(0.0))
                            .sum::<f64>()
                    } else {
                        series_keys
                            .iter()
                            .map(|k| datum.value_for(k).max(0.0))
                            .fold(0.0_f64, f64::max)
                    };
                    let anchor_y = (baseline_y - (peak / max_val) * plot_h)
                        .clamp(plot_y, baseline_y);
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_px:.2}px; top: {plot_y:.2}px; width: {width_px:.2}px; height: {plot_h:.2}px; z-index: 5; pointer-events: none; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "area-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "pointer-events-none absolute rounded-xs bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                        }
                    }
                }
            }
            div {
                "data-slot": "chart-pointer-layer",
                style: "position: absolute; inset: 0; z-index: 10; cursor: default;",
                onmousemove: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        match resolve_cartesian_hover_index(coords.x, coords.y, &layout, &xs_move) {
                            Some(idx) => {
                                c.set_active_px(idx, xs_move[idx], coords.y, plot);
                            }
                            None => {
                                if c.active_index.peek().is_some() {
                                    c.clear_active(None);
                                }
                            }
                        }
                    }
                },
                onmouseleave: move |_| {
                    if let Some(mut c) = ctx {
                        if c.active_index.peek().is_some() {
                            c.clear_active(None);
                        }
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        if let Some(idx) =
                            resolve_cartesian_hover_index(coords.x, coords.y, &layout, &xs_click)
                        {
                            c.set_active_px(idx, xs_click[idx], coords.y, plot);
                        }
                    }
                },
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

/// Dual-host pure RSX SVG pie and donut chart with full-geometry polar hover
/// and keyboard centroid fallback.
#[component]
pub fn PieChart(props: PieChartProps) -> Element {
    let mut size = use_signal(|| (320.0_f64, 260.0_f64));
    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());

    let (raw_w, raw_h) = size();
    let w = if raw_w.is_finite() {
        raw_w.max(120.0)
    } else {
        320.0
    };
    let h = if raw_h.is_finite() {
        raw_h.max(80.0)
    } else {
        260.0
    };
    let cx = w * 0.5;
    let cy = h * 0.5;
    let min_dim = w.min(h);
    let outer_r = (min_dim * 0.42).max(24.0);
    let inner_ratio = if props.outer_radius.is_finite()
        && props.outer_radius > 0.0
        && props.inner_radius.is_finite()
    {
        (props.inner_radius.max(0.0) / props.outer_radius).clamp(0.0, 0.9)
    } else {
        0.0
    };
    let inner_r = outer_r * inner_ratio;
    let plot = (0.0, 0.0, w, h);
    let view_box = format!("0 0 {w:.0} {h:.0}");

    let slices = compute_pie_slices(
        &props.data,
        props.value_key.as_deref(),
        cx,
        cy,
        outer_r,
        inner_r,
    );
    let slices_move = slices.clone();
    let slices_click = slices.clone();
    let wrapper_class = cn2("relative flex-1 min-h-0 w-full", props.class.as_deref());
    let wrapper_attrs = merge_props(
        vec![
            Attribute::new("data-slot", "chart-pie", None, false),
            Attribute::new("class", wrapper_class, None, false),
            Attribute::new(
                "style",
                "position: relative; width: 100%; height: 100%; min-height: 0;",
                None,
                false,
            ),
        ],
        props.attributes,
    );

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                if let Some(mut c) = ctx {
                    c.plot_handle.set(Some(evt.data()));
                    c.sync_plot_offset();
                }
            },
            onresize: move |evt: ResizeEvent| {
                let measured = evt
                    .data()
                    .get_content_box_size()
                    .ok()
                    .filter(|s| {
                        s.width.is_finite()
                            && s.height.is_finite()
                            && s.width > 0.0
                            && s.height > 0.0
                    })
                    .or_else(|| {
                        evt.data().get_border_box_size().ok().filter(|s| {
                            s.width.is_finite()
                                && s.height.is_finite()
                                && s.width > 0.0
                                && s.height > 0.0
                        })
                    });
                if let Some(box_size) = measured {
                    let nw = box_size.width;
                    let nh = box_size.height;
                    let (cur_w, cur_h) = *size.peek();
                    if (cur_w - nw).abs() >= 0.5 || (cur_h - nh).abs() >= 0.5 {
                        size.set((nw, nh));
                        if let Some(mut c) = ctx {
                            c.set_canvas_size(nw, nh);
                            c.set_plot_bounds(0.0, 0.0, nw, nh);
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.sync_plot_offset();
                }
            },
            ..wrapper_attrs,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{view_box}",
                class: "block h-full w-full",
                style: "width: 100%; height: 100%; display: block; pointer-events: none;",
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
                                    let lx = slice.centroid_x;
                                    let ly = slice.centroid_y;
                                    let pct_text = format!("{:.0}%", slice.percentage);
                                    rsx! {
                                        text {
                                            key: "pie-label-{d_idx}",
                                            x: "{lx:.2}",
                                            y: "{ly:.2}",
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
                    let anchor_x = slice.centroid_x;
                    let anchor_y = slice.centroid_y;
                    let hit_size = 28.0_f64;
                    let left_px = (anchor_x - hit_size * 0.5).clamp(0.0, (w - hit_size).max(0.0));
                    let top_px = (anchor_y - hit_size * 0.5).clamp(0.0, (h - hit_size).max(0.0));
                    let aria_label = props
                        .data
                        .get(idx)
                        .map(|d| format_datum_aria_label(d, config.as_ref()))
                        .unwrap_or_else(|| slice.label.clone());
                    let btn_style = format!(
                        "position: absolute; left: {left_px:.2}px; top: {top_px:.2}px; width: {hit_size:.2}px; height: {hit_size:.2}px; z-index: 5; pointer-events: none; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "pie-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "pointer-events-none absolute rounded-full bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                        }
                    }
                }
            }
            div {
                "data-slot": "chart-pointer-layer",
                style: "position: absolute; inset: 0; z-index: 10; cursor: default;",
                onmousemove: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        match resolve_pie_hit(
                            coords.x,
                            coords.y,
                            cx,
                            cy,
                            inner_r,
                            outer_r,
                            &slices_move,
                        ) {
                            Some(idx) => {
                                c.set_active_px(idx, coords.x, coords.y, plot);
                            }
                            None => {
                                if c.active_index.peek().is_some() {
                                    c.clear_active(None);
                                }
                            }
                        }
                    }
                },
                onmouseleave: move |_| {
                    if let Some(mut c) = ctx {
                        if c.active_index.peek().is_some() {
                            c.clear_active(None);
                        }
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        if let Some(idx) = resolve_pie_hit(
                            coords.x,
                            coords.y,
                            cx,
                            cy,
                            inner_r,
                            outer_r,
                            &slices_click,
                        ) {
                            c.set_active_px(idx, coords.x, coords.y, plot);
                        }
                    }
                },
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
/// series polygons, full-geometry spoke hover, and keyboard vertex fallback.
#[component]
pub fn RadarChart(props: RadarChartProps) -> Element {
    let mut size = use_signal(|| (320.0_f64, 260.0_f64));
    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());
    let series_keys = resolve_series_keys(&props.data, config.as_ref(), &props.series);

    let (raw_w, raw_h) = size();
    let w = if raw_w.is_finite() {
        raw_w.max(120.0)
    } else {
        320.0
    };
    let h = if raw_h.is_finite() {
        raw_h.max(80.0)
    } else {
        260.0
    };
    let cx = w * 0.5;
    let cy = h * 0.5;
    let min_dim = w.min(h);
    let outer_r = (min_dim * 0.36).max(24.0);
    let plot = (0.0, 0.0, w, h);
    let view_box = format!("0 0 {w:.0} {h:.0}");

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
    let wrapper_class = cn2("relative flex-1 min-h-0 w-full", props.class.as_deref());
    let wrapper_attrs = merge_props(
        vec![
            Attribute::new("data-slot", "chart-radar", None, false),
            Attribute::new("class", wrapper_class, None, false),
            Attribute::new(
                "style",
                "position: relative; width: 100%; height: 100%; min-height: 0;",
                None,
                false,
            ),
        ],
        props.attributes,
    );

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                if let Some(mut c) = ctx {
                    c.plot_handle.set(Some(evt.data()));
                    c.sync_plot_offset();
                }
            },
            onresize: move |evt: ResizeEvent| {
                let measured = evt
                    .data()
                    .get_content_box_size()
                    .ok()
                    .filter(|s| {
                        s.width.is_finite()
                            && s.height.is_finite()
                            && s.width > 0.0
                            && s.height > 0.0
                    })
                    .or_else(|| {
                        evt.data().get_border_box_size().ok().filter(|s| {
                            s.width.is_finite()
                                && s.height.is_finite()
                                && s.width > 0.0
                                && s.height > 0.0
                        })
                    });
                if let Some(box_size) = measured {
                    let nw = box_size.width;
                    let nh = box_size.height;
                    let (cur_w, cur_h) = *size.peek();
                    if (cur_w - nw).abs() >= 0.5 || (cur_h - nh).abs() >= 0.5 {
                        size.set((nw, nh));
                        if let Some(mut c) = ctx {
                            c.set_canvas_size(nw, nh);
                            c.set_plot_bounds(0.0, 0.0, nw, nh);
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.sync_plot_offset();
                }
            },
            ..wrapper_attrs,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{view_box}",
                class: "block h-full w-full",
                style: "width: 100%; height: 100%; display: block; pointer-events: none;",
                if props.show_grid && sides >= 3 {
                    g {
                        for lvl in 1..=levels {
                            {
                                let r = outer_r * (lvl as f64 / levels as f64);
                                let pts = build_radar_grid_polygon_points(cx, cy, r, sides);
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
                                let (sx, sy) = polar_deg_to_cartesian(
                                    cx,
                                    cy,
                                    outer_r,
                                    (idx as f64) * angle_step,
                                );
                                rsx! {
                                    line {
                                        key: "radar-spoke-{idx}",
                                        x1: "{cx:.2}",
                                        y1: "{cy:.2}",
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
                                let pts =
                                    build_radar_polygon_points(cx, cy, outer_r, &vals, max_val);
                                let color_style = chart_series_color_style(key, s_idx);
                                let dimmed = active_series
                                    .as_deref()
                                    .is_some_and(|s| s != key.as_str());
                                let fill_op =
                                    if dimmed { base_fill_op * 0.25 } else { base_fill_op };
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
                                    cx,
                                    cy,
                                    outer_r + 18.0,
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
                        cx,
                        cy,
                        outer_r,
                        (idx as f64) * angle_step,
                    );
                    let hit_size = 28.0_f64;
                    let left_px = (vx - hit_size * 0.5).clamp(0.0, (w - hit_size).max(0.0));
                    let top_px = (vy - hit_size * 0.5).clamp(0.0, (h - hit_size).max(0.0));
                    let aria_label = format_datum_aria_label(datum, config.as_ref());
                    let btn_style = format!(
                        "position: absolute; left: {left_px:.2}px; top: {top_px:.2}px; width: {hit_size:.2}px; height: {hit_size:.2}px; z-index: 5; pointer-events: none; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "radar-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "pointer-events-none absolute rounded-full bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, vx, vy, plot);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, vx, vy, plot);
                                }
                            },
                        }
                    }
                }
            }
            div {
                "data-slot": "chart-pointer-layer",
                style: "position: absolute; inset: 0; z-index: 10; cursor: default;",
                onmousemove: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        match resolve_radar_spoke_hit(
                            coords.x,
                            coords.y,
                            cx,
                            cy,
                            outer_r,
                            sides,
                        ) {
                            Some(idx) => {
                                c.set_active_px(idx, coords.x, coords.y, plot);
                            }
                            None => {
                                if c.active_index.peek().is_some() {
                                    c.clear_active(None);
                                }
                            }
                        }
                    }
                },
                onmouseleave: move |_| {
                    if let Some(mut c) = ctx {
                        if c.active_index.peek().is_some() {
                            c.clear_active(None);
                        }
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        if let Some(idx) = resolve_radar_spoke_hit(
                            coords.x,
                            coords.y,
                            cx,
                            cy,
                            outer_r,
                            sides,
                        ) {
                            c.set_active_px(idx, coords.x, coords.y, plot);
                        }
                    }
                },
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

/// Dual-host pure RSX SVG concentric radial bar chart with full-geometry ring
/// hover and keyboard arc-tip fallback.
#[component]
pub fn RadialChart(props: RadialChartProps) -> Element {
    let mut size = use_signal(|| (320.0_f64, 260.0_f64));
    let ctx = try_use_chart();
    sync_context_data(ctx, &props.data);
    let config = ctx.map(|c| (c.config)());
    let active_series = ctx.and_then(|c| (c.active_series)());

    let (raw_w, raw_h) = size();
    let w = if raw_w.is_finite() {
        raw_w.max(120.0)
    } else {
        320.0
    };
    let h = if raw_h.is_finite() {
        raw_h.max(80.0)
    } else {
        260.0
    };
    let cx = w * 0.5;
    let cy = h * 0.5;
    let min_dim = w.min(h);
    let outer_r = (min_dim * 0.42).max(24.0);
    let inner_ratio = if props.outer_radius.is_finite()
        && props.outer_radius > 0.0
        && props.inner_radius.is_finite()
    {
        (props.inner_radius.max(0.0) / props.outer_radius).clamp(0.2, 0.85)
    } else {
        0.35
    };
    let inner_r = (outer_r * inner_ratio)
        .max(14.0)
        .min((outer_r - 8.0).max(0.0));
    let plot = (0.0, 0.0, w, h);
    let view_box = format!("0 0 {w:.0} {h:.0}");

    let bars = compute_radial_bars(
        &props.data,
        props.value_key.as_deref(),
        cx,
        cy,
        outer_r,
        inner_r,
        props.max_value,
        props.start_angle,
        props.end_angle,
    );
    let stroke_width = bars.first().map(|b| b.stroke_width).unwrap_or(10.0);
    let bars_move = bars.clone();
    let bars_click = bars.clone();
    let wrapper_class = cn2("relative flex-1 min-h-0 w-full", props.class.as_deref());
    let wrapper_attrs = merge_props(
        vec![
            Attribute::new("data-slot", "chart-radial", None, false),
            Attribute::new("class", wrapper_class, None, false),
            Attribute::new(
                "style",
                "position: relative; width: 100%; height: 100%; min-height: 0;",
                None,
                false,
            ),
        ],
        props.attributes,
    );

    rsx! {
        div {
            onmounted: move |evt: MountedEvent| {
                if let Some(mut c) = ctx {
                    c.plot_handle.set(Some(evt.data()));
                    c.sync_plot_offset();
                }
            },
            onresize: move |evt: ResizeEvent| {
                let measured = evt
                    .data()
                    .get_content_box_size()
                    .ok()
                    .filter(|s| {
                        s.width.is_finite()
                            && s.height.is_finite()
                            && s.width > 0.0
                            && s.height > 0.0
                    })
                    .or_else(|| {
                        evt.data().get_border_box_size().ok().filter(|s| {
                            s.width.is_finite()
                                && s.height.is_finite()
                                && s.width > 0.0
                                && s.height > 0.0
                        })
                    });
                if let Some(box_size) = measured {
                    let nw = box_size.width;
                    let nh = box_size.height;
                    let (cur_w, cur_h) = *size.peek();
                    if (cur_w - nw).abs() >= 0.5 || (cur_h - nh).abs() >= 0.5 {
                        size.set((nw, nh));
                        if let Some(mut c) = ctx {
                            c.set_canvas_size(nw, nh);
                            c.set_plot_bounds(0.0, 0.0, nw, nh);
                        }
                    }
                }
                if let Some(c) = ctx {
                    c.sync_plot_offset();
                }
            },
            ..wrapper_attrs,
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{view_box}",
                class: "block h-full w-full",
                style: "width: 100%; height: 100%; display: block; pointer-events: none;",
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
                    let anchor_x = bar.tip_x;
                    let anchor_y = bar.tip_y;
                    let hit_size = 28.0_f64;
                    let left_px = (anchor_x - hit_size * 0.5).clamp(0.0, (w - hit_size).max(0.0));
                    let top_px = (anchor_y - hit_size * 0.5).clamp(0.0, (h - hit_size).max(0.0));
                    let aria_label = props
                        .data
                        .get(idx)
                        .map(|d| format_datum_aria_label(d, config.as_ref()))
                        .unwrap_or_else(|| bar.label.clone());
                    let btn_style = format!(
                        "position: absolute; left: {left_px:.2}px; top: {top_px:.2}px; width: {hit_size:.2}px; height: {hit_size:.2}px; z-index: 5; pointer-events: none; background: transparent; border: 0; padding: 0;"
                    );

                    rsx! {
                        button {
                            key: "radial-hit-{idx}",
                            r#type: "button",
                            "data-slot": "chart-hit-target",
                            "data-index": "{idx}",
                            "aria-label": "{aria_label}",
                            class: "pointer-events-none absolute rounded-full bg-transparent border-0 p-0 focus-visible:outline-2 focus-visible:outline-ring",
                            style: "{btn_style}",
                            onfocus: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                            onblur: move |_| {
                                if let Some(mut c) = ctx {
                                    c.clear_active(Some(idx));
                                }
                            },
                            onclick: move |_| {
                                if let Some(mut c) = ctx {
                                    c.set_active_px(idx, anchor_x, anchor_y, plot);
                                }
                            },
                        }
                    }
                }
            }
            div {
                "data-slot": "chart-pointer-layer",
                style: "position: absolute; inset: 0; z-index: 10; cursor: default;",
                onmousemove: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        match resolve_radial_ring_hit(
                            coords.x,
                            coords.y,
                            cx,
                            cy,
                            &bars_move,
                            stroke_width,
                        ) {
                            Some(idx) => {
                                c.set_active_px(idx, coords.x, coords.y, plot);
                            }
                            None => {
                                if c.active_index.peek().is_some() {
                                    c.clear_active(None);
                                }
                            }
                        }
                    }
                },
                onmouseleave: move |_| {
                    if let Some(mut c) = ctx {
                        if c.active_index.peek().is_some() {
                            c.clear_active(None);
                        }
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if let Some(mut c) = ctx {
                        let coords = evt.element_coordinates();
                        if let Some(idx) = resolve_radial_ring_hit(
                            coords.x,
                            coords.y,
                            cx,
                            cy,
                            &bars_click,
                            stroke_width,
                        ) {
                            c.set_active_px(idx, coords.x, coords.y, plot);
                        }
                    }
                },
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
        let rings = compute_radial_bars(
            &radial_data,
            None,
            160.0,
            130.0,
            104.0,
            44.0,
            None,
            0.0,
            360.0,
        );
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

        let merged_tooltip = cn2(
            "cn-chart-tooltip grid min-w-32 items-start",
            Some("tracking-wide"),
        );
        let tokens: Vec<&str> = merged_tooltip.split_whitespace().collect();
        assert!(tokens.contains(&"grid"), "got: {merged_tooltip}");
        assert!(tokens.contains(&"tracking-wide"), "got: {merged_tooltip}");

        let merged_legend = cn(["flex items-center justify-center gap-4", "pt-3"]);
        let legend_tokens: Vec<&str> = merged_legend.split_whitespace().collect();
        assert!(legend_tokens.contains(&"flex"), "got: {merged_legend}");
    }

    #[test]
    fn cartesian_layout_adapts_margins_and_wide_aspect_without_letterboxing() {
        let wide_no_y = CartesianLayout::compute(1200.0, 250.0, true, false);
        assert_eq!(wide_no_y.width, 1200.0);
        assert_eq!(wide_no_y.height, 250.0);
        assert_eq!(wide_no_y.plot_x, 12.0);
        assert_eq!(wide_no_y.plot_y, 12.0);
        assert_eq!(wide_no_y.plot_w, 1176.0);
        assert_eq!(wide_no_y.plot_h, 210.0);

        let wide_with_y = CartesianLayout::compute(1200.0, 250.0, true, true);
        assert_eq!(wide_with_y.plot_x, 48.0);
        assert_eq!(wide_with_y.plot_w, 1140.0);
        assert_eq!(wide_with_y.plot_h, 210.0);

        let no_x = CartesianLayout::compute(1200.0, 250.0, false, false);
        assert_eq!(no_x.plot_x, 12.0);
        assert_eq!(no_x.plot_w, 1176.0);
        assert_eq!(no_x.plot_h, 228.0);

        let clamped = CartesianLayout::compute(f64::NAN, 40.0, true, true);
        assert_eq!(clamped.width, 120.0);
        assert_eq!(clamped.height, 80.0);
        assert!(clamped.plot_w >= 16.0);
        assert!(clamped.plot_h >= 16.0);
    }

    #[test]
    fn cartesian_hit_bands_and_hover_strictly_gate_plot_bounds_with_zero_dead_gaps() {
        let layout = CartesianLayout::compute(600.0, 300.0, true, true);
        let count = 5;
        let xs: Vec<f64> = (0..count)
            .map(|i| layout.plot_x + (i as f64 / (count - 1) as f64) * layout.plot_w)
            .collect();

        let bands = compute_cartesian_hit_bands(&xs, layout.plot_x, layout.plot_w);
        assert_eq!(bands.len(), count);
        assert!((bands[0].0 - layout.plot_x).abs() < 1e-9);
        assert!((bands[count - 1].1 - (layout.plot_x + layout.plot_w)).abs() < 1e-9);
        for pair in bands.windows(2) {
            assert!(
                (pair[0].1 - pair[1].0).abs() < 1e-9,
                "expected zero gap between adjacent bands: {pair:?}"
            );
        }

        let mid_x = layout.plot_x + layout.plot_w * 0.5;
        let mid_y = layout.plot_y + layout.plot_h * 0.5;
        assert_eq!(
            resolve_cartesian_hover_index(layout.plot_x - 0.5, mid_y, &layout, &xs),
            None
        );
        assert_eq!(
            resolve_cartesian_hover_index(layout.plot_x + layout.plot_w + 0.5, mid_y, &layout, &xs),
            None
        );
        assert_eq!(
            resolve_cartesian_hover_index(mid_x, layout.plot_y - 0.5, &layout, &xs),
            None
        );
        assert_eq!(
            resolve_cartesian_hover_index(mid_x, layout.plot_y + layout.plot_h + 0.5, &layout, &xs),
            None
        );
        assert_eq!(
            resolve_cartesian_hover_index(f64::NAN, mid_y, &layout, &xs),
            None
        );

        let mut seen = vec![false; count];
        let mut prev_idx = 0usize;
        let steps = 100usize;
        for step in 0..=steps {
            let x = layout.plot_x + (step as f64 / steps as f64) * layout.plot_w;
            let idx = resolve_cartesian_hover_index(x, mid_y, &layout, &xs)
                .expect("expected active datum anywhere inside plot bounds");
            assert!(idx >= prev_idx, "expected non-decreasing index at x={x}");
            prev_idx = idx;
            seen[idx] = true;
        }
        assert!(seen.into_iter().all(|hit| hit));
    }

    #[test]
    fn visible_x_tick_indices_enforces_min_tick_gap() {
        let labels = [
            "Apr 01", "Apr 02", "Apr 03", "Apr 04", "Apr 05", "Apr 06", "Apr 07", "Apr 08",
            "Apr 09", "Apr 10", "Apr 11", "Apr 12", "Apr 13",
        ];
        let count = labels.len();

        let narrow_layout = CartesianLayout::compute(280.0, 220.0, true, false);
        let narrow_xs: Vec<f64> = (0..count)
            .map(|i| narrow_layout.plot_x + (i as f64 / (count - 1) as f64) * narrow_layout.plot_w)
            .collect();
        let narrow_visible = compute_visible_x_tick_indices(&narrow_xs, &labels, 32.0);
        assert_eq!(narrow_visible.first().copied(), Some(0));
        assert!(narrow_visible.len() < count);
        for pair in narrow_visible.windows(2) {
            let dx = (narrow_xs[pair[1]] - narrow_xs[pair[0]]).abs();
            assert!(
                dx >= 32.0,
                "expected visible ticks to respect min_tick_gap, got dx={dx}"
            );
        }

        let wide_layout = CartesianLayout::compute(1100.0, 220.0, true, false);
        let wide_xs: Vec<f64> = (0..count)
            .map(|i| wide_layout.plot_x + (i as f64 / (count - 1) as f64) * wide_layout.plot_w)
            .collect();
        let wide_visible = compute_visible_x_tick_indices(&wide_xs, &labels, 32.0);
        assert_eq!(wide_visible, (0..count).collect::<Vec<_>>());
        assert!(wide_visible.len() > narrow_visible.len());
    }

    #[test]
    fn tooltip_translation_flips_at_right_and_bottom_edges_and_clamps_to_plot() {
        let plot = (48.0, 12.0, 540.0, 256.0);
        let (tw, th, offset) = (150.0, 84.0, 12.0);

        let (tx, ty) = compute_tooltip_translation(120.0, 80.0, tw, th, plot, offset);
        assert_eq!((tx, ty), (132.0, 92.0));

        let (tx_right, ty_right) = compute_tooltip_translation(520.0, 80.0, tw, th, plot, offset);
        assert_eq!((tx_right, ty_right), (358.0, 92.0));

        let (tx_bottom, ty_bottom) =
            compute_tooltip_translation(120.0, 230.0, tw, th, plot, offset);
        assert_eq!((tx_bottom, ty_bottom), (132.0, 134.0));

        let (tx_corner, ty_corner) =
            compute_tooltip_translation(540.0, 240.0, tw, th, plot, offset);
        assert_eq!((tx_corner, ty_corner), (378.0, 144.0));

        let tiny_plot = (48.0, 12.0, 120.0, 60.0);
        let (tx_clamp, ty_clamp) =
            compute_tooltip_translation(90.0, 40.0, tw, th, tiny_plot, offset);
        assert_eq!(tx_clamp, tiny_plot.0);
        assert_eq!(ty_clamp, tiny_plot.1);
    }

    #[test]
    fn polar_hit_resolvers_match_pie_radar_and_radial_geometry() {
        let cx = 160.0;
        let cy = 130.0;

        // 1. Pie / donut hit resolver
        let pie_data = vec![
            ChartDatum::new("A").with_value("a", 25.0),
            ChartDatum::new("B").with_value("b", 25.0),
            ChartDatum::new("C").with_value("c", 25.0),
            ChartDatum::new("D").with_value("d", 25.0),
        ];
        let outer_r = 100.0;
        let inner_r = 45.0;
        let slices = compute_pie_slices(&pie_data, None, cx, cy, outer_r, inner_r);
        assert_eq!(slices.len(), 4);
        assert_eq!(
            resolve_pie_hit(cx, cy, cx, cy, inner_r, outer_r, &slices),
            None
        );
        assert_eq!(
            resolve_pie_hit(cx, cy - 30.0, cx, cy, inner_r, outer_r, &slices),
            None
        );
        assert_eq!(
            resolve_pie_hit(cx, cy - 120.0, cx, cy, inner_r, outer_r, &slices),
            None
        );
        for (expected_idx, deg) in [(0, 45.0), (1, 135.0), (2, 225.0), (3, 315.0)] {
            let (px, py) = polar_deg_to_cartesian(cx, cy, 72.5, deg);
            assert_eq!(
                resolve_pie_hit(px, py, cx, cy, inner_r, outer_r, &slices),
                Some(expected_idx)
            );
        }

        // 2. Radar spoke hit resolver
        let radar_r = 90.0;
        assert_eq!(
            resolve_radar_spoke_hit(cx, cy - 70.0, cx, cy, radar_r, 4),
            Some(0)
        );
        assert_eq!(
            resolve_radar_spoke_hit(cx + 70.0, cy, cx, cy, radar_r, 4),
            Some(1)
        );
        assert_eq!(
            resolve_radar_spoke_hit(cx, cy + 70.0, cx, cy, radar_r, 4),
            Some(2)
        );
        assert_eq!(
            resolve_radar_spoke_hit(cx - 70.0, cy, cx, cy, radar_r, 4),
            Some(3)
        );
        let (wx, wy) = polar_deg_to_cartesian(cx, cy, 60.0, 355.0);
        assert_eq!(resolve_radar_spoke_hit(wx, wy, cx, cy, radar_r, 4), Some(0));
        assert_eq!(
            resolve_radar_spoke_hit(cx, cy - 110.0, cx, cy, radar_r, 4),
            None
        );

        // 3. Radial ring hit resolver
        let radial_data = vec![
            ChartDatum::new("Outer").with_value("outer", 80.0),
            ChartDatum::new("Inner").with_value("inner", 60.0),
        ];
        let rings = compute_radial_bars(&radial_data, None, cx, cy, 100.0, 40.0, None, 0.0, 360.0);
        assert_eq!(rings.len(), 2);
        let sw = rings[0].stroke_width;
        assert_eq!(
            resolve_radial_ring_hit(cx, cy - rings[0].radius, cx, cy, &rings, sw),
            Some(0)
        );
        assert_eq!(
            resolve_radial_ring_hit(cx + rings[1].radius, cy, cx, cy, &rings, sw),
            Some(1)
        );
        assert_eq!(resolve_radial_ring_hit(cx, cy, cx, cy, &rings, sw), None);
        assert_eq!(
            resolve_radial_ring_hit(cx, cy - 150.0, cx, cy, &rings, sw),
            None
        );
    }

    #[test]
    fn chart_container_emits_cn_chart_and_tooltip_accounts_for_plot_offset() {
        let root_cls = chart_container_class(Some("tracking-wide"));
        let root_tokens: Vec<&str> = root_cls.split_whitespace().collect();
        assert!(root_tokens.contains(&"cn-chart"), "got: {root_cls}");
        assert!(root_tokens.contains(&"tracking-wide"), "got: {root_cls}");

        let plot = (48.0, 12.0, 540.0, 256.0);
        let (style_with_top_legend, cls) = compute_tooltip_style(
            true,
            120.0,
            80.0,
            20.0,
            25.0,
            (150.0, 84.0),
            plot,
            (600.0, 300.0),
            (0.0, 36.0),
        );
        assert!(
            style_with_top_legend.contains("translate(132.0px, 128.0px)"),
            "expected Y translation shifted by +36px top legend offset, got: {style_with_top_legend}"
        );
        assert!(cls.contains("z-30"), "got: {cls}");

        let (pct_style_with_offset, _) = compute_tooltip_style(
            false,
            0.0,
            0.0,
            50.0,
            50.0,
            (150.0, 84.0),
            plot,
            (600.0, 200.0),
            (0.0, 36.0),
        );
        assert!(
            pct_style_with_offset.contains("left: 300.0px; top: 136.0px;"),
            "expected percentage fallback shifted by plot_offset, got: {pct_style_with_offset}"
        );
    }
}
