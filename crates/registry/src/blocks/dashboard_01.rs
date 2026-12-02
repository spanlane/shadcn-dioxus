#![forbid(unsafe_code)]

//! `dashboard-01`: Full interactive application dashboard with an inset
//! `Sidebar`, KPI summary cards, interactive multi-range `AreaChart`, and a
//! sortable, filterable, paginated `DataTable`.

use std::cmp::Ordering;

use dioxus::prelude::*;

use crate::icons::{ChevronsUpDown, CircleCheck, Loader2};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarSize};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::ui::chart::{
    AreaChart, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendAlign,
    ChartTooltip, ChartTooltipIndicator,
};
use crate::ui::data_table::{DataTable, DataTableAlign, DataTableColumn, RowIdFn};
use crate::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuSide, DropdownMenuTrigger,
};
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupContent,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton,
    SidebarMenuButtonSize, SidebarMenuItem, SidebarProvider, SidebarRail, SidebarTrigger,
    SidebarVariant,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimeRange {
    Days90,
    Days30,
    Days7,
}

impl TimeRange {
    const fn label(self) -> &'static str {
        match self {
            Self::Days90 => "Last 3 months",
            Self::Days30 => "Last 30 days",
            Self::Days7 => "Last 7 days",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DeliverableRow {
    id: &'static str,
    header: &'static str,
    section_type: &'static str,
    status: &'static str,
    target: u32,
    limit: u32,
    reviewer: &'static str,
}

fn row_id(row: &DeliverableRow) -> String {
    row.id.to_string()
}

fn row_header(row: &DeliverableRow) -> String {
    row.header.to_string()
}

fn row_section_type(row: &DeliverableRow) -> String {
    row.section_type.to_string()
}

fn row_status(row: &DeliverableRow) -> String {
    row.status.to_string()
}

fn row_target(row: &DeliverableRow) -> String {
    row.target.to_string()
}

fn row_limit(row: &DeliverableRow) -> String {
    row.limit.to_string()
}

fn row_reviewer(row: &DeliverableRow) -> String {
    row.reviewer.to_string()
}

fn compare_target(a: &DeliverableRow, b: &DeliverableRow) -> Ordering {
    a.target.cmp(&b.target)
}

fn compare_limit(a: &DeliverableRow, b: &DeliverableRow) -> Ordering {
    a.limit.cmp(&b.limit)
}

fn render_section_type_cell(row: &DeliverableRow) -> Element {
    rsx! {
        Badge {
            variant: BadgeVariant::Outline,
            class: "px-1.5 text-muted-foreground",
            "{row.section_type}"
        }
    }
}

fn render_status_cell(row: &DeliverableRow) -> Element {
    let is_done = row.status == "Done";
    rsx! {
        Badge {
            variant: if is_done { BadgeVariant::Secondary } else { BadgeVariant::Outline },
            class: "gap-1 px-1.5 text-muted-foreground",
            if is_done {
                CircleCheck { class: "size-3.5 text-emerald-600 dark:text-emerald-400" }
            } else {
                Loader2 { class: "size-3.5 text-amber-600 dark:text-amber-400" }
            }
            "{row.status}"
        }
    }
}

fn dashboard_rows() -> Vec<DeliverableRow> {
    vec![
        DeliverableRow {
            id: "doc-01",
            header: "Cover page",
            section_type: "Cover page",
            status: "In Process",
            target: 18,
            limit: 5,
            reviewer: "Eddie Lake",
        },
        DeliverableRow {
            id: "doc-02",
            header: "Table of contents",
            section_type: "Table of contents",
            status: "Done",
            target: 29,
            limit: 24,
            reviewer: "Eddie Lake",
        },
        DeliverableRow {
            id: "doc-03",
            header: "Executive summary",
            section_type: "Narrative",
            status: "Done",
            target: 10,
            limit: 13,
            reviewer: "Eddie Lake",
        },
        DeliverableRow {
            id: "doc-04",
            header: "Technical approach",
            section_type: "Narrative",
            status: "Done",
            target: 27,
            limit: 23,
            reviewer: "Jamik Tashpulatov",
        },
        DeliverableRow {
            id: "doc-05",
            header: "Design",
            section_type: "Narrative",
            status: "In Process",
            target: 2,
            limit: 16,
            reviewer: "Jamik Tashpulatov",
        },
        DeliverableRow {
            id: "doc-06",
            header: "Capabilities",
            section_type: "Narrative",
            status: "In Process",
            target: 20,
            limit: 8,
            reviewer: "Jamik Tashpulatov",
        },
        DeliverableRow {
            id: "doc-07",
            header: "Integration with existing systems",
            section_type: "Narrative",
            status: "In Process",
            target: 19,
            limit: 21,
            reviewer: "Jamik Tashpulatov",
        },
        DeliverableRow {
            id: "doc-08",
            header: "Innovation and Advantages",
            section_type: "Narrative",
            status: "Done",
            target: 25,
            limit: 26,
            reviewer: "Assign reviewer",
        },
        DeliverableRow {
            id: "doc-09",
            header: "Overview of EMR's Innovative Solutions",
            section_type: "Technical content",
            status: "Done",
            target: 7,
            limit: 23,
            reviewer: "Assign reviewer",
        },
        DeliverableRow {
            id: "doc-10",
            header: "Advanced Algorithms and Machine Learning",
            section_type: "Narrative",
            status: "Done",
            target: 30,
            limit: 28,
            reviewer: "Assign reviewer",
        },
    ]
}

fn dashboard_columns() -> Vec<DataTableColumn<DeliverableRow>> {
    vec![
        DataTableColumn::new("header", "Header", row_header)
            .with_sortable(true)
            .with_hideable(false),
        DataTableColumn::new("section_type", "Section Type", row_section_type)
            .with_render_cell(render_section_type_cell),
        DataTableColumn::new("status", "Status", row_status)
            .with_sortable(true)
            .with_render_cell(render_status_cell),
        DataTableColumn::new("target", "Target", row_target)
            .with_sortable(true)
            .with_align(DataTableAlign::Right)
            .with_comparator(compare_target),
        DataTableColumn::new("limit", "Limit", row_limit)
            .with_sortable(true)
            .with_align(DataTableAlign::Right)
            .with_comparator(compare_limit),
        DataTableColumn::new("reviewer", "Reviewer", row_reviewer).with_sortable(true),
    ]
}

fn visitor_chart_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)")
}

