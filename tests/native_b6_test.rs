#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use std::cmp::Ordering;

use blitz_dom::{Document, NodeId};
use blitz_test_harness::Harness;
use blitz_traits::events::{UiEvent, UiEventData};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus::{
    BarChart, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendContent,
    ChartTooltip, ChartTooltipContent, DataTable, DataTableAlign, DataTableColumn, LineChart,
    PieChart, RowIdFn, SHADCN_BASE_CSS,
};

const B6_TEST_UTILITY_CSS: &str = r#"
button { min-width: 24px; min-height: 24px; padding: 4px 10px; }
.flex { display: flex; }
.flex-col { flex-direction: column; }
.inline-flex { display: inline-flex; }
.grid { display: grid; }
.relative { position: relative; }
.absolute { position: absolute; }
.block { display: block; }
.w-full { width: 100%; }
.h-full { height: 100%; }
.aspect-video { aspect-ratio: 16 / 9; }
[data-slot="chart"] {
    position: relative;
    width: 600px;
    height: 360px;
    display: flex;
    flex-direction: column;
}
[data-slot="chart-bar"],
[data-slot="chart-line"],
[data-slot="chart-pie"] {
    position: relative;
    width: 100%;
    height: 300px;
}
[data-slot="chart"] svg {
    display: block;
    width: 100%;
    height: 100%;
}
[data-slot="checkbox"] {
    width: 20px;
    height: 20px;
    min-width: 20px;
    min-height: 20px;
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
}
"#;

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let mut opts = blitz_test_harness::HarnessOptions::default();
    opts.width = 1280;
    opts.height = 900;
    let mut doc = DioxusDocument::new(
        VirtualDom::new(app),
        blitz_dom::DocumentConfig {
            viewport: Some(blitz_traits::shell::Viewport::new(
                opts.width,
                opts.height,
                opts.scale,
                opts.color_scheme,
            )),
            base_url: opts.base_url,
            net_provider: opts.net_provider,
            ..Default::default()
        },
    );
    let native_doc = oxidase::dom::Document::from_base(doc.inner.clone());
    native_doc.attach_engine_bridges();
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let doc_for_vdom = native_doc;
    doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, move || {
        provide_context(doc_for_vdom);
    });
    doc.initial_build();
    let mut harness = Harness::wrap(doc);
    drain_polls(&mut harness);
    harness
}

fn drain_polls(harness: &mut Harness<DioxusDocument>) {
    for _ in 0..4 {
        if !harness.doc.poll(None) {
            break;
        }
    }
    let time = harness.time();
    let mut doc = harness.doc.inner_mut();
    let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(time.max(0.0)))
        .max(doc.frame_time());
    doc.resolve_frame(ts);
}

fn advance_frame(harness: &mut Harness<DioxusDocument>, dt_seconds: f64) {
    let native_doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let next_time = harness.time() + dt_seconds;
    native_doc.resolve(next_time);
    harness.tick(dt_seconds);
    oxidase::frame::tick(std::time::Duration::from_secs_f64(dt_seconds));
    harness.pump();
    drain_polls(harness);
}

fn click_node_id(harness: &mut Harness<DioxusDocument>, node_id: NodeId) {
    let (cx, cy) = {
        let doc = harness.doc.inner();
        let node = doc.get_node(node_id).expect("node exists");
        let rect = node.final_layout();
        let abs = node.absolute_position(0.0, 0.0);
        (abs.x + rect.size.width * 0.5, abs.y + rect.size.height * 0.5)
    };
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    drain_polls(harness);
    advance_frame(harness, 0.016);
}

fn click_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    click_node_id(harness, node_id);
}

fn assert_svg_uses_current_color_without_raw_var_fill(
    harness: &Harness<DioxusDocument>,
    scope_selector: &str,
) {
    let shape_selector = format!(
        "{scope_selector} svg rect, {scope_selector} svg path, {scope_selector} svg circle, {scope_selector} svg line, {scope_selector} svg text"
    );
    let doc = harness.doc.inner();
    let shape_ids = doc
        .query_selector_all(&shape_selector)
        .expect("valid SVG shape selector");
    assert!(
        !shape_ids.is_empty(),
        "expected rendered SVG shapes inside `{scope_selector}`"
    );

    let mut saw_current_color = false;
    for node_id in shape_ids {
        let node = doc.get_node(node_id).expect("SVG shape node");
        let elem = node.element_data().expect("SVG shape element");
        if let Some(fill) = elem.attr(blitz_dom::LocalName::from("fill")) {
            assert!(
                !fill.contains("var(--"),
                "expected zero raw CSS var(-- in SVG fill attribute, got `{fill}`"
            );
            if fill == "currentColor" {
                saw_current_color = true;
            }
        }
        if let Some(stroke) = elem.attr(blitz_dom::LocalName::from("stroke")) {
            assert!(
                !stroke.contains("var(--"),
                "expected zero raw CSS var(-- in SVG stroke attribute, got `{stroke}`"
            );
            if stroke == "currentColor" {
                saw_current_color = true;
            }
        }
    }
    assert!(
        saw_current_color,
        "expected SVG shapes inside `{scope_selector}` to use currentColor"
    );
}

