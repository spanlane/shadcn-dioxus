#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use std::cmp::Ordering;

use blitz_dom::{Document, NodeId};
use blitz_test_harness::Harness;
use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
use dioxus::prelude::keyboard_types::{Code, Key, Location, Modifiers};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus::{
    AreaChart, BarChart, Card, CardContent, ChartConfig, ChartContainer, ChartDatum, ChartLegend,
    ChartLegendContent, ChartTooltip, ChartTooltipContent, DataTable, DataTableAlign,
    DataTableColumn, LineChart, PieChart, RowIdFn, SHADCN_BASE_CSS,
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
.z-50 { z-index: 50; }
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
[data-slot="chart-area"],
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
[data-slot="input"] {
    width: 240px;
    height: 32px;
    display: inline-block;
}
[data-slot="dropdown-menu-checkbox-item"] {
    min-width: 120px;
    min-height: 28px;
    display: flex;
    align-items: center;
}
"#;

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let opts = blitz_test_harness::HarnessOptions {
        width: 1280,
        height: 900,
        ..Default::default()
    };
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
        if let Some(br) = doc.bounding_client_rect(node_id) {
            (
                (br.x + br.width * 0.5) as f32,
                (br.y + br.height * 0.5) as f32,
            )
        } else {
            let node = doc.get_node(node_id).expect("node exists");
            let rect = node.final_layout();
            let abs = node.absolute_position(0.0, 0.0);
            (abs.x + rect.size.width * 0.5, abs.y + rect.size.height * 0.5)
        }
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

fn focus_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    harness.doc.inner_mut().set_focus_to(node_id);
    advance_frame(harness, 0.016);
}

fn type_ascii_into_focused(harness: &mut Harness<DioxusDocument>, text: &str) {
    for ch in text.chars() {
        let s = ch.to_string();
        let down = BlitzKeyEvent {
            key: Key::Character(s.clone()),
            code: Code::Unidentified,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Pressed,
            text: Some(s.into()),
        };
        let up = BlitzKeyEvent {
            key: Key::Character(ch.to_string()),
            code: Code::Unidentified,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(UiEventData::KeyDown(down)));
        harness.dispatch(UiEvent::untimed(UiEventData::KeyUp(up)));
    }
    drain_polls(harness);
    advance_frame(harness, 0.032);
}

