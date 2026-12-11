use dioxus::prelude::*;
use dioxus_icons::lucide::Trash2;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogSize, AlertDialogTitle,
    AlertDialogTrigger, Button, ButtonVariant,
};

#[component]
pub fn AlertDialogDestructive() -> Element {
    rsx! {
        AlertDialog {
            AlertDialogTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Destructive,
                            attributes: attrs,
                            "Delete Chat"
                        }
                    }
                }),
            }
            AlertDialogContent { size: AlertDialogSize::Sm,
                AlertDialogHeader {
                    AlertDialogMedia {
                        class: "bg-destructive/10 text-destructive dark:bg-destructive/20 dark:text-destructive",
                        Trash2 { "aria-hidden": "true" }
                    }
                    AlertDialogTitle { "Delete chat?" }
                    AlertDialogDescription {
                        "This will permanently delete this chat conversation. View "
                        a { href: "#", "Settings" }
                        " delete any memories saved during this chat."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { variant: ButtonVariant::Outline, "Cancel" }
                    AlertDialogAction { variant: ButtonVariant::Destructive, "Delete" }
                }
            }
        }
    }
}
