use dioxus::prelude::*;
use shadcn_dioxus::icons::{Calendar, CircleCheck, Info};
use shadcn_dioxus::{
    AreaChart, Avatar, AvatarFallback, Badge, BadgeVariant, BarChart, Button, ButtonSize,
    ButtonVariant, Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle,
    ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendAlign, ChartTooltip,
    ChartTooltipIndicator, Progress, Switch, Tabs, TabsContent, TabsList, TabsTrigger,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DateRange {
    Days7,
    Days30,
    Days90,
}

impl DateRange {
    const ALL: [Self; 3] = [Self::Days7, Self::Days30, Self::Days90];

    const fn label(self) -> &'static str {
        match self {
            Self::Days7 => "7d",
            Self::Days30 => "30d",
            Self::Days90 => "90d",
        }
    }

    const fn subtitle(self) -> &'static str {
        match self {
            Self::Days7 => "Last 7 days",
            Self::Days30 => "Last 30 days",
            Self::Days90 => "Last 90 days",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DashboardChartKind {
    Bar,
    Area,
}

struct KpiMetric {
    title: &'static str,
    value: &'static str,
    delta: &'static str,
    badge: &'static str,
}

fn kpi_metrics(range: DateRange) -> [KpiMetric; 4] {
    match range {
        DateRange::Days7 => [
            KpiMetric {
                title: "Total Revenue",
                value: "$12,480.00",
                delta: "+8.4% from previous 7 days",
                badge: "+8.4%",
            },
            KpiMetric {
                title: "Subscriptions",
                value: "+642",
                delta: "+14.2% new active seats",
                badge: "+14.2%",
            },
            KpiMetric {
                title: "Sales",
                value: "+3,184",
                delta: "+6.1% completed checkouts",
                badge: "+6.1%",
            },
            KpiMetric {
                title: "Active Now",
                value: "+573",
                delta: "+48 since last hour",
                badge: "Live",
            },
        ],
        DateRange::Days30 => [
            KpiMetric {
                title: "Total Revenue",
                value: "$45,231.89",
                delta: "+20.1% from last month",
                badge: "+20.1%",
            },
            KpiMetric {
                title: "Subscriptions",
                value: "+2,350",
                delta: "+18.1% from last month",
                badge: "+18.1%",
            },
            KpiMetric {
                title: "Sales",
                value: "+12,234",
                delta: "+19.0% from last month",
                badge: "+19.0%",
            },
            KpiMetric {
                title: "Active Now",
                value: "+573",
                delta: "+201 since last hour",
                badge: "Live",
            },
        ],
        DateRange::Days90 => [
            KpiMetric {
                title: "Total Revenue",
                value: "$138,940.50",
                delta: "+31.4% from previous quarter",
                badge: "+31.4%",
            },
            KpiMetric {
                title: "Subscriptions",
                value: "+6,890",
                delta: "+27.5% quarter-over-quarter",
                badge: "+27.5%",
            },
            KpiMetric {
                title: "Sales",
                value: "+35,412",
                delta: "+24.8% quarter-over-quarter",
                badge: "+24.8%",
            },
            KpiMetric {
                title: "Active Now",
                value: "+618",
                delta: "+214 since last hour",
                badge: "Live",
            },
        ],
    }
}

fn dashboard_chart_data(range: DateRange) -> Vec<ChartDatum> {
    match range {
        DateRange::Days7 => vec![
            ChartDatum::new("Mon").with_value("revenue", 1620.0).with_value("expenses", 920.0),
            ChartDatum::new("Tue").with_value("revenue", 1940.0).with_value("expenses", 1040.0),
            ChartDatum::new("Wed").with_value("revenue", 1780.0).with_value("expenses", 980.0),
            ChartDatum::new("Thu").with_value("revenue", 2210.0).with_value("expenses", 1180.0),
            ChartDatum::new("Fri").with_value("revenue", 2480.0).with_value("expenses", 1290.0),
            ChartDatum::new("Sat").with_value("revenue", 1320.0).with_value("expenses", 760.0),
            ChartDatum::new("Sun").with_value("revenue", 1130.0).with_value("expenses", 690.0),
        ],
        DateRange::Days30 => vec![
            ChartDatum::new("W1").with_value("revenue", 9840.0).with_value("expenses", 5410.0),
            ChartDatum::new("W2").with_value("revenue", 11260.0).with_value("expenses", 5980.0),
            ChartDatum::new("W3").with_value("revenue", 10890.0).with_value("expenses", 5640.0),
            ChartDatum::new("W4").with_value("revenue", 13240.0).with_value("expenses", 6320.0),
        ],
        DateRange::Days90 => vec![
            ChartDatum::new("Jan").with_value("revenue", 18400.0).with_value("expenses", 10200.0),
            ChartDatum::new("Feb").with_value("revenue", 21600.0).with_value("expenses", 11400.0),
            ChartDatum::new("Mar").with_value("revenue", 24100.0).with_value("expenses", 12100.0),
            ChartDatum::new("Apr").with_value("revenue", 22800.0).with_value("expenses", 11850.0),
            ChartDatum::new("May").with_value("revenue", 25400.0).with_value("expenses", 12900.0),
            ChartDatum::new("Jun").with_value("revenue", 26640.0).with_value("expenses", 13150.0),
        ],
    }
}

struct RecentSale {
    initials: &'static str,
    name: &'static str,
    email: &'static str,
    amount: &'static str,
}

const RECENT_SALES: &[RecentSale] = &[
    RecentSale {
        initials: "OM",
        name: "Olivia Martin",
        email: "olivia.martin@email.com",
        amount: "+$1,999.00",
    },
    RecentSale {
        initials: "JL",
        name: "Jackson Lee",
        email: "jackson.lee@email.com",
        amount: "+$39.00",
    },
    RecentSale {
        initials: "IN",
        name: "Isabella Nguyen",
        email: "isabella.nguyen@email.com",
        amount: "+$299.00",
    },
    RecentSale {
        initials: "WK",
        name: "William Kim",
        email: "will@email.com",
        amount: "+$99.00",
    },
    RecentSale {
        initials: "SD",
        name: "Sofia Davis",
        email: "sofia.davis@email.com",
        amount: "+$39.00",
    },
];

/// Full-page Dashboard example showcase.
#[component]
pub fn DashboardExample() -> Element {
    let mut range = use_signal(|| DateRange::Days30);
    let mut chart_kind = use_signal(|| DashboardChartKind::Bar);
    let mut email_digest = use_signal(|| true);
    let mut security_alerts = use_signal(|| true);
    let mut weekly_reports = use_signal(|| false);

    let active_range = range();
    let active_chart_kind = chart_kind();
    let metrics = kpi_metrics(active_range);
    let chart_data = dashboard_chart_data(active_range);
    let chart_config = ChartConfig::new()
        .with_series("revenue", "Revenue", "var(--chart-1)")
        .with_series("expenses", "Expenses", "var(--chart-2)");

    rsx! {
        div {
            class: "space-y-6 rounded-xl border border-border bg-background p-4 shadow-xs sm:p-6",
            "data-example": "dashboard",

            // Top bar with heading and date-range selector
            div {
                class: "flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between",
                div {
                    class: "space-y-1",
                    h2 {
                        class: "text-2xl font-bold tracking-tight text-foreground",
                        "Dashboard"
                    }
                    p {
                        class: "text-sm text-muted-foreground",
                        "Showing performance metrics for {active_range.subtitle()}."
                    }
                }
                div {
                    class: "flex flex-wrap items-center gap-2",
                    div {
                        class: "inline-flex items-center gap-1 rounded-lg border border-border bg-muted/40 p-1",
                        role: "group",
                        "aria-label": "Date range",
                        Calendar { class: "mx-1.5 size-3.5 text-muted-foreground" }
                        for item in DateRange::ALL {
                            Button {
                                key: "{item.label()}",
                                variant: if item == active_range { ButtonVariant::Default } else { ButtonVariant::Ghost },
                                size: ButtonSize::Sm,
                                on_click: move |_| range.set(item),
                                "{item.label()}"
                            }
                        }
                    }
                }
            }

            // Tabs section
            Tabs {
                default_value: "overview",
                class: "space-y-4",
                TabsList {
                    TabsTrigger { value: "overview", "Overview" }
                    TabsTrigger { value: "analytics", "Analytics" }
                    TabsTrigger { value: "reports", "Reports" }
                    TabsTrigger { value: "notifications", "Notifications" }
                }

                TabsContent {
                    value: "overview",
                    class: "space-y-4",

                    // KPI cards
                    div {
                        class: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
                        for metric in metrics {
                            Card {
                                key: "{metric.title}",
                                CardHeader {
                                    has_action: true,
                                    CardDescription { "{metric.title}" }
                                    CardAction {
                                        Badge {
                                            variant: BadgeVariant::Secondary,
                                            "{metric.badge}"
                                        }
                                    }
                                    CardTitle {
                                        class: "text-2xl font-bold tabular-nums",
                                        "{metric.value}"
                                    }
                                }
                                CardContent {
                                    p {
                                        class: "text-xs text-muted-foreground",
                                        "{metric.delta}"
                                    }
                                }
                            }
                        }
                    }

                    // Interactive chart + Recent Sales grid
                    div {
                        class: "grid gap-4 lg:grid-cols-7",
                        Card {
                            class: "lg:col-span-4",
                            CardHeader {
                                has_action: true,
                                has_description: true,
                                CardTitle { "Revenue Overview" }
                                CardDescription {
                                    "Interactive revenue vs. expenses for {active_range.subtitle()}."
                                }
                                CardAction {
                                    div {
                                        class: "flex items-center gap-1",
                                        Button {
                                            variant: if active_chart_kind == DashboardChartKind::Bar { ButtonVariant::Default } else { ButtonVariant::Outline },
                                            size: ButtonSize::Sm,
                                            on_click: move |_| chart_kind.set(DashboardChartKind::Bar),
                                            "Bar"
                                        }
                                        Button {
                                            variant: if active_chart_kind == DashboardChartKind::Area { ButtonVariant::Default } else { ButtonVariant::Outline },
                                            size: ButtonSize::Sm,
                                            on_click: move |_| chart_kind.set(DashboardChartKind::Area),
                                            "Area"
                                        }
                                    }
                                }
                            }
                            CardContent {
                                ChartContainer {
                                    id: "example-dashboard-revenue",
                                    config: chart_config.clone(),
                                    data: chart_data.clone(),
                                    class: "aspect-auto h-[280px] w-full",
                                    if active_chart_kind == DashboardChartKind::Bar {
                                        BarChart {
                                            data: chart_data.clone(),
                                            stacked: false,
                                        }
                                    } else {
                                        AreaChart {
                                            data: chart_data.clone(),
                                            stacked: false,
                                            smooth: true,
                                        }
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
                            class: "lg:col-span-3",
                            CardHeader {
                                has_description: true,
                                CardTitle { "Recent Sales" }
                                CardDescription { "You made 265 sales in this period." }
                            }
                            CardContent {
                                class: "space-y-4",
                                for sale in RECENT_SALES {
                                    div {
                                        key: "{sale.email}",
                                        class: "flex items-center gap-3",
                                        Avatar {
                                            AvatarFallback { "{sale.initials}" }
                                        }
                                        div {
                                            class: "min-w-0 flex-1 space-y-0.5",
                                            p {
                                                class: "truncate text-sm font-medium leading-none text-foreground",
                                                "{sale.name}"
                                            }
                                            p {
                                                class: "truncate text-xs text-muted-foreground",
                                                "{sale.email}"
                                            }
                                        }
                                        div {
                                            class: "text-sm font-medium tabular-nums text-foreground",
                                            "{sale.amount}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                TabsContent {
                    value: "analytics",
                    class: "space-y-4",
                    div {
                        class: "grid gap-4 md:grid-cols-3",
                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "Conversion Funnel" }
                                CardDescription { "Checkout completion rate" }
                            }
                            CardContent {
                                class: "space-y-3",
                                div {
                                    class: "flex items-center justify-between text-sm",
                                    span { "Landing to Signup" }
                                    span { class: "font-mono font-medium", "68%" }
                                }
                                Progress { value: Some(68.0) }
                                div {
                                    class: "flex items-center justify-between text-sm",
                                    span { "Trial to Paid" }
                                    span { class: "font-mono font-medium", "42%" }
                                }
                                Progress { value: Some(42.0) }
                            }
                        }
                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "Retention" }
                                CardDescription { "Cohort stickiness across 90 days" }
                            }
                            CardContent {
                                class: "space-y-2 text-sm text-muted-foreground",
                                div { class: "text-2xl font-bold text-foreground tabular-nums", "94.2%" }
                                p { "Net dollar retention across Pro and Enterprise workspaces." }
                            }
                        }
                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "Avg. Response" }
                                CardDescription { "Edge API median latency" }
                            }
                            CardContent {
                                class: "space-y-2 text-sm text-muted-foreground",
                                div { class: "text-2xl font-bold text-foreground tabular-nums", "38 ms" }
                                p { "Zero SLA breaches across all regional PoPs." }
                            }
                        }
                    }
                }

                TabsContent {
                    value: "reports",
                    class: "space-y-4",
                    Card {
                        CardHeader {
                            has_description: true,
                            CardTitle { "Scheduled Reports" }
                            CardDescription { "Deterministic snapshots prepared for finance and engineering." }
                        }
                        CardContent {
                            class: "space-y-3",
                            for (title, cadence, status) in [
                                ("Monthly Revenue Ledger", "1st of every month", "Ready"),
                                ("Churn & Renewal Cohort", "Every Monday", "Ready"),
                                ("Usage Metering Audit", "Quarterly", "Scheduled"),
                            ] {
                                div {
                                    key: "{title}",
                                    class: "flex items-center justify-between rounded-lg border border-border p-3",
                                    div {
                                        class: "flex items-center gap-2.5",
                                        CircleCheck { class: "size-4 text-primary" }
                                        div {
                                            p { class: "text-sm font-medium text-foreground", "{title}" }
                                            p { class: "text-xs text-muted-foreground", "{cadence}" }
                                        }
                                    }
                                    Badge {
                                        variant: if status == "Ready" { BadgeVariant::Default } else { BadgeVariant::Outline },
                                        "{status}"
                                    }
                                }
                            }
                        }
                    }
                }

                TabsContent {
                    value: "notifications",
                    class: "space-y-4",
                    Card {
                        CardHeader {
                            has_description: true,
                            CardTitle { "Notification Preferences" }
                            CardDescription { "Choose which workspace alerts are delivered." }
                        }
                        CardContent {
                            class: "space-y-4",
                            div {
                                class: "flex items-center justify-between gap-4",
                                div {
                                    class: "space-y-0.5",
                                    p { class: "text-sm font-medium text-foreground", "Daily Revenue Digest" }
                                    p { class: "text-xs text-muted-foreground", "Summary of new subscriptions and renewals." }
                                }
                                Switch {
                                    checked: Some(email_digest()),
                                    on_checked_change: move |v: bool| email_digest.set(v),
                                }
                            }
                            div {
                                class: "flex items-center justify-between gap-4",
                                div {
                                    class: "space-y-0.5",
                                    p { class: "text-sm font-medium text-foreground", "Security Alerts" }
                                    p { class: "text-xs text-muted-foreground", "Immediate notice for new API keys or sign-ins." }
                                }
                                Switch {
                                    checked: Some(security_alerts()),
                                    on_checked_change: move |v: bool| security_alerts.set(v),
                                }
                            }
                            div {
                                class: "flex items-center justify-between gap-4",
                                div {
                                    class: "space-y-0.5",
                                    p { class: "text-sm font-medium text-foreground", "Weekly Executive PDF" }
                                    p { class: "text-xs text-muted-foreground", "Automated report sent every Friday morning." }
                                }
                                Switch {
                                    checked: Some(weekly_reports()),
                                    on_checked_change: move |v: bool| weekly_reports.set(v),
                                }
                            }
                            div {
                                class: "flex items-center gap-2 rounded-md bg-muted/50 px-3 py-2 text-xs text-muted-foreground",
                                Info { class: "size-3.5 shrink-0" }
                                span { "Changes apply immediately to this preview session." }
                            }
                        }
                    }
                }
            }
        }
    }
}
