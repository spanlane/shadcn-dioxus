use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, BadgeVariant, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
    Item, ItemContent, ItemVariant, Separator,
};

#[component]
pub fn ClaimableBalance() -> Element {
    rsx! {
        Card {
            CardHeader { has_description: true,
                CardDescription { "Claimable Balance" }
                CardTitle { class: "text-4xl tabular-nums", "$1,211.29" }
                Badge { variant: BadgeVariant::Outline,
                    span { class: "size-2 rounded-full bg-yellow-500" }
                    "Pending Setup"
                }
            }
            CardContent { class: "flex flex-1 flex-col justify-end",
                Item {
                    variant: ItemVariant::Muted,
                    class: "flex-col items-stretch",
                    ItemContent { class: "gap-3",
                        div { class: "flex items-center justify-between",
                            span { class: "text-sm text-muted-foreground", "Net Royalties" }
                            span { class: "text-sm font-medium tabular-nums", "$1,248.75" }
                        }
                        div { class: "flex items-center justify-between",
                            span { class: "text-sm text-muted-foreground", "Processing Fee" }
                            span { class: "text-sm font-medium tabular-nums", "-$37.46" }
                        }
                        Separator {}
                        div { class: "flex items-center justify-between",
                            span { class: "text-sm text-muted-foreground",
                                "Total Ready to Claim"
                            }
                            span { class: "text-sm font-semibold tabular-nums",
                                "$1,211.29 USD"
                            }
                        }
                    }
                }
            }
            CardFooter {
                CardDescription {
                    "Once your bank is connected, balances over $10.00 are automatically eligible for monthly distribution on the 15th of each month."
                }
            }
        }
    }
}
