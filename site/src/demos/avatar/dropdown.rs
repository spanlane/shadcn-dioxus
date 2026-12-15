use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuItemVariant,
};

#[component]
pub fn AvatarDropdown() -> Element {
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
                                Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                                Avatar::Fallback { "CN" }
                            }
                        }
                    }
                }),
            }
            DropdownMenu::Content { class: "w-32",
                DropdownMenu::Group {
                    DropdownMenu::Item { "Profile" }
                    DropdownMenu::Item { "Billing" }
                    DropdownMenu::Item { "Settings" }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item { variant: DropdownMenuItemVariant::Destructive, "Log out" }
                }
            }
        }
    }
}
