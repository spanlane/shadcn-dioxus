use dioxus::prelude::*;
use shadcn_dioxus::icons::{Minus, Plus};
use shadcn_dioxus::{
    BarChart, Button, ButtonSize, ButtonVariant, ChartConfig, ChartContainer, ChartDatum, Drawer,
    DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle,
    DrawerTrigger,
};

const GOAL_DATA: &[f64] = &[
    400.0, 300.0, 200.0, 300.0, 200.0, 278.0, 189.0, 239.0, 300.0, 200.0, 278.0, 189.0, 349.0,
];

#[component]
pub fn DrawerDemo() -> Element {
    let mut goal = use_signal(|| 350i32);

    let chart_config = ChartConfig::new().with_series("goal", "Goal", "var(--chart-1)");
    let chart_data: Vec<ChartDatum> = GOAL_DATA
        .iter()
        .enumerate()
        .map(|(idx, value)| ChartDatum::new(format!("{}", idx + 1)).with_value("goal", *value))
        .collect();

    rsx! {
        Drawer {
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                div {
                    class: "mx-auto w-full max-w-sm",
                    DrawerHeader {
                        DrawerTitle { "Move Goal" }
                        DrawerDescription { "Set your daily activity goal." }
                    }
                    div {
                        class: "p-4 pb-0",
                        div {
                            class: "flex items-center justify-center space-x-2",
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                class: "h-8 w-8 shrink-0 rounded-full",
                                disabled: goal() <= 200,
                                on_click: move |_| goal.set((goal() - 10).max(200)),
                                Minus {}
                                span { class: "sr-only", "Decrease" }
                            }
                            div {
                                class: "flex-1 text-center",
                                div {
                                    class: "text-7xl font-bold tracking-tighter",
                                    "{goal}"
                                }
                                div {
                                    class: "text-[0.70rem] text-muted-foreground uppercase",
                                    "Calories/day"
                                }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                class: "h-8 w-8 shrink-0 rounded-full",
                                disabled: goal() >= 400,
                                on_click: move |_| goal.set((goal() + 10).min(400)),
                                Plus {}
                                span { class: "sr-only", "Increase" }
                            }
                        }
                        div {
                            class: "mt-3 h-[120px]",
                            ChartContainer {
                                id: "drawer-goal",
                                config: chart_config,
                                data: chart_data.clone(),
                                class: "aspect-auto h-full w-full",
                                BarChart {
                                    data: chart_data,
                                    bar_radius: 0.0,
                                    show_grid: false,
                                    show_x_axis: false,
                                    show_y_axis: false,
                                }
                            }
                        }
                    }
                    DrawerFooter {
                        Button { "Submit" }
                        DrawerClose {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        "Cancel"
                                    }
                                }
                            }),
                        }
                    }
                }
            }
        }
    }
}