fn clear_focused_input(harness: &mut Harness<DioxusDocument>) {
    #[cfg(target_os = "macos")]
    let action_mod = Modifiers::META;
    #[cfg(not(target_os = "macos"))]
    let action_mod = Modifiers::CONTROL;

    for (ch, code) in [("a", Code::KeyA), ("x", Code::KeyX)] {
        harness.dispatch(UiEvent::untimed(UiEventData::KeyDown(BlitzKeyEvent {
            key: Key::Character(ch.to_string()),
            code,
            modifiers: action_mod,
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Pressed,
            text: None,
        })));
        harness.dispatch(UiEvent::untimed(UiEventData::KeyUp(BlitzKeyEvent {
            key: Key::Character(ch.to_string()),
            code,
            modifiers: action_mod,
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        })));
    }
    drain_polls(harness);
    advance_frame(harness, 0.032);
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

    // 4. Verify tooltip anchor is persistently mounted (hidden) and content is unmounted initially,
    //    then activates on clicking a hit-target <button>.
    {
        let doc = harness.doc.inner();
        let tooltip_anchor_id = doc
            .query_selector("[data-slot=\"chart-tooltip\"]")
            .expect("valid selector")
            .expect("expected persistent ChartTooltip anchor to be mounted before interaction");
        let style_attr = doc
            .get_node(tooltip_anchor_id)
            .unwrap()
            .element_data()
            .unwrap()
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or("");
        assert!(
            style_attr.contains("visibility: hidden;"),
            "expected persistent ChartTooltip anchor to be hidden before interaction, got `{style_attr}`"
        );
        assert!(
            doc.query_selector("[data-slot=\"chart-tooltip-content\"]")
                .expect("valid selector")
                .is_none(),
            "expected ChartTooltipContent to be unmounted before interaction"
        );
    }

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
                filter_column: "email",
                filter_placeholder: "Filter emails...",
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

    let body_row_texts = |h: &Harness<DioxusDocument>| -> Vec<String> {
        let doc = h.doc.inner();
        doc.query_selector_all("[data-slot=\"table-body\"] [data-slot=\"table-row\"]")
            .expect("valid row selector")
            .into_iter()
            .map(|id| doc.get_node(id).expect("row").text_content())
            .collect()
    };

    // 2. Verify ratified `omit_unsorted` policy on `<th scope="col">` and `data-sort` on `<button>`:
    //    email is the first sortable column (3rd <th>: [checkbox, status, email, amount]).
    let sort_btn_selector = "[data-slot=\"data-table-column-header\"] button[data-sort]";
    let assert_email_sort_state =
        |h: &Harness<DioxusDocument>, expected_aria: Option<&str>, expected_data: &str| {
            let doc = h.doc.inner();
            let ths = doc
                .query_selector_all("[data-slot=\"table-head\"]")
                .expect("valid th selector");
            let email_th = doc
                .get_node(ths[2])
                .expect("email th")
                .element_data()
                .expect("email th element");
            assert_eq!(
                email_th.attr(blitz_dom::LocalName::from("scope")),
                Some("col"),
                "expected scope=\"col\" on sortable <th>"
            );
            assert_eq!(
                email_th.attr(blitz_dom::LocalName::from("aria-sort")),
                expected_aria,
                "expected <th> aria-sort == {expected_aria:?}"
            );
            let btn_id = doc
                .query_selector(sort_btn_selector)
                .expect("valid btn selector")
                .expect("sortable button must exist");
            let btn = doc
                .get_node(btn_id)
                .expect("sort button")
                .element_data()
                .expect("sort button element");
            assert_eq!(
                btn.attr(blitz_dom::LocalName::from("data-sort")),
                Some(expected_data),
                "expected <button> data-sort == {expected_data:?}"
            );
            assert_eq!(
                btn.attr(blitz_dom::LocalName::from("aria-sort")),
                None,
                "<button> must NEVER carry aria-sort (Defect D5)"
            );
        };

    // Initial unsorted state: aria-sort omitted (None), data-sort="none", original order.
    assert_email_sort_state(&harness, None, "none");
    let orig_rows = body_row_texts(&harness);
    assert!(orig_rows[0].contains("ken99@example.com"));
    assert!(orig_rows[1].contains("abe45@example.com"));

    // 1st click -> ascending (abe45, carmella).
    click_selector(&mut harness, sort_btn_selector);
    advance_frame(&mut harness, 0.05);
    assert_email_sort_state(&harness, Some("ascending"), "ascending");
    let asc_rows = body_row_texts(&harness);
    assert!(
        asc_rows[0].contains("abe45@example.com") && asc_rows[1].contains("carmella@example.com"),
        "expected ascending order (abe45, carmella), got {asc_rows:?}"
    );

    // 2nd click -> descending (silas22, monserrat44).
    click_selector(&mut harness, sort_btn_selector);
    advance_frame(&mut harness, 0.05);
    assert_email_sort_state(&harness, Some("descending"), "descending");
    let desc_rows = body_row_texts(&harness);
    assert!(
        desc_rows[0].contains("silas22@example.com")
            && desc_rows[1].contains("monserrat44@example.com"),
        "expected descending order (silas22, monserrat44), got {desc_rows:?}"
    );

    // 3rd click -> unsorted (aria-sort omitted, data-sort="none", original order restored).
    click_selector(&mut harness, sort_btn_selector);
    advance_frame(&mut harness, 0.05);
    assert_email_sort_state(&harness, None, "none");
    let restored_rows = body_row_texts(&harness);
    assert!(
        restored_rows[0].contains("ken99@example.com")
            && restored_rows[1].contains("abe45@example.com"),
        "expected original order restored on 3rd click, got {restored_rows:?}"
    );

    // 3. Verify unselected <tr> omits `data-state`, and clicking a row checkbox sets `data-state="selected"`.
    {
        let doc = harness.doc.inner();
        let rows = doc
            .query_selector_all("[data-slot=\"table-body\"] [data-slot=\"table-row\"]")
            .expect("valid row selector");
        for row_id in rows {
            let row_el = doc
                .get_node(row_id)
                .expect("row")
                .element_data()
                .expect("row element");
            assert_eq!(
                row_el.attr(blitz_dom::LocalName::from("data-state")),
                None,
                "unselected <tr> must omit data-state (Defect D4)"
            );
        }
    }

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
    {
        let doc = harness.doc.inner();
        let rows = doc
            .query_selector_all("[data-slot=\"table-body\"] [data-slot=\"table-row\"]")
            .expect("valid row selector");
        let first_state = doc
            .get_node(rows[0])
            .expect("row 0")
            .element_data()
            .expect("row 0 el")
            .attr(blitz_dom::LocalName::from("data-state"));
        let second_state = doc
            .get_node(rows[1])
            .expect("row 1")
            .element_data()
            .expect("row 1 el")
            .attr(blitz_dom::LocalName::from("data-state"));
        assert_eq!(first_state, Some("selected"), "selected <tr> must emit data-state=\"selected\"");
        assert_eq!(second_state, None, "second unselected <tr> must omit data-state");
    }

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

    // 5. Filtering via toolbar <input> (matching single row, then empty-match disabling header select-all).
    focus_selector(&mut harness, "[data-slot=\"data-table-toolbar\"] input");
    type_ascii_into_focused(&mut harness, "monserrat");
    let matched_rows = body_row_texts(&harness);
    assert_eq!(matched_rows.len(), 1, "expected 1 matching row for `monserrat`");
    assert!(matched_rows[0].contains("monserrat44@example.com"));
    assert_eq!(
        harness
            .text_content("[data-slot=\"data-table-page-indicator\"]")
            .trim(),
        "Page 1 of 1",
        "filtering must auto-reset pagination to Page 1 of 1"
    );

    // Append non-matching suffix -> empty state + disabled header select-all checkbox (Defect D4).
    type_ascii_into_focused(&mut harness, "zzz");
    let empty_rows = body_row_texts(&harness);
    assert_eq!(empty_rows.len(), 1);
    assert!(
        empty_rows[0].contains("No results."),
        "expected empty message row, got {empty_rows:?}"
    );
    {
        let doc = harness.doc.inner();
        let header_cb_id = doc
            .query_selector("[data-slot=\"table-header\"] [data-slot=\"checkbox\"]")
            .expect("valid header cb selector")
            .expect("header select-all checkbox must exist");
        let header_cb = doc
            .get_node(header_cb_id)
            .expect("header cb")
            .element_data()
            .expect("header cb el");
        assert!(
            header_cb.attr(blitz_dom::LocalName::from("disabled")).is_some()
                || header_cb.attr(blitz_dom::LocalName::from("data-disabled")).is_some(),
            "empty filtered page must disable header select-all checkbox (Defect D4)"
        );
    }

    // Clear filter to restore all 5 rows before verifying column visibility toggling.
    clear_focused_input(&mut harness);
    assert_eq!(
        harness
            .text_content("[data-slot=\"data-table-page-indicator\"]")
            .trim(),
        "Page 1 of 3",
        "clearing filter must restore 3 pages"
    );

    // 6. Column visibility toggle via toolbar DropdownMenu hides a column header.
    let initial_th_count = harness
        .doc
        .inner()
        .query_selector_all("[data-slot=\"table-head\"]")
        .expect("valid th selector")
        .len();
    assert_eq!(initial_th_count, 4, "expected 4 headers (checkbox + 3 columns)");

    click_selector(
        &mut harness,
        "[data-slot=\"data-table-toolbar\"] [data-slot=\"dropdown-menu-trigger\"]",
    );
    advance_frame(&mut harness, 0.05);
    click_selector(&mut harness, "[data-slot=\"dropdown-menu-checkbox-item\"]");
    advance_frame(&mut harness, 0.05);

    let after_hide_th_count = harness
        .doc
        .inner()
        .query_selector_all("[data-slot=\"table-head\"]")
        .expect("valid th selector")
        .len();
    assert_eq!(
        after_hide_th_count, 3,
        "toggling a column visibility item must hide that column (4 -> 3 headers)"
    );
}

