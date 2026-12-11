use dioxus::prelude::*;
use dioxus_icons::lucide::Bluetooth;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogSize, AlertDialogTitle,
    AlertDialogTrigger, Button, ButtonVariant,
};

#[component]
pub fn AlertDialogSmallWithMedia() -> Element {
    rsx! {
        AlertDialog {
            AlertDialogTrigger {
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
            AlertDialogContent { size: AlertDialogSize::Sm,
                AlertDialogHeader {
                    AlertDialogMedia {
                        Bluetooth { "aria-hidden": "true" }
                    }
                    AlertDialogTitle { "Allow accessory to connect?" }
                    AlertDialogDescription {
                        "Do you want to allow the USB accessory to connect to this device?"
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Don't allow" }
                    AlertDialogAction { "Allow" }
                }
            }
        }
    }
}
