use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter,
    CardHeader, CardTitle, Field, FieldDescription, FieldGroup, FieldLabel, Progress, Select,
    SelectContent, SelectGroup, SelectItem, SelectItemData, SelectPosition, SelectTrigger,
    SelectValue, Textarea,
};

const CURRENCIES: &[(&str, &str)] = &[
    ("usd", "USD \u{2014} United States Dollar"),
    ("eur", "EUR \u{2014} Euro"),
    ("gbp", "GBP \u{2014} British Pound"),
    ("jpy", "JPY \u{2014} Japanese Yen"),
];

#[component]
pub fn PayoutThreshold() -> Element {
    let select_items: Vec<SelectItemData> = CURRENCIES
        .iter()
        .map(|(value, label)| SelectItemData::new(*value, *label, false))
        .collect();

    rsx! {
        Card {
            CardHeader {
                has_action: true,
                has_description: true,
                CardTitle { "Payout Threshold" }
                CardDescription {
                    "Set the minimum balance required before a payout is triggered."
                }
                CardAction {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        class: "bg-muted",
                        "aria-label": "Dismiss payout threshold",
                        X {}
                    }
                }
            }
            CardContent {
                FieldGroup {
                    Field {
                        FieldLabel {
                            r#for: "preferred-currency",
                            "Preferred Currency"
                        }
                        Select {
                            items: Some(select_items),
                            default_value: "usd",
                            SelectTrigger {
                                id: "preferred-currency",
                                class: "w-full",
                                SelectValue {}
                            }
                            SelectContent {
                                position: SelectPosition::Popper,
                                same_width: true,
                                SelectGroup {
                                    for (value, label) in CURRENCIES {
                                        SelectItem {
                                            key: "{value}",
                                            value: *value,
                                            text: *label,
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Field {
                        div {
                            class: "flex items-baseline justify-between",
                            FieldLabel {
                                id: "min-payout-label",
                                "Minimum Payout Amount"
                            }
                            span {
                                class: "text-2xl font-semibold tabular-nums",
                                "$2500.00"
                            }
                        }
                        Progress {
                            value: Some(25.0),
                            "aria-labelledby": "min-payout-label",
                            "aria-valuetext": "$2,500 of $10,000",
                        }
                        div {
                            class: "flex items-center justify-between",
                            FieldDescription { "$50 (MIN)" }
                            FieldDescription { "$10,000 (MAX)" }
                        }
                    }
                    Field {
                        FieldLabel {
                            r#for: "payout-notes",
                            "Notes"
                        }
                        Textarea {
                            id: "payout-notes",
                            placeholder: "Add any notes for this payout configuration...",
                            class: "min-h-[100px]",
                        }
                    }
                }
            }
            CardFooter {
                Button {
                    class: "w-full",
                    "Save Threshold"
                }
            }
        }
    }
}
