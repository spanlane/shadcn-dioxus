use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Item, ItemContent,
    ItemDescription, ItemFooter, ItemGroup, ItemVariant, Progress,
};

#[component]
pub fn SavingsTargets() -> Element {
    rsx! {
        Card {
            CardHeader { has_description: true,
                CardTitle { "Savings Targets" }
                CardDescription {
                    "Active milestones for 2024 across your portfolio. Monitor how close you are to each savings goal."
                }
            }
            CardContent {
                ItemGroup { class: "gap-3",
                    Item {
                        role: "listitem",
                        variant: ItemVariant::Muted,
                        class: "flex-col items-stretch",
                        ItemContent { class: "gap-3",
                            ItemDescription { class: "cn-font-heading text-xs font-medium tracking-wider text-muted-foreground uppercase",
                                "Retirement"
                            }
                            span { class: "text-3xl font-semibold tabular-nums", "$420,000" }
                            Progress {
                                value: Some(65.0),
                                "aria-label": "Retirement savings progress",
                            }
                        }
                        ItemFooter {
                            span { class: "text-sm text-muted-foreground", "65% achieved" }
                            span { class: "text-sm font-medium tabular-nums", "$273,000" }
                        }
                    }
                    Item {
                        role: "listitem",
                        variant: ItemVariant::Muted,
                        class: "flex-col items-stretch",
                        ItemContent { class: "gap-3",
                            ItemDescription { class: "cn-font-heading text-xs font-medium tracking-wider text-muted-foreground uppercase",
                                "Real Estate"
                            }
                            span { class: "text-3xl font-semibold tabular-nums", "$85,000" }
                            Progress {
                                value: Some(32.0),
                                "aria-label": "Real estate savings progress",
                            }
                        }
                        ItemFooter {
                            span { class: "text-sm text-muted-foreground", "32% achieved" }
                            span { class: "text-sm font-medium tabular-nums", "$27,200" }
                        }
                    }
                }
            }
            CardFooter {
                CardDescription { class: "text-center",
                    "You have not met your targets for this year."
                }
            }
        }
    }
}