fn visitor_chart_data(range: TimeRange) -> Vec<ChartDatum> {
    let full = vec![
        ChartDatum::new("Apr 1").with_value("desktop", 222.0).with_value("mobile", 150.0),
        ChartDatum::new("Apr 10").with_value("desktop", 261.0).with_value("mobile", 190.0),
        ChartDatum::new("Apr 20").with_value("desktop", 189.0).with_value("mobile", 140.0),
        ChartDatum::new("May 1").with_value("desktop", 312.0).with_value("mobile", 220.0),
        ChartDatum::new("May 10").with_value("desktop", 294.0).with_value("mobile", 210.0),
        ChartDatum::new("May 20").with_value("desktop", 358.0).with_value("mobile", 275.0),
        ChartDatum::new("Jun 1").with_value("desktop", 318.0).with_value("mobile", 240.0),
        ChartDatum::new("Jun 8").with_value("desktop", 385.0).with_value("mobile", 310.0),
        ChartDatum::new("Jun 15").with_value("desktop", 412.0).with_value("mobile", 295.0),
        ChartDatum::new("Jun 22").with_value("desktop", 374.0).with_value("mobile", 320.0),
        ChartDatum::new("Jun 26").with_value("desktop", 434.0).with_value("mobile", 350.0),
        ChartDatum::new("Jun 30").with_value("desktop", 446.0).with_value("mobile", 380.0),
    ];

    match range {
        TimeRange::Days90 => full,
        TimeRange::Days30 => full[6..].to_vec(),
        TimeRange::Days7 => full[8..].to_vec(),
    }
}

struct KpiCardData {
    label: &'static str,
    value: &'static str,
    delta: &'static str,
    trending_up: bool,
    headline: &'static str,
    subtext: &'static str,
}

const KPI_CARDS: &[KpiCardData] = &[
    KpiCardData {
        label: "Total Revenue",
        value: "$1,250.00",
        delta: "+12.5%",
        trending_up: true,
        headline: "Trending up this month",
        subtext: "Visitors for the last 6 months",
    },
    KpiCardData {
        label: "New Customers",
        value: "1,234",
        delta: "-20%",
        trending_up: false,
        headline: "Down 20% this period",
        subtext: "Acquisition needs attention",
    },
    KpiCardData {
        label: "Active Accounts",
        value: "45,678",
        delta: "+12.5%",
        trending_up: true,
        headline: "Strong user retention",
        subtext: "Engagement exceeds targets",
    },
    KpiCardData {
        label: "Growth Rate",
        value: "4.5%",
        delta: "+4.5%",
        trending_up: true,
        headline: "Steady performance increase",
        subtext: "Meets growth projections",
    },
];

const PRIMARY_NAV: &[&str] = &["Dashboard", "Lifecycle", "Analytics", "Projects", "Team"];
const DOCUMENT_NAV: &[&str] = &["Data Library", "Reports", "Word Assistant"];