// ---------------------------------------------------------------------------
// 4. Wave 2 Blitz Proof: AreaChart oklch <linearGradient> + .dark toggle
//    (Defect #10)
// ---------------------------------------------------------------------------

type GradientStopEntry = (String, Vec<(u8, u8, u8)>);

fn collect_linear_gradient_stop_rgbs(group: &usvg::Group) -> Vec<GradientStopEntry> {
    let mut out = Vec::new();
    for child in group.children() {
        match child {
            usvg::Node::Group(sub) => out.extend(collect_linear_gradient_stop_rgbs(sub)),
            usvg::Node::Path(path) => {
                if let Some(fill) = path.fill()
                    && let usvg::Paint::LinearGradient(grad) = fill.paint()
                {
                    let stops = grad
                        .stops()
                        .iter()
                        .map(|s| (s.color().red, s.color().green, s.color().blue))
                        .collect();
                    out.push((grad.id().to_owned(), stops));
                }
            }
            _ => {}
        }
    }
    out
}

#[component]
fn B6AreaChartDarkToggleApp() -> Element {
    let mut dark = use_signal(|| false);

    let config = ChartConfig::new()
        .with_theme_series(
            "desktop",
            "Desktop",
            "oklch(0.646 0.222 41.116)",
            "oklch(0.488 0.243 264.376)",
        )
        .with_theme_series(
            "mobile",
            "Mobile",
            "oklch(0.6 0.118 184.704)",
            "oklch(0.696 0.17 162.48)",
        );

    let data = vec![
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

    let wrapper_class = if dark() { "dark" } else { "" };

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B6_TEST_UTILITY_CSS} }
        div {
            class: "{wrapper_class}",
            style: "padding: 24px;",
            button {
                r#type: "button",
                "data-slot": "toggle-dark",
                onclick: move |_| dark.set(!dark()),
                "Toggle dark"
            }
            ChartContainer {
                id: "b6-area-grad",
                config: config,
                data: data.clone(),
                AreaChart {
                    data: data,
                    gradient: true,
                    stacked: true,
                }
            }
        }
    }
}

