use dioxus::prelude::*;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger, Button,
    ButtonVariant,
};

#[component]
pub fn AlertDialogDemo() -> Element {
    let mut last_action = use_signal(|| "No action taken yet.".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            AlertDialog {
                AlertDialogTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "Delete Account"
                            }
                        }
                    }),
                }
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle { "Are you absolutely sure?" }
                        AlertDialogDescription {
                            "This action cannot be undone. This will permanently delete your account and remove your data from our servers."
                        }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel {
                            on_click: move |_evt: MouseEvent| {
                                last_action.set("Deletion cancelled.".to_string());
                            },
                            "Cancel"
                        }
                        AlertDialogAction {
                            variant: ButtonVariant::Destructive,
                            on_click: move |_evt: MouseEvent| {
                                last_action.set("Account deletion confirmed.".to_string());
                            },
                            "Continue"
                        }
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "{last_action}"
            }
        }
    }
}