/// Full interactive application dashboard shell with inset sidebar, KPI cards,
/// multi-range `AreaChart`, and interactive `DataTable`.
#[component]
pub fn Dashboard01() -> Element {
    let mut active_nav = use_signal(|| "Dashboard");
    let mut time_range = use_signal(|| TimeRange::Days90);

    let current_nav = *active_nav.read();
    let current_range = *time_range.read();
    let chart_config = visitor_chart_config();
    let chart_data = visitor_chart_data(current_range);
    let rows = dashboard_rows();
    let columns = dashboard_columns();

    rsx! {
        SidebarProvider {
            has_inset: true,
            Sidebar {
                variant: SidebarVariant::Inset,
                collapsible: SidebarCollapsible::Icon,
                SidebarHeader {
                    SidebarMenu {
                        SidebarMenuItem {
                            SidebarMenuButton {
                                size: SidebarMenuButtonSize::Lg,
                                div {
                                    class: "flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground",
                                    svg {
                                        xmlns: "http://www.w3.org/2000/svg",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "aria-hidden": "true",
                                        class: "size-4 shrink-0",
                                        path { d: "M12 2L2 7l10 5 10-5-10-5z" }
                                        path { d: "M2 17l10 5 10-5" }
                                        path { d: "M2 12l10 5 10-5" }
                                    }
                                }
                                div { class: "grid flex-1 text-left text-sm leading-tight",
                                    span { class: "truncate font-semibold", "Acme Inc." }
                                    span { class: "truncate text-xs text-muted-foreground", "Analytics" }
                                }
                            }
                        }
                    }
                }
                SidebarContent {
                    SidebarGroup {
                        SidebarGroupContent {
                            SidebarMenu {
                                for (idx, &item) in PRIMARY_NAV.iter().enumerate() {
                                    SidebarMenuItem { key: "{item}",
                                        SidebarMenuButton {
                                            tooltip: item,
                                            is_active: current_nav == item,
                                            onclick: move |_| {
                                                active_nav.set(item);
                                            },
                                            DashboardNavIcon { index: idx }
                                            span { "{item}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    SidebarGroup { class: "group-data-[collapsible=icon]:hidden",
                        SidebarGroupLabel { "Documents" }
                        SidebarGroupContent {
                            SidebarMenu {
                                for &doc in DOCUMENT_NAV.iter() {
                                    SidebarMenuItem { key: "{doc}",
                                        SidebarMenuButton {
                                            is_active: current_nav == doc,
                                            onclick: move |_| {
                                                active_nav.set(doc);
                                            },
                                            svg {
                                                xmlns: "http://www.w3.org/2000/svg",
                                                view_box: "0 0 24 24",
                                                fill: "none",
                                                stroke: "currentColor",
                                                stroke_width: "2",
                                                stroke_linecap: "round",
                                                stroke_linejoin: "round",
                                                "aria-hidden": "true",
                                                class: "size-4 shrink-0",
                                                path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
                                                path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                                            }
                                            span { "{doc}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarFooter {
                    SidebarMenu {
                        SidebarMenuItem {
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                        rsx! {
                                            SidebarMenuButton {
                                                size: SidebarMenuButtonSize::Lg,
                                                class: "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                attributes: attrs,
                                                Avatar {
                                                    size: AvatarSize::Default,
                                                    class: "size-8 rounded-lg",
                                                    AvatarFallback { class: "rounded-lg", "CN" }
                                                }
                                                div { class: "grid flex-1 text-left text-sm leading-tight",
                                                    span { class: "truncate font-medium", "shadcn" }
                                                    span { class: "truncate text-xs text-muted-foreground", "m@example.com" }
                                                }
                                                ChevronsUpDown { class: "ml-auto size-4" }
                                            }
                                        }
                                    })),
                                }
                                DropdownMenuContent {
                                    side: Some(DropdownMenuSide::Right),
                                    align: DropdownMenuAlign::End,
                                    side_offset: 4.0,
                                    class: "min-w-56 rounded-lg",
                                    DropdownMenuLabel { "My Account" }
                                    DropdownMenuSeparator {}
                                    DropdownMenuGroup {
                                        DropdownMenuItem { "Account" }
                                        DropdownMenuItem { "Billing" }
                                        DropdownMenuItem { "Notifications" }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuItem { "Log out" }
                                }
                            }
                        }
                    }
                }
                SidebarRail {}
            }
            SidebarInset {
                header { class: "flex h-14 shrink-0 items-center gap-2 border-b border-border px-4 lg:px-6",
                    SidebarTrigger { class: "-ml-1" }
                    Separator {
                        orientation: SeparatorOrientation::Vertical,
                        class: "mx-2 h-4",
                    }
                    h1 { class: "text-base font-medium", "{current_nav}" }
                    div { class: "ml-auto flex items-center gap-2",
                        Badge { variant: BadgeVariant::Secondary, "Live" }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            "Quick Create"
                        }
                    }
                }
                div { class: "flex flex-1 flex-col gap-6 p-4 lg:p-6",
                    div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4",
                        for kpi in KPI_CARDS.iter() {
                            Card {
                                key: "{kpi.label}",
                                has_footer: true,
                                class: "bg-gradient-to-t from-primary/5 to-card shadow-xs",
                                CardHeader {
                                    has_action: true,
                                    has_description: true,
                                    CardDescription { "{kpi.label}" }
                                    CardTitle { class: "text-2xl font-semibold tabular-nums",
                                        "{kpi.value}"
                                    }
                                    CardAction {
                                        Badge {
                                            variant: BadgeVariant::Outline,
                                            class: "gap-1 text-xs",
                                            TrendArrowIcon { up: kpi.trending_up }
                                            "{kpi.delta}"
                                        }
                                    }
                                }
                                CardFooter { class: "flex-col items-start gap-1 text-sm",
                                    div { class: "flex items-center gap-1.5 font-medium",
                                        span { "{kpi.headline}" }
                                        TrendArrowIcon { up: kpi.trending_up }
                                    }
                                    div { class: "text-xs text-muted-foreground", "{kpi.subtext}" }
                                }
                            }
                        }
                    }
                    Card {
                        CardHeader {
                            has_action: true,
                            has_description: true,
                            CardTitle { "Total Visitors" }
                            CardDescription { "Total for the {current_range.label().to_lowercase()}" }
                            CardAction {
                                div { class: "flex items-center gap-1 rounded-lg border border-border p-0.5",
                                    Button {
                                        variant: if current_range == TimeRange::Days90 {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        size: ButtonSize::Sm,
                                        on_click: move |_| time_range.set(TimeRange::Days90),
                                        "90d"
                                    }
                                    Button {
                                        variant: if current_range == TimeRange::Days30 {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        size: ButtonSize::Sm,
                                        on_click: move |_| time_range.set(TimeRange::Days30),
                                        "30d"
                                    }
                                    Button {
                                        variant: if current_range == TimeRange::Days7 {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        size: ButtonSize::Sm,
                                        on_click: move |_| time_range.set(TimeRange::Days7),
                                        "7d"
                                    }
                                }
                            }
                        }
                        CardContent { class: "px-2 pt-4 sm:px-6 sm:pt-6",
                            ChartContainer {
                                id: "dashboard-01-visitors",
                                config: chart_config,
                                data: chart_data.clone(),
                                class: "aspect-auto h-64 w-full",
                                AreaChart {
                                    data: chart_data,
                                    stacked: true,
                                    smooth: true,
                                    fill_opacity: 0.28,
                                }
                                ChartTooltip {
                                    indicator: ChartTooltipIndicator::Dot,
                                }
                                ChartLegend {
                                    align: ChartLegendAlign::Bottom,
                                }
                            }
                        }
                    }
                    Card {
                        CardHeader {
                            has_description: true,
                            CardTitle { "Deliverables" }
                            CardDescription {
                                "Sort, filter, toggle columns, and paginate project sections."
                            }
                        }
                        CardContent {
                            DataTable::<DeliverableRow> {
                                data: rows,
                                columns: columns,
                                row_id: RowIdFn(row_id),
                                filter_column: "header",
                                filter_placeholder: "Filter sections...",
                                enable_row_selection: true,
                                enable_column_visibility: true,
                                enable_pagination: true,
                                page_size: 5,
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TrendArrowIcon(up: bool) -> Element {
    if up {
        rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-3.5 shrink-0",
                polyline { points: "22 7 13.5 15.5 8.5 10.5 2 17" }
                polyline { points: "16 7 22 7 22 13" }
            }
        }
    } else {
        rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-3.5 shrink-0",
                polyline { points: "22 17 13.5 8.5 8.5 13.5 2 7" }
                polyline { points: "16 17 22 17 22 11" }
            }
        }
    }
}

#[component]
fn DashboardNavIcon(index: usize) -> Element {
    match index {
        0 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                rect { width: "7", height: "9", x: "3", y: "3", rx: "1" }
                rect { width: "7", height: "5", x: "14", y: "3", rx: "1" }
                rect { width: "7", height: "9", x: "14", y: "12", rx: "1" }
                rect { width: "7", height: "5", x: "3", y: "16", rx: "1" }
            }
        },
        1 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" }
                path { d: "M3 3v5h5" }
            }
        },
        2 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M3 3v16a2 2 0 0 0 2 2h16" }
                path { d: "M18 17V9" }
                path { d: "M13 17V5" }
                path { d: "M8 17v-3" }
            }
        },
        3 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
            }
        },
        _ => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" }
                circle { cx: "9", cy: "7", r: "4" }
                path { d: "M22 21v-2a4 4 0 0 0-3-3.87" }
                path { d: "M16 3.13a4 4 0 0 1 0 7.75" }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_01_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(Dashboard01);
        dom.rebuild_in_place();
    }
}