// ---------------------------------------------------------------------------
// 1. BarChart + ChartContainer + ChartTooltip + ChartLegend
// ---------------------------------------------------------------------------

#[component]
fn B6BarChartApp() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data = vec![
        ChartDatum::new("January")
            .with_value("desktop", 1200.0)
            .with_value("mobile", 850.0),
        ChartDatum::new("February")
            .with_value("desktop", 1850.0)
            .with_value("mobile", 1120.0),
        ChartDatum::new("March")
            .with_value("desktop", 1540.0)
            .with_value("mobile", 980.0),
    ];

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B6_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px;",
            ChartContainer {
                id: "b6-bar",
                config: config,
                data: data.clone(),
                BarChart { data: data }
                ChartTooltip {
                    ChartTooltipContent {}
                }
                ChartLegend {
                    ChartLegendContent {}
                }
            }
        }
    }
}

#[test]
fn blitz_native_b6_chart_renders_theme_reactive_svg_and_interactive_tooltip() {
    let mut harness = mount_native(B6BarChartApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify data-slot="chart" container and mounted <svg> with positive Taffy layout bounds.
    let chart_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"chart\"][data-chart=\"chart-b6-bar\"]")
        .expect("valid selector")
        .expect("expected [data-slot=\"chart\"][data-chart=\"chart-b6-bar\"] to mount");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(chart_id).expect("chart container node");
        let elem = node.element_data().expect("chart container element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("data-slot")),
            Some("chart"),
            "expected data-slot=\"chart\" on ChartContainer"
        );
    }

    let svg_id = harness
        .doc
        .inner()
        .query_selector("[data-chart=\"chart-b6-bar\"] svg")
        .expect("valid selector")
        .expect("expected <svg> node inside BarChart");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(svg_id).expect("svg node");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on BarChart <svg>, got {:?}",
            layout.size
        );
    }

    // 2. Verify SVG shapes use currentColor and contain zero raw var(-- in fill/stroke.
    assert_svg_uses_current_color_without_raw_var_fill(&harness, "[data-chart=\"chart-b6-bar\"]");

    let bar_path_count = harness
        .doc
        .inner()
        .query_selector_all("[data-chart=\"chart-b6-bar\"] svg path")
        .expect("valid selector")
        .len();
    assert_eq!(
        bar_path_count, 6,
        "expected 3 months x 2 series = 6 bar <path> elements"
    );

    // 3. Verify ChartLegend mounts with configured series items.
    let legend_items = harness
        .doc
        .inner()
        .query_selector_all("[data-chart=\"chart-b6-bar\"] [data-slot=\"chart-legend-item\"]")
        .expect("valid selector");
    assert_eq!(
        legend_items.len(),
        2,
        "expected 2 legend items (desktop, mobile)"
    );

    // 4. Verify tooltip is inactive initially, then activates on clicking a hit-target <button>.
    assert!(
        harness
            .doc
            .inner()
            .query_selector("[data-slot=\"chart-tooltip\"]")
            .expect("valid selector")
            .is_none(),
        "expected ChartTooltip to be unmounted before interaction"
    );

    click_selector(
        &mut harness,
        "[data-chart=\"chart-b6-bar\"] button[data-slot=\"chart-hit-target\"][data-index=\"1\"]",
    );
    advance_frame(&mut harness, 0.05);

    let tooltip_content_id = harness
        .doc
        .inner()
        .query_selector("[data-slot=\"chart-tooltip\"] [data-slot=\"chart-tooltip-content\"]")
        .expect("valid selector")
        .expect("expected ChartTooltipContent to mount after clicking hit-target button");
    {
        let doc = harness.doc.inner();
        let tooltip_text = doc
            .get_node(tooltip_content_id)
            .expect("tooltip content node")
            .text_content();
        assert!(
            tooltip_text.contains("February"),
            "expected tooltip to show clicked datum label `February`, got `{tooltip_text}`"
        );
        assert!(
            tooltip_text.contains("1,850"),
            "expected tooltip to show formatted desktop value `1,850`, got `{tooltip_text}`"
        );
        assert!(
            tooltip_text.contains("1,120"),
            "expected tooltip to show formatted mobile value `1,120`, got `{tooltip_text}`"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. PieChart (Donut) + LineChart
// ---------------------------------------------------------------------------

#[component]
fn B6PieAndLineChartsApp() -> Element {
    let pie_config = ChartConfig::new()
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)");

    let pie_data = vec![
        ChartDatum::new("Chrome").with_value("chrome", 275.0),
        ChartDatum::new("Safari").with_value("safari", 200.0),
        ChartDatum::new("Firefox").with_value("firefox", 187.0),
    ];

    let line_config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let line_data = vec![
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
            .with_value("desktop", 273.0)
            .with_value("mobile", 190.0),
    ];

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B6_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 24px;",
            ChartContainer {
                id: "b6-pie",
                config: pie_config,
                data: pie_data.clone(),
                PieChart {
                    data: pie_data,
                    inner_radius: 40.0,
                }
            }
            ChartContainer {
                id: "b6-line",
                config: line_config,
                data: line_data.clone(),
                LineChart {
                    data: line_data,
                }
            }
        }
    }
}

