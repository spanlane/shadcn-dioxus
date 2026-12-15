use dioxus::prelude::*;
use shadcn_dioxus::{AlertDialog, Button, ButtonVariant};

#[component]
pub fn AlertDialogBasic() -> Element {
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
            AlertDialog::Content {
                AlertDialog::Header {
                    AlertDialog::Title { "Are you absolutely sure?" }
                    AlertDialog::Description {
                        "This action cannot be undone. This will permanently delete your account and remove your data from our servers."
                    }
                }
                AlertDialog::Footer {
                    AlertDialog::Cancel { "Cancel" }
                    AlertDialog::Action { "Continue" }
                }
            }
        }
    }
}