#[test]
fn blitz_native_b6_area_chart_oklch_linear_gradient_rebuilds_on_dark_toggle() {
    let mut harness = mount_native(B6AreaChartDarkToggleApp);
    advance_frame(&mut harness, 0.016);

    let all_svgs_selector = "[data-chart=\"chart-b6-area-grad\"] [data-slot=\"chart-area\"] svg";
    let marks_svg_selector =
        "[data-chart=\"chart-b6-area-grad\"] [data-slot=\"chart-area\"] svg[data-chart-marks-svg]";

    // 1. Initial light render: positive layout bounds on both <svg> layers + non-black warm orange-red oklch sRGB stops.
    let light_desktop_stops = {
        let doc = harness.doc.inner();
        let svg_ids = doc
            .query_selector_all(all_svgs_selector)
            .expect("valid selector");
        assert_eq!(
            svg_ids.len(),
            2,
            "expected static base <svg> and overlaid marks <svg> on AreaChart"
        );
        for id in svg_ids {
            let layout = doc.get_node(id).expect("area svg node").final_layout();
            assert!(
                layout.size.width > 0.0 && layout.size.height > 0.0,
                "expected positive Taffy layout bounds on AreaChart <svg> layer, got {:?}",
                layout.size
            );
        }
        let svg_id = doc
            .query_selector(marks_svg_selector)
            .expect("valid selector")
            .expect("expected AreaChart marks <svg> to mount");
        let node = doc.get_node(svg_id).expect("area marks svg node");
        let elem = node.element_data().expect("area marks svg element");
        let tree = elem
            .svg_data()
            .expect("expected parsed usvg::Tree on AreaChart <svg>");
        let grads = collect_linear_gradient_stop_rgbs(tree.root());
        assert!(
            !grads.is_empty(),
            "expected at least one usvg::Paint::LinearGradient in AreaChart, svg_source={}",
            node.svg_source()
        );
        let (_, stops) = grads
            .iter()
            .find(|(id, _)| id.contains("desktop"))
            .unwrap_or_else(|| {
                panic!(
                    "expected desktop LinearGradient in AreaChart, found: {:?}",
                    grads
                )
            });
        assert!(
            !stops.is_empty(),
            "expected non-empty stops on desktop LinearGradient"
        );
        let (r, g, b) = stops[0];
        assert_ne!(
            (r, g, b),
            (0, 0, 0),
            "expected non-black light oklch stop color, got ({r}, {g}, {b})"
        );
        // oklch(0.646 0.222 41.116) -> warm orange-red (high R, medium G, low B).
        assert!(
            r > 200 && g > 50 && g < 160 && b < 80,
            "expected light oklch(0.646 0.222 41.116) warm orange-red sRGB stop, got ({r}, {g}, {b})"
        );
        stops.clone()
    };

    // 2. Click [data-slot="toggle-dark"] to add `.dark` on ancestor wrapper without mutating SVG attrs.
    click_selector(&mut harness, "[data-slot=\"toggle-dark\"]");
    advance_frame(&mut harness, 0.05);

    // 3. Re-read svg_data() usvg::Tree and verify LinearGradient stop RGB dynamically rebuilt to dark oklch.
    {
        let doc = harness.doc.inner();
        let svg_id = doc
            .query_selector(marks_svg_selector)
            .expect("valid selector")
            .expect("expected AreaChart marks <svg> after .dark toggle");
        let node = doc.get_node(svg_id).expect("area svg node");
        let elem = node.element_data().expect("area svg element");
        let tree = elem
            .svg_data()
            .expect("expected rebuilt usvg::Tree after .dark toggle");
        let grads = collect_linear_gradient_stop_rgbs(tree.root());
        let (_, dark_stops) = grads
            .iter()
            .find(|(id, _)| id.contains("desktop"))
            .unwrap_or_else(|| {
                panic!(
                    "expected desktop LinearGradient after .dark toggle, found: {:?}",
                    grads
                )
            });
        let (r, g, b) = dark_stops[0];
        assert_ne!(
            (r, g, b),
            (0, 0, 0),
            "expected non-black dark oklch stop color, got ({r}, {g}, {b})"
        );
        assert_ne!(
            dark_stops, &light_desktop_stops,
            "expected LinearGradient stop RGB to change dynamically on .dark ancestor toggle"
        );
        // oklch(0.488 0.243 264.376) -> vivid blue-indigo (low R, medium G, high B).
        assert!(
            b > 200 && r < 100 && b > r + 140,
            "expected dark oklch(0.488 0.243 264.376) blue-indigo sRGB stop, got ({r}, {g}, {b})"
        );
    }
}

// ---------------------------------------------------------------------------
// 5. Wave 2 Blitz Proof: ChartLegendContent click-pin survives leave (Defect #6)
// ---------------------------------------------------------------------------

