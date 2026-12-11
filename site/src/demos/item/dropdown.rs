use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Button, ButtonVariant, DropdownMenu, DropdownMenuAlign,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger, Item,
    ItemContent, ItemDescription, ItemMedia, ItemSize, ItemTitle,
};

#[derive(Clone, Copy)]
struct Person {
    username: &'static str,
    initials: &'static str,
    avatar: &'static str,
    email: &'static str,
}

const PEOPLE: [Person; 3] = [
    Person {
        username: "shadcn",
        initials: "S",
        avatar: "https://github.com/shadcn.png",
        email: "shadcn@vercel.com",
    },
    Person {
        username: "maxleiter",
        initials: "M",
        avatar: "https://github.com/maxleiter.png",
        email: "maxleiter@vercel.com",
    },
    Person {
        username: "evilrabbit",
        initials: "E",
        avatar: "https://github.com/evilrabbit.png",
        email: "evilrabbit@vercel.com",
    },
];

#[component]
pub fn ItemDropdown() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Select"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                    }
                }),
            }
            DropdownMenuContent {
                class: "w-48",
                align: DropdownMenuAlign::End,
                DropdownMenuGroup {
                    for person in PEOPLE {
                        DropdownMenuItem {
                            key: "{person.username}",
                            Item {
                                size: ItemSize::Xs,
                                class: "w-full p-2",
                                ItemMedia {
                                    Avatar {
                                        class: "size-6",
                                        AvatarImage {
                                            src: person.avatar,
                                            alt: person.username,
                                            class: "grayscale",
                                        }
                                        AvatarFallback { "{person.initials}" }
                                    }
                                }
                                ItemContent {
                                    class: "gap-0",
                                    ItemTitle { "{person.username}" }
                                    ItemDescription {
                                        class: "leading-none",
                                        "{person.email}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
