use dioxus::prelude::*;
use dioxus_icons::lucide::CircleFadingPlus;
use shadcn_dioxus::{AlertDialog, Button, ButtonVariant};

#[component]
pub fn AlertDialogWithMedia() -> Element {
    rsx! {
        AlertDialog::Root {
            AlertDialog::Trigger {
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
            AlertDialog::Content {
                AlertDialog::Header {
                    AlertDialog::Media {
                        CircleFadingPlus { "aria-hidden": "true" }
                    }
                    AlertDialog::Title { "Share this project?" }
                    AlertDialog::Description {
                        "Anyone with the link will be able to view and edit this project."
                    }
                }
                AlertDialog::Footer {
                    AlertDialog::Cancel { "Cancel" }
                    AlertDialog::Action { "Share" }
                }
            }
        }
    }
}
