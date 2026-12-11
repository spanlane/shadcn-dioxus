use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, Bell, CreditCard, LogOut};
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Button, ButtonSize, ButtonVariant, DropdownMenu,
    DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuAvatar() -> Element {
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
                                AvatarImage { src: "https://github.com/shadcn.png", alt: "shadcn" }
                                AvatarFallback { "LR" }
                            }
                        }
                    }
                }),
            }
            DropdownMenuContent {
                align: DropdownMenuAlign::End,
                DropdownMenuGroup {
                    DropdownMenuItem {
                        BadgeCheck { class: "size-4", "aria-hidden": "true" }
                        "Account"
                    }
                    DropdownMenuItem {
                        CreditCard { class: "size-4", "aria-hidden": "true" }
                        "Billing"
                    }
                    DropdownMenuItem {
                        Bell { class: "size-4", "aria-hidden": "true" }
                        "Notifications"
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    LogOut { class: "size-4", "aria-hidden": "true" }
                    "Sign Out"
                }
            }
        }
    }
}
