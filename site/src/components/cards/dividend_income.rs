use dioxus::prelude::*;
use shadcn_dioxus::icons::X;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardAction, CardContent, CardDescription, CardHeader,
    CardTitle, Item, ItemContent, ItemDescription, ItemGroup, ItemTitle, ItemVariant,
};

struct Holding {
    name: &'static str,
    shares: &'static str,
    data: [(&'static str, f64); 4],
}

const HOLDINGS: [Holding; 4] = [
    Holding {
        name: "Vanguard",
        shares: "450 Shares",
        data: [("Q1", 380.0), ("Q2", 420.0), ("Q3", 390.0), ("Q4", 652.0)],
    },
    Holding {
        name: "S&P 500 VOO",
        shares: "112 Shares",
        data: [("Q1", 180.0), ("Q2", 210.0), ("Q3", 320.0), ("Q4", 218.0)],
    },
    Holding {
        name: "Apple AAPL",
        shares: "85 Shares",
        data: [("Q1", 60.0), ("Q2", 70.0), ("Q3", 120.0), ("Q4", 90.0)],
    },
    Holding {
        name: "Realty Income",
        shares: "320 Shares",
        data: [("Q1", 240.0), ("Q2", 260.0), ("Q3", 280.0), ("Q4", 360.0)],
    },
];

#[component]
pub fn DividendIncome() -> Element {
    rsx! {
        Card {
            CardHeader { has_action: true, has_description: true,
                CardTitle { "Q2 Dividend Income" }
                CardDescription { "Quarterly dividend payouts across your portfolio holdings." }
                CardAction {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        class: "bg-muted",
                        "aria-label": "Dismiss dividend income",
                        X {}
                    }
                }
            }
            CardContent {
                ItemGroup {
                    for holding in HOLDINGS.iter() {
                        {
                            let max_dividend = holding
                                .data
                                .iter()
                                .map(|(_, value)| *value)
                                .fold(1.0_f64, f64::max);
                            rsx! {
                                Item {
                                    key: "{holding.name}",
                                    role: "listitem",
                                    variant: ItemVariant::Muted,
                                    ItemContent {
                                        ItemTitle { "{holding.name}" }
                                        ItemDescription { "{holding.shares}" }
                                    }
                                    div {
                                        class: "hidden h-8 w-24 items-end gap-1 md:flex",
                                        role: "img",
                                        "aria-label": "{holding.name} quarterly dividends",
                                        for (quarter , value) in holding.data.iter() {
                                            div {
                                                key: "{quarter}",
                                                class: "min-h-1 flex-1 rounded-t-sm bg-chart-2",
                                                style: format!("height: {}%;", (value / max_dividend) * 100.0),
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
    }
}