#[test]
fn blitz_native_b6_pie_and_line_charts_mount_cleanly_in_blitz() {
    let mut harness = mount_native(B6PieAndLineChartsApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify donut PieChart mounts cleanly in Blitz usvg with positive layout bounds.
    let pie_svg_id = harness
        .doc
        .inner()
        .query_selector("[data-chart=\"chart-b6-pie\"] [data-slot=\"chart-pie\"] svg")
        .expect("valid selector")
        .expect("expected PieChart <svg> to mount");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(pie_svg_id).expect("pie svg node");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on PieChart <svg>, got {:?}",
            layout.size
        );
    }
    let pie_slice_count = harness
        .doc
        .inner()
        .query_selector_all("[data-chart=\"chart-b6-pie\"] svg path")
        .expect("valid selector")
        .len();
    assert_eq!(
        pie_slice_count, 3,
        "expected 3 donut arc <path> elements in PieChart"
    );
    assert_svg_uses_current_color_without_raw_var_fill(&harness, "[data-chart=\"chart-b6-pie\"]");

    // 2. Verify LineChart mounts cleanly in Blitz usvg with positive layout bounds.
    let line_svg_id = harness
        .doc
        .inner()
        .query_selector("[data-chart=\"chart-b6-line\"] [data-slot=\"chart-line\"] svg")
        .expect("valid selector")
        .expect("expected LineChart <svg> to mount");
    {
        let doc = harness.doc.inner();
        let node = doc.get_node(line_svg_id).expect("line svg node");
        let layout = node.final_layout();
        assert!(
            layout.size.width > 0.0 && layout.size.height > 0.0,
            "expected positive Taffy layout bounds on LineChart <svg>, got {:?}",
            layout.size
        );
    }
    let line_path_count = harness
        .doc
        .inner()
        .query_selector_all("[data-chart=\"chart-b6-line\"] svg path")
        .expect("valid selector")
        .len();
    assert_eq!(
        line_path_count, 2,
        "expected 2 series <path> curves in LineChart"
    );
    assert_svg_uses_current_color_without_raw_var_fill(&harness, "[data-chart=\"chart-b6-line\"]");
}

// ---------------------------------------------------------------------------
// 3. DataTable
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct PaymentRow {
    id: &'static str,
    email: &'static str,
    status: &'static str,
    amount_cents: u32,
}

fn payment_row_id(row: &PaymentRow) -> String {
    row.id.to_string()
}

fn payment_row_email(row: &PaymentRow) -> String {
    row.email.to_string()
}

fn payment_row_status(row: &PaymentRow) -> String {
    row.status.to_string()
}

fn payment_row_amount(row: &PaymentRow) -> String {
    format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100)
}

fn compare_payment_amount(a: &PaymentRow, b: &PaymentRow) -> Ordering {
    a.amount_cents.cmp(&b.amount_cents)
}

#[component]
fn B6DataTableApp() -> Element {
    let payments = vec![
        PaymentRow {
            id: "pay-1",
            email: "ken99@example.com",
            status: "success",
            amount_cents: 31600,
        },
        PaymentRow {
            id: "pay-2",
            email: "abe45@example.com",
            status: "success",
            amount_cents: 24200,
        },
        PaymentRow {
            id: "pay-3",
            email: "monserrat44@example.com",
            status: "processing",
            amount_cents: 83700,
        },
        PaymentRow {
            id: "pay-4",
            email: "silas22@example.com",
            status: "failed",
            amount_cents: 72100,
        },
        PaymentRow {
            id: "pay-5",
            email: "carmella@example.com",
            status: "pending",
            amount_cents: 12500,
        },
    ];

    let columns = vec![
        DataTableColumn::new("status", "Status", payment_row_status),
        DataTableColumn::new("email", "Email", payment_row_email).with_sortable(true),
        DataTableColumn::new("amount", "Amount", payment_row_amount)
            .with_sortable(true)
            .with_align(DataTableAlign::Right)
            .with_comparator(compare_payment_amount),
    ];

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B6_TEST_UTILITY_CSS} }
        div {
            style: "padding: 24px; width: 760px;",
            DataTable::<PaymentRow> {
                data: payments,
                columns: columns,
                row_id: RowIdFn(payment_row_id),
                page_size: 2,
                enable_row_selection: true,
                enable_pagination: true,
                enable_column_visibility: true,
            }
        }
    }
}

