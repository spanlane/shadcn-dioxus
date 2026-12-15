use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, Bell, CreditCard, LogOut};
use shadcn_dioxus::{Avatar, Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign};

#[component]
pub fn DropdownMenuAvatar() -> Element {
    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "rounded-full",
                            attributes: attrs,
                            Avatar::Root {
                                Avatar::Image { src: "https://github.com/shadcn.png", alt: "shadcn" }
                                Avatar::Fallback { "LR" }
                            }
                        }
                    }
                }),
            }
            DropdownMenu::Content {
                align: DropdownMenuAlign::End,
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        BadgeCheck { class: "size-4", "aria-hidden": "true" }
                        "Account"
                    }
                    DropdownMenu::Item {
                        CreditCard { class: "size-4", "aria-hidden": "true" }
                        "Billing"
                    }
                    DropdownMenu::Item {
                        Bell { class: "size-4", "aria-hidden": "true" }
                        "Notifications"
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Item {
                    LogOut { class: "size-4", "aria-hidden": "true" }
                    "Sign Out"
                }
            }
        }
    }
}
