use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Button, ButtonSize, ButtonVariant, DropdownMenu,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn AvatarDropdown() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "rounded-full",
                            attributes: attrs,
                            Avatar {
                                AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                                AvatarFallback { "CN" }
                            }
                        }
                    }
                }),
            }
            DropdownMenuContent { class: "w-32",
                DropdownMenuGroup {
                    DropdownMenuItem { "Profile" }
                    DropdownMenuItem { "Billing" }
                    DropdownMenuItem { "Settings" }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive, "Log out" }
                }
            }
        }
    }
}
