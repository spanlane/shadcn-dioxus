use dioxus::prelude::*;
use dioxus_icons::lucide::CircleFadingPlus;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogTitle, AlertDialogTrigger,
    Button, ButtonVariant,
};

#[component]
pub fn AlertDialogWithMedia() -> Element {
    rsx! {
        AlertDialog {
            AlertDialogTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Share Project"
                        }
                    }
                }),
            }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogMedia {
                        CircleFadingPlus { "aria-hidden": "true" }
                    }
                    AlertDialogTitle { "Share this project?" }
                    AlertDialogDescription {
                        "Anyone with the link will be able to view and edit this project."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction { "Share" }
                }
            }
        }
    }
}