#[test]
fn blitz_native_b6_chart_legend_click_pin_survives_pointer_leave_defect_6() {
    let mut harness = mount_native(B6BarChartApp);
    advance_frame(&mut harness, 0.016);

    let desktop_sel = "[data-chart=\"chart-b6-bar\"] button[data-slot=\"chart-legend-item\"][data-series=\"desktop\"]";
    let mobile_sel = "[data-chart=\"chart-b6-bar\"] button[data-slot=\"chart-legend-item\"][data-series=\"mobile\"]";

    // Initially unpinned.
    {
        let doc = harness.doc.inner();
        let desktop_id = doc
            .query_selector(desktop_sel)
            .expect("valid selector")
            .expect("desktop legend item");
        let elem = doc.get_node(desktop_id).unwrap().element_data().unwrap();
        assert_eq!(elem.attr(blitz_dom::LocalName::from("data-pinned")), Some("false"));
        assert_eq!(elem.attr(blitz_dom::LocalName::from("aria-pressed")), Some("false"));
    }

    // Click desktop legend item to pin it.
    click_selector(&mut harness, desktop_sel);
    advance_frame(&mut harness, 0.05);

    {
        let doc = harness.doc.inner();
        let desktop_id = doc.query_selector(desktop_sel).unwrap().unwrap();
        let desktop_elem = doc.get_node(desktop_id).unwrap().element_data().unwrap();
        assert_eq!(
            desktop_elem.attr(blitz_dom::LocalName::from("data-pinned")),
            Some("true"),
            "expected desktop legend item to be pinned after click"
        );
        assert_eq!(
            desktop_elem.attr(blitz_dom::LocalName::from("aria-pressed")),
            Some("true")
        );

        let mobile_id = doc.query_selector(mobile_sel).unwrap().unwrap();
        let mobile_elem = doc.get_node(mobile_id).unwrap().element_data().unwrap();
        assert_eq!(
            mobile_elem.attr(blitz_dom::LocalName::from("data-pinned")),
            Some("false")
        );
        let mobile_cls = mobile_elem
            .attr(blitz_dom::LocalName::from("class"))
            .unwrap_or("");
        assert!(
            mobile_cls.contains("opacity-40"),
            "expected non-pinned sibling legend item to dim, got class `{mobile_cls}`"
        );
    }

    // Move pointer away to trigger mouseleave on the legend item.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(
        blitz_test_harness::mouse_pointer_event(4.0, 4.0),
    )));
    drain_polls(&mut harness);
    advance_frame(&mut harness, 0.05);

    // Pin must survive pointer leave.
    {
        let doc = harness.doc.inner();
        let desktop_id = doc.query_selector(desktop_sel).unwrap().unwrap();
        let desktop_elem = doc.get_node(desktop_id).unwrap().element_data().unwrap();
        assert_eq!(
            desktop_elem.attr(blitz_dom::LocalName::from("data-pinned")),
            Some("true"),
            "expected click-pinned series to survive pointer leave (Defect #6)"
        );
        assert_eq!(
            desktop_elem.attr(blitz_dom::LocalName::from("aria-pressed")),
            Some("true")
        );

        let mobile_id = doc.query_selector(mobile_sel).unwrap().unwrap();
        let mobile_cls = doc
            .get_node(mobile_id)
            .unwrap()
            .element_data()
            .unwrap()
            .attr(blitz_dom::LocalName::from("class"))
            .unwrap_or("");
        assert!(
            mobile_cls.contains("opacity-40"),
            "expected sibling legend item to remain dimmed after pointer leave, got `{mobile_cls}`"
        );
    }

    // Second click unpins desktop.
    click_selector(&mut harness, desktop_sel);
    advance_frame(&mut harness, 0.05);

    {
        let doc = harness.doc.inner();
        let desktop_id = doc.query_selector(desktop_sel).unwrap().unwrap();
        let desktop_elem = doc.get_node(desktop_id).unwrap().element_data().unwrap();
        assert_eq!(
            desktop_elem.attr(blitz_dom::LocalName::from("data-pinned")),
            Some("false"),
            "expected second click to unpin desktop legend item"
        );
        assert_eq!(
            desktop_elem.attr(blitz_dom::LocalName::from("aria-pressed")),
            Some("false")
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Wave 2 Blitz Proof: RTL BarChart (`dir="rtl"` matching drawer/rtl.rs)
// ---------------------------------------------------------------------------

#[component]
fn B6RtlBarChartApp() -> Element {
    let config = ChartConfig::new().with_series("goal", "Goal", "var(--chart-2)");
    let goal_values = [400.0, 300.0, 200.0, 310.0, 220.0, 278.0, 189.0];
    let mut data: Vec<ChartDatum> = goal_values
        .into_iter()
        .enumerate()
        .map(|(i, v)| ChartDatum::new(format!("يوم {}", i + 1)).with_value("goal", v))
        .collect();
    data.reverse();

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {B6_TEST_UTILITY_CSS} }
        div {
            "dir": "rtl",
            "data-lang": "ar",
            style: "padding: 24px;",
            ChartContainer {
                id: "b6-rtl-bar",
                config: config,
                data: data.clone(),
                BarChart {
                    data: data,
                    bar_radius: 0.0,
                    show_grid: false,
                    show_x_axis: true,
                    show_y_axis: false,
                }
            }
        }
    }
}

#[test]
fn blitz_native_b6_rtl_bar_chart_mounts_cleanly_in_blitz() {
    let mut harness = mount_native(B6RtlBarChartApp);
    advance_frame(&mut harness, 0.016);

    {
        let doc = harness.doc.inner();
        let svg_ids = doc
            .query_selector_all(
                "[dir=\"rtl\"] [data-chart=\"chart-b6-rtl-bar\"] [data-slot=\"chart-bar\"] svg",
            )
            .expect("valid selector");
        assert_eq!(
            svg_ids.len(),
            2,
            "expected static base <svg> and overlaid marks <svg> on RTL BarChart"
        );
        for id in svg_ids {
            let layout = doc.get_node(id).expect("rtl bar svg node").final_layout();
            assert!(
                layout.size.width > 0.0 && layout.size.height > 0.0,
                "expected positive Taffy layout bounds on RTL BarChart <svg> layer, got {:?}",
                layout.size
            );
        }
        let svg_id = doc
            .query_selector(
                "[dir=\"rtl\"] [data-chart=\"chart-b6-rtl-bar\"] [data-slot=\"chart-bar\"] svg[data-chart-marks-svg]",
            )
            .expect("valid selector")
            .expect("expected RTL BarChart marks <svg> to mount inside dir=\"rtl\" container");
        let node = doc.get_node(svg_id).expect("rtl bar marks svg node");
        let elem = node.element_data().expect("rtl bar marks svg element");
        let tree = elem
            .svg_data()
            .expect("expected valid parsed usvg::Tree on RTL BarChart marks <svg>");
        assert!(
            tree.root().has_children(),
            "expected non-empty usvg::Tree on RTL BarChart marks <svg>"
        );
    }

    let bar_path_count = harness
        .doc
        .inner()
        .query_selector_all("[data-chart=\"chart-b6-rtl-bar\"] svg path")
        .expect("valid selector")
        .len();
    assert_eq!(
        bar_path_count, 7,
        "expected 7 bar <path> elements in RTL BarChart"
    );
    assert_svg_uses_current_color_without_raw_var_fill(&harness, "[data-chart=\"chart-b6-rtl-bar\"]");
}

// ---------------------------------------------------------------------------
// 7. R2-S4 Blitz Proof: BarChart TooltipAnchor Pointer Y Move & Transition
// ---------------------------------------------------------------------------

