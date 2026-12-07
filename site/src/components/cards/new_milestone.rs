use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
    Field, FieldGroup, FieldLabel, Input,
};

#[component]
pub fn NewMilestone() -> Element {
    let mut goal_name = use_signal(String::new);
    let mut target_amount = use_signal(|| "$15,000".to_string());
    let mut target_date = use_signal(|| "Dec 2025".to_string());

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Set a new milestone" }
                CardDescription {
                    "Define your financial target and we'll help you pace your savings."
                }
            }
            CardContent {
                FieldGroup {
                    Field {
                        FieldLabel {
                            r#for: "goal-name",
                            "Goal Name"
                        }
                        Input {
                            id: "goal-name",
                            placeholder: "e.g. New Car, Home Downpayment",
                            value: "{goal_name}",
                            oninput: move |evt: FormEvent| goal_name.set(evt.value()),
                        }
                    }
                    div {
                        class: "grid grid-cols-2 gap-3",
                        Field {
                            FieldLabel {
                                r#for: "target-amount",
                                "Target Amount"
                            }
                            Input {
                                id: "target-amount",
                                value: "{target_amount}",
                                oninput: move |evt: FormEvent| target_amount.set(evt.value()),
                            }
                        }
                        Field {
                            FieldLabel {
                                r#for: "target-date",
                                "Target Date"
                            }
                            Input {
                                id: "target-date",
                                value: "{target_date}",
                                oninput: move |evt: FormEvent| target_date.set(evt.value()),
                            }
                        }
                    }
                }
            }
            CardFooter {
                class: "flex-col gap-2",
                Button {
                    class: "w-full",
                    "Create Goal"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-full",
                    "Cancel"
                }
            }
        }
    }
}
