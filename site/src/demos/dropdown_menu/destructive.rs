use dioxus::prelude::*;
use dioxus_icons::lucide::{Pencil, Share, Trash};
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu, DropdownMenuItemVariant};

#[component]
pub fn DropdownMenuDestructive() -> Element {
    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Actions"
                        }
                    }
                }),
            }
            DropdownMenu::Content {
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        Pencil { class: "size-4", "aria-hidden": "true" }
                        "Edit"
                    }
                    DropdownMenu::Item {
                        Share { class: "size-4", "aria-hidden": "true" }
                        "Share"
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        variant: DropdownMenuItemVariant::Destructive,
                        Trash { class: "size-4", "aria-hidden": "true" }
                        "Delete"
                    }
                }
            }
        }
    }
}