fn parse_translate_xy(style: &str) -> Option<(f32, f32)> {
    let start = style.find("translate(")? + "translate(".len();
    let rest = &style[start..];
    let end = rest.find(')')?;
    let mut parts = rest[..end].split(',');
    let x = parts.next()?.trim().strip_suffix("px")?.parse::<f32>().ok()?;
    let y = parts.next()?.trim().strip_suffix("px")?.parse::<f32>().ok()?;
    Some((x, y))
}

#[test]
fn blitz_native_b6_bar_chart_tooltip_anchor_pointer_y_move_transitions_smoothly() {
    let mut harness = mount_native(B6BarChartApp);
    advance_frame(&mut harness, 0.016);

    let hit_target_sel =
        "[data-chart=\"chart-b6-bar\"] button[data-slot=\"chart-hit-target\"][data-index=\"1\"]";
    let (cx, top_y, bottom_y) = {
        let doc = harness.doc.inner();
        let target_id = doc
            .query_selector(hit_target_sel)
            .expect("valid selector")
            .expect("expected bar hit-target button");
        let br = doc
            .bounding_client_rect(target_id)
            .expect("hit target bounding_client_rect");
        (
            (br.x + br.width * 0.5) as f32,
            (br.y + br.height * 0.2) as f32,
            (br.y + br.height * 0.75) as f32,
        )
    };

    // Idle state: persistent TooltipAnchor is mounted at (0px, 0px) with visibility: hidden,
    // and highlight band is unmounted before hover.
    let idle_anchor_node_id = {
        let doc = harness.doc.inner();
        let anchor_id = doc
            .query_selector("[data-chart=\"chart-b6-bar\"] [data-chart-tooltip-anchor]")
            .expect("valid selector")
            .expect("expected persistent [data-chart-tooltip-anchor] to be mounted while idle");
        let style_attr = doc
            .get_node(anchor_id)
            .unwrap()
            .element_data()
            .unwrap()
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or("");
        assert!(
            style_attr.contains("visibility: hidden;"),
            "expected idle TooltipAnchor to use `visibility: hidden;`, got `{style_attr}`"
        );
        assert!(
            style_attr.contains("transform: translate(0px, 0px);"),
            "expected idle TooltipAnchor to park at `transform: translate(0px, 0px);`, got `{style_attr}`"
        );
        assert!(
            doc.query_selector("[data-chart=\"chart-b6-bar\"] [data-chart-highlight-band]")
                .expect("valid selector")
                .is_none(),
            "expected [data-chart-highlight-band] to be unmounted before hover"
        );
        anchor_id
    };

    // Frame 1: initial pointer move activates tooltip from (0, 0) with `transition: transform 400ms ease;`
    // and mounts [data-chart-highlight-band] via ChartTooltip's default `cursor: true`.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(
        blitz_test_harness::mouse_pointer_event(cx, top_y),
    )));
    drain_polls(&mut harness);
    advance_frame(&mut harness, 0.016);

    let (anchor_node_id, y_frame1) = {
        let doc = harness.doc.inner();
        let anchor_id = doc
            .query_selector("[data-chart=\"chart-b6-bar\"] [data-chart-tooltip-anchor]")
            .expect("valid selector")
            .expect("expected [data-chart-tooltip-anchor] to stay mounted after pointer move");
        assert_eq!(
            anchor_id, idle_anchor_node_id,
            "expected persistent TooltipAnchor to preserve DOM NodeId from idle to active"
        );
        let style_attr = doc
            .get_node(anchor_id)
            .unwrap()
            .element_data()
            .unwrap()
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or("");
        assert!(
            style_attr.contains("visibility: visible;"),
            "expected Frame 1 active TooltipAnchor to use `visibility: visible;`, got `{style_attr}`"
        );
        assert!(
            style_attr.contains("transition: transform 400ms ease;"),
            "expected Frame 1 entry (animate_on_enter=true) to use `transition: transform 400ms ease;`, got `{style_attr}`"
        );
        assert!(
            doc.query_selector("[data-chart=\"chart-b6-bar\"] [data-chart-highlight-band]")
                .expect("valid selector")
                .is_some(),
            "expected [data-chart-highlight-band] to mount on hover when ChartTooltip (cursor: true) is present"
        );
        let (_, ty) = parse_translate_xy(style_attr).unwrap_or_else(|| {
            panic!("expected translate(x, y) in anchor style, got `{style_attr}`")
        });
        (anchor_id, ty)
    };

    // Frame 2: pointer Y move updates transform Y coordinate and triggers active CSS transition.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(
        blitz_test_harness::mouse_pointer_event(cx, bottom_y),
    )));
    drain_polls(&mut harness);
    advance_frame(&mut harness, 0.016);

    {
        let doc = harness.doc.inner();
        let resolved_anchor_id = doc
            .query_selector("[data-chart=\"chart-b6-bar\"] [data-chart-tooltip-anchor]")
            .expect("valid selector")
            .expect("expected [data-chart-tooltip-anchor] to stay mounted on pointer Y move");
        assert_eq!(
            resolved_anchor_id, anchor_node_id,
            "expected TooltipAnchor to preserve DOM NodeId across pointer Y move"
        );
        let style_attr = doc
            .get_node(resolved_anchor_id)
            .unwrap()
            .element_data()
            .unwrap()
            .attr(blitz_dom::LocalName::from("style"))
            .unwrap_or("");
        let (_, y_frame2) = parse_translate_xy(style_attr).unwrap_or_else(|| {
            panic!("expected translate(x, y) in anchor style, got `{style_attr}`")
        });
        assert!(
            (y_frame2 - y_frame1).abs() > 10.0,
            "expected pointer Y move to update tooltip anchor transform Y (frame1={y_frame1}, frame2={y_frame2}, style=`{style_attr}`)"
        );
        assert!(
            style_attr.contains("transition: transform"),
            "expected pointer Y move to enable CSS transform transition, got `{style_attr}`"
        );
        assert!(
            doc.has_active_animations(anchor_node_id),
            "expected active CSS transition on [data-chart-tooltip-anchor] after pointer Y move"
        );
    }
}

