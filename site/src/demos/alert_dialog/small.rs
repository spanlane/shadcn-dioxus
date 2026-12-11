use dioxus::prelude::*;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogSize, AlertDialogTitle, AlertDialogTrigger,
    Button, ButtonVariant,
};

#[component]
pub fn AlertDialogSmall() -> Element {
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
