use dioxus::prelude::*;
use dioxus_icons::lucide::Trash2;
use shadcn_dioxus::{AlertDialog, AlertDialogSize, Button, ButtonVariant};

#[component]
pub fn AlertDialogDestructive() -> Element {
    rsx! {
        AlertDialog::Root {
            AlertDialog::Trigger {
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
            AlertDialog::Content { size: AlertDialogSize::Sm,
                AlertDialog::Header {
                    AlertDialog::Media {
                        class: "bg-destructive/10 text-destructive dark:bg-destructive/20 dark:text-destructive",
                        Trash2 { "aria-hidden": "true" }
                    }
                    AlertDialog::Title { "Delete chat?" }
                    AlertDialog::Description {
                        "This will permanently delete this chat conversation. View "
                        a { href: "#", "Settings" }
                        " delete any memories saved during this chat."
                    }
                }
                AlertDialog::Footer {
                    AlertDialog::Cancel { variant: ButtonVariant::Outline, "Cancel" }
                    AlertDialog::Action { variant: ButtonVariant::Destructive, "Delete" }
                }
            }
        }
    }
}
