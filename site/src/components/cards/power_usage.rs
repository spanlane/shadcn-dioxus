use dioxus::prelude::*;
use shadcn_dioxus::{Card, CardContent, CardDescription, CardHeader, CardTitle, Separator};

const CHART_DATA: [(&str, f64); 8] = [
    ("6a", 1.2),
    ("8a", 2.8),
    ("10a", 3.1),
    ("12p", 2.4),
    ("2p", 3.4),
    ("4p", 2.9),
    ("6p", 3.8),
    ("8p", 3.2),
];
const MAX_USAGE: f64 = 3.8;

#[component]
pub fn PowerUsage() -> Element {
    rsx! {
        Card {
            CardHeader { has_description: true,
                CardTitle { "Power Usage" }
                CardDescription { "Whole Home" }
            }
            CardContent { class: "flex flex-col gap-4",
                div {
                    class: "flex h-[140px] w-full items-end gap-2",
                    role: "img",
                    "aria-label": "Power usage by hour",
                    for (hour , usage) in CHART_DATA.iter() {
                        div {
                            key: "{hour}",
                            class: "flex h-full flex-1 flex-col justify-end gap-1.5",
                            div {
                                class: "min-h-2 rounded-t bg-chart-2",
                                style: format!("height: {}%;", (usage / MAX_USAGE) * 100.0),
                            }
                            span { class: "text-center text-xs text-muted-foreground",
                                "{hour}"
                            }
                        }
                    }
                }
                Separator {}
                div { class: "grid grid-cols-2 gap-4",
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-sm text-muted-foreground", "Currently Using" }
                        span { class: "text-lg font-semibold tabular-nums", "3.4 kW" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-sm text-muted-foreground", "Solar Gen" }
                        span { class: "text-lg font-semibold tabular-nums", "+1.2 kW" }
                    }
                }
            }
        }
    }
}