// ---------------------------------------------------------------------------
// 8. Realistic-Layout Chart Aspect-Ratio Regression (Taffy flex known_dimensions)
// ---------------------------------------------------------------------------

const REALISTIC_CHART_LAYOUT_CSS: &str = r#"
*, *::before, *::after { box-sizing: border-box; }
html, body { margin: 0; padding: 0; }
.flex { display: flex; }
.flex-col { flex-direction: column; }
.flex-wrap { flex-wrap: wrap; }
.shrink-0 { flex-shrink: 0; }
.items-center { align-items: center; }
.justify-center { justify-content: center; }
.relative { position: relative; }
.mx-auto { margin-inline: auto; }
.px-6 { padding-inline: 24px; }
.pt-3 { padding-top: 12px; }
.pb-3 { padding-bottom: 12px; }
.gap-4 { gap: 16px; }
.gap-1\.5 { gap: 6px; }
.h-2 { height: 8px; }
.w-2 { width: 8px; }
.text-xs { font-size: 12px; line-height: 16px; }
.aspect-video { aspect-ratio: 16 / 9; }
.aspect-square { aspect-ratio: 1 / 1; }
.max-h-\[250px\] { max-height: 250px; }
.max-h-\[300px\] { max-height: 300px; }
[data-slot="card"] {
    width: 388px;
    border: 0;
    padding: 0;
}
"#;

fn s8_area_config_and_data() -> (ChartConfig, Vec<ChartDatum>) {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");
    let data = vec![
        ChartDatum::new("January")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("February")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("March")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
    ];
    (config, data)
}

fn s8_pie_config_and_data() -> (ChartConfig, Vec<ChartDatum>) {
    let config = ChartConfig::new()
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)");
    let data = vec![
        ChartDatum::new("Chrome").with_value("chrome", 275.0),
        ChartDatum::new("Safari").with_value("safari", 200.0),
        ChartDatum::new("Firefox").with_value("firefox", 187.0),
    ];
    (config, data)
}

#[component]
fn B6RealisticChartLayoutApp() -> Element {
    let (area_config, area_data) = s8_area_config_and_data();
    let (pie_config, pie_data) = s8_pie_config_and_data();

    rsx! {
        style { {SHADCN_BASE_CSS} }
        style { {REALISTIC_CHART_LAYOUT_CSS} }
        div {
            style: "display: flex; flex-direction: column; gap: 24px;",
            // Group A1: aspect-video without w-full
            Card {
                id: "s8-card-a1",
                CardContent {
                    class: "px-6",
                    ChartContainer {
                        id: "s8-area-default",
                        config: area_config.clone(),
                        data: area_data.clone(),
                        AreaChart { data: area_data.clone() }
                    }
                }
            }
            // Group A2: aspect-video + ChartLegend without w-full
            Card {
                id: "s8-card-a2",
                CardContent {
                    class: "px-6",
                    ChartContainer {
                        id: "s8-area-legend",
                        config: area_config,
                        data: area_data.clone(),
                        AreaChart { data: area_data }
                        ChartLegend {
                            ChartLegendContent {}
                        }
                    }
                }
            }
            // Group B1: mx-auto aspect-square max-h-[250px] without w-full
            Card {
                id: "s8-card-b1",
                CardContent {
                    class: "px-6",
                    ChartContainer {
                        id: "s8-pie-simple",
                        class: "mx-auto aspect-square max-h-[250px]",
                        config: pie_config.clone(),
                        data: pie_data.clone(),
                        PieChart { data: pie_data.clone() }
                    }
                }
            }
            // Group B2: mx-auto aspect-square max-h-[300px] + ChartLegend without w-full
            Card {
                id: "s8-card-b2",
                CardContent {
                    class: "px-6",
                    ChartContainer {
                        id: "s8-pie-legend",
                        class: "mx-auto aspect-square max-h-[300px]",
                        config: pie_config,
                        data: pie_data.clone(),
                        PieChart { data: pie_data }
                        ChartLegend {
                            ChartLegendContent {}
                        }
                    }
                }
            }
        }
    }
}

fn rect_for_selector(
    harness: &Harness<DioxusDocument>,
    selector: &str,
) -> (f64, f64, f64, f64) {
    let doc = harness.doc.inner();
    let node_id = doc
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    let br = doc
        .bounding_client_rect(node_id)
        .unwrap_or_else(|| panic!("expected bounding_client_rect for `{selector}`"));
    (br.x, br.y, br.width, br.height)
}