#[test]
fn blitz_native_b6_data_table_sort_select_and_paginate() {
    let mut harness = mount_native(B6DataTableApp);
    advance_frame(&mut harness, 0.016);

    // 1. Verify initial page renders 2 data rows and Page 1 of 3.
    let initial_rows = harness
        .doc
        .inner()
        .query_selector_all("[data-slot=\"table-body\"] [data-slot=\"table-row\"]")
        .expect("valid selector");
    assert_eq!(
        initial_rows.len(),
        2,
        "expected initial page_size=2 to render 2 data rows"
    );

    assert_eq!(
        harness
            .text_content("[data-slot=\"data-table-page-indicator\"]")
            .trim(),
        "Page 1 of 3",
        "expected initial page indicator `Page 1 of 3`"
    );
    assert_eq!(
        harness
            .text_content("[data-slot=\"data-table-selection-summary\"]")
            .trim(),
        "0 of 5 row(s) selected.",
        "expected initial selection summary `0 of 5 row(s) selected.`"
    );

    // 2. Clicking sortable column header cycles th[aria-sort]: none -> ascending -> descending.
    let sort_btn_selector = "[data-slot=\"data-table-column-header\"] button[data-sort]";
    let sort_th_selector = "[data-slot=\"table-head\"][aria-sort]";
    {
        let th_id = harness
            .doc
            .inner()
            .query_selector(sort_th_selector)
            .expect("valid selector")
            .expect("sortable table header cell must exist");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(th_id)
            .expect("sort header node")
            .element_data()
            .expect("sort header element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-sort")),
            Some("none"),
            "expected initial sortable header aria-sort=\"none\""
        );
    }

    click_selector(&mut harness, sort_btn_selector);
    advance_frame(&mut harness, 0.05);
    {
        let th_id = harness
            .doc
            .inner()
            .query_selector(sort_th_selector)
            .expect("valid selector")
            .expect("sortable table header cell must exist after first click");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(th_id)
            .expect("sort header node")
            .element_data()
            .expect("sort header element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-sort")),
            Some("ascending"),
            "expected first sort click to set aria-sort=\"ascending\""
        );
    }

    click_selector(&mut harness, sort_btn_selector);
    advance_frame(&mut harness, 0.05);
    {
        let th_id = harness
            .doc
            .inner()
            .query_selector(sort_th_selector)
            .expect("valid selector")
            .expect("sortable table header cell must exist after second click");
        let doc = harness.doc.inner();
        let elem = doc
            .get_node(th_id)
            .expect("sort header node")
            .element_data()
            .expect("sort header element");
        assert_eq!(
            elem.attr(blitz_dom::LocalName::from("aria-sort")),
            Some("descending"),
            "expected second sort click to set aria-sort=\"descending\""
        );
    }

    // 3. Clicking a row checkbox updates selected count in selection summary.
    click_selector(
        &mut harness,
        "[data-slot=\"table-body\"] [data-slot=\"checkbox\"]",
    );
    advance_frame(&mut harness, 0.05);

    assert_eq!(
        harness
            .text_content("[data-slot=\"data-table-selection-summary\"]")
            .trim(),
        "1 of 5 row(s) selected.",
        "expected clicking first row checkbox to update selected count to 1 of 5"
    );

    // 4. Clicking Next advances pagination to Page 2 of 3.
    let next_btn_id = {
        let doc = harness.doc.inner();
        let buttons = doc
            .query_selector_all("[data-slot=\"data-table-pagination\"] button")
            .expect("valid pagination button selector");
        buttons
            .into_iter()
            .find(|&id| {
                doc.get_node(id)
                    .is_some_and(|n| n.text_content().contains("Next"))
            })
            .expect("expected Next button in DataTablePagination")
    };
    click_node_id(&mut harness, next_btn_id);
    advance_frame(&mut harness, 0.05);

    assert_eq!(
        harness
            .text_content("[data-slot=\"data-table-page-indicator\"]")
            .trim(),
        "Page 2 of 3",
        "expected clicking Next to advance to Page 2 of 3"
    );
    let page2_rows = harness
        .doc
        .inner()
        .query_selector_all("[data-slot=\"table-body\"] [data-slot=\"table-row\"]")
        .expect("valid selector");
    assert_eq!(
        page2_rows.len(),
        2,
        "expected page 2 to render 2 data rows"
    );
}
