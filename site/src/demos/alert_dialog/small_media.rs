use dioxus::prelude::*;
use dioxus_icons::lucide::Bluetooth;
use shadcn_dioxus::{AlertDialog, AlertDialogSize, Button, ButtonVariant};

#[component]
pub fn AlertDialogSmallWithMedia() -> Element {
    rsx! {
        AlertDialog::Root {
            AlertDialog::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Show Dialog"
                        }
                    }
                }),
            }
            AlertDialog::Content { size: AlertDialogSize::Sm,
                AlertDialog::Header {
                    AlertDialog::Media {
                        Bluetooth { "aria-hidden": "true" }
                    }
                    AlertDialog::Title { "Allow accessory to connect?" }
                    AlertDialog::Description {
                        "Do you want to allow the USB accessory to connect to this device?"
                    }
                }
                AlertDialog::Footer {
                    AlertDialog::Cancel { "Don't allow" }
                    AlertDialog::Action { "Allow" }
                }
            }
        }
    }
}