#[test]
fn blitz_native_b6_section8_realistic_chart_aspect_ratio_layout() {
    let mut harness = mount_native(B6RealisticChartLayoutApp);
    advance_frame(&mut harness, 0.016);
    advance_frame(&mut harness, 0.016);

    // Group A1: aspect-video without w-full -> ~340 x 191.25 container + mounted <svg>
    {
        let (_, _, cw, ch) = rect_for_selector(&harness, "[data-chart=\"chart-s8-area-default\"]");
        assert!(
            (cw - 340.0).abs() < 1.5 && (ch - 191.25).abs() < 1.5,
            "Group A1 expected container ~340.0 x 191.25, got {cw:.2} x {ch:.2}"
        );
        let (_, _, sw, sh) =
            rect_for_selector(&harness, "[data-chart=\"chart-s8-area-default\"] svg");
        assert!(
            sw > 300.0 && sh > 150.0,
            "Group A1 expected mounted <svg> with positive bounds, got {sw:.2} x {sh:.2}"
        );
    }

    // Group A2: aspect-video + ChartLegend without w-full -> ~340 x 191.25, legend reserved, mounted <svg>
    {
        let (_, _, cw, ch) = rect_for_selector(&harness, "[data-chart=\"chart-s8-area-legend\"]");
        assert!(
            (cw - 340.0).abs() < 1.5 && (ch - 191.25).abs() < 1.5,
            "Group A2 expected container ~340.0 x 191.25, got {cw:.2} x {ch:.2}"
        );
        let (_, _, lw, lh) = rect_for_selector(
            &harness,
            "[data-chart=\"chart-s8-area-legend\"] [data-slot=\"chart-legend\"]",
        );
        assert!(
            lw > 0.0 && lh > 0.0,
            "Group A2 expected reserved ChartLegend height > 0, got {lw:.2} x {lh:.2}"
        );
        let (_, _, sw, sh) =
            rect_for_selector(&harness, "[data-chart=\"chart-s8-area-legend\"] svg");
        assert!(
            sw > 300.0 && sh > 100.0 && sh < ch,
            "Group A2 expected mounted <svg> within container minus legend (ch={ch:.2}, lh={lh:.2}), got {sw:.2} x {sh:.2}"
        );
    }

    // Group B1: mx-auto aspect-square max-h-[250px] without w-full -> ~250 x 250, centered x ~ 45.0 inside CardContent (x ~ 69.0 inside 388px Card)
    {
        let (card_x, _, card_w, _) = rect_for_selector(&harness, "#s8-card-b1");
        assert!(
            (card_w - 388.0).abs() < 1.0,
            "Group B1 expected 388px card wrapper, got {card_w:.2}"
        );
        let (cx, _, cw, ch) = rect_for_selector(&harness, "[data-chart=\"chart-s8-pie-simple\"]");
        assert!(
            (cw - 250.0).abs() < 1.5 && (ch - 250.0).abs() < 1.5,
            "Group B1 expected container ~250.0 x 250.0, got {cw:.2} x {ch:.2}"
        );
        let rel_card_x = cx - card_x;
        let rel_content_inner_x = rel_card_x - 24.0;
        assert!(
            (rel_content_inner_x - 45.0).abs() < 1.5 && (rel_card_x - 69.0).abs() < 1.5,
            "Group B1 expected mx-auto centering (rel_content_inner_x~45.0, rel_card_x~69.0), got rel_content_inner_x={rel_content_inner_x:.2}, rel_card_x={rel_card_x:.2}"
        );
        let (_, _, sw, sh) =
            rect_for_selector(&harness, "[data-chart=\"chart-s8-pie-simple\"] svg");
        assert!(
            sw > 200.0 && sh > 200.0,
            "Group B1 expected mounted <svg> with positive bounds, got {sw:.2} x {sh:.2}"
        );
    }

    // Group B2: mx-auto aspect-square max-h-[300px] + ChartLegend without w-full -> ~300 x 300, centered, legend reserved, mounted <svg>
    {
        let (card_x, _, card_w, _) = rect_for_selector(&harness, "#s8-card-b2");
        assert!(
            (card_w - 388.0).abs() < 1.0,
            "Group B2 expected 388px card wrapper, got {card_w:.2}"
        );
        let (cx, _, cw, ch) = rect_for_selector(&harness, "[data-chart=\"chart-s8-pie-legend\"]");
        assert!(
            (cw - 300.0).abs() < 1.5 && (ch - 300.0).abs() < 1.5,
            "Group B2 expected container ~300.0 x 300.0, got {cw:.2} x {ch:.2}"
        );
        let rel_card_x = cx - card_x;
        let rel_content_inner_x = rel_card_x - 24.0;
        assert!(
            (rel_content_inner_x - 20.0).abs() < 1.5 && (rel_card_x - 44.0).abs() < 1.5,
            "Group B2 expected mx-auto centering (rel_content_inner_x~20.0, rel_card_x~44.0), got rel_content_inner_x={rel_content_inner_x:.2}, rel_card_x={rel_card_x:.2}"
        );
        let (_, _, lw, lh) = rect_for_selector(
            &harness,
            "[data-chart=\"chart-s8-pie-legend\"] [data-slot=\"chart-legend\"]",
        );
        assert!(
            lw > 0.0 && lh > 0.0,
            "Group B2 expected reserved ChartLegend height > 0, got {lw:.2} x {lh:.2}"
        );
        let (_, _, sw, sh) =
            rect_for_selector(&harness, "[data-chart=\"chart-s8-pie-legend\"] svg");
        assert!(
            sw > 200.0 && sh > 150.0 && sh < ch,
            "Group B2 expected mounted <svg> within container minus legend (ch={ch:.2}, lh={lh:.2}), got {sw:.2} x {sh:.2}"
        );
    }
}
