use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Checkbox,
    CheckedState, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldOrientation,
};

struct NotificationOption {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    default_checked: CheckedState,
}

const NOTIFICATIONS: &[NotificationOption] = &[
    NotificationOption {
        id: "transactions",
        label: "Transaction alerts",
        description: "Deposits, withdrawals, and transfers.",
        default_checked: CheckedState::Checked,
    },
    NotificationOption {
        id: "security",
        label: "Security alerts",
        description: "Login attempts and account changes.",
        default_checked: CheckedState::Checked,
    },
    NotificationOption {
        id: "goals",
        label: "Goal milestones",
        description: "Updates at 25%, 50%, 75%, and 100%.",
        default_checked: CheckedState::Unchecked,
    },
    NotificationOption {
        id: "market",
        label: "Market updates",
        description: "Daily portfolio summary and price alerts.",
        default_checked: CheckedState::Unchecked,
    },
];

#[component]
pub fn NotificationSettings() -> Element {
    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Notifications" }
                CardDescription {
                    "Choose which email and push alerts you want to receive."
                }
            }
            CardContent {
                FieldGroup {
                    for option in NOTIFICATIONS {
                        Field {
                            key: "{option.id}",
                            orientation: FieldOrientation::Horizontal,
                            has_content: true,
                            Checkbox {
                                id: format!("notify-{}", option.id),
                                default_checked: option.default_checked,
                            }
                            FieldContent {
                                FieldLabel {
                                    r#for: format!("notify-{}", option.id),
                                    "{option.label}"
                                }
                                FieldDescription { "{option.description}" }
                            }
                        }
                    }
                }
            }
            CardFooter {
                Button {
                    class: "w-full",
                    "Save Preferences"
                }
            }
        }
    }
}
