use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Item,
    ItemContent, ItemDescription, ItemVariant,
};

const CHART_DATA: [(&str, f64); 5] = [
    ("Dec", 800.0),
    ("Jan", 1100.0),
    ("Feb", 900.0),
    ("Mar", 1300.0),
    ("Apr", 750.0),
];
const MAX_AMOUNT: f64 = 1300.0;

#[component]
pub fn ContributionHistory() -> Element {
    rsx! {
        Card {
            CardHeader { has_description: true,
                CardTitle { "Contribution History" }
                CardDescription { "Last 6 months of activity" }
            }
            CardContent {
                div {
                    class: "flex h-[200px] w-full items-end gap-3",
                    role: "img",
                    "aria-label": "Last 6 months of contribution activity",
                    for (index , (month , amount)) in CHART_DATA.iter().enumerate() {
                        div {
                            key: "{month}",
                            class: "flex h-full flex-1 flex-col justify-end gap-2",
                            div {
                                "data-index": "{index}",
                                class: "data-[index=5]:bg-chart-6 min-h-2 rounded-lg data-[index=0]:bg-chart-1 data-[index=1]:bg-chart-2 data-[index=2]:bg-chart-3 data-[index=3]:bg-chart-4 data-[index=4]:bg-chart-5",
                                style: format!("height: {}%;", (amount / MAX_AMOUNT) * 100.0),
                            }
                            span { class: "text-center text-xs text-muted-foreground",
                                "{month}"
                            }
                        }
                    }
                }
            }
            CardContent {
                div { class: "grid w-full grid-cols-1 gap-3 xl:grid-cols-2",
                    Item {
                        variant: ItemVariant::Muted,
                        class: "flex-col items-stretch",
                        ItemContent { class: "gap-1",
                            ItemDescription { class: "text-xs font-medium tracking-wider text-muted-foreground uppercase",
                                "Upcoming"
                            }
                            span { class: "cn-font-heading text-base font-semibold", "May 2024" }
                            span { class: "text-sm text-muted-foreground", "Scheduled" }
                        }
                    }
                    Item {
                        variant: ItemVariant::Muted,
                        class: "hidden flex-col items-stretch xl:flex",
                        ItemContent { class: "gap-1",
                            ItemDescription { class: "text-xs font-medium tracking-wider text-muted-foreground uppercase",
                                "Savings Plan"
                            }
                            span { class: "cn-font-heading text-base font-semibold",
                                "Accelerated"
                            }
                            span { class: "text-sm text-muted-foreground", "Recurring" }
                        }
                    }
                }
            }
            CardFooter {
                Button { class: "w-full", "View Full Report" }
            }
        }
    }
}
