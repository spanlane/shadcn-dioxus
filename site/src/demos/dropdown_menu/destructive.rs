use dioxus::prelude::*;
use dioxus_icons::lucide::{Pencil, Share, Trash};
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuDestructive() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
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
            DropdownMenuContent {
                DropdownMenuGroup {
                    DropdownMenuItem {
                        Pencil { class: "size-4", "aria-hidden": "true" }
                        "Edit"
                    }
                    DropdownMenuItem {
                        Share { class: "size-4", "aria-hidden": "true" }
                        "Share"
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        Trash { class: "size-4", "aria-hidden": "true" }
                        "Delete"
                    }
                }
            }
        }
    }
}
