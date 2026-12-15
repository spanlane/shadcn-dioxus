use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use shadcn_dioxus::{
    Avatar, Button, ButtonVariant, DropdownMenu, DropdownMenuAlign, Item, ItemSize,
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
        DropdownMenu::Root {
            DropdownMenu::Trigger {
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
            DropdownMenu::Content {
                class: "w-48",
                align: DropdownMenuAlign::End,
                DropdownMenu::Group {
                    for person in PEOPLE {
                        DropdownMenu::Item {
                            key: "{person.username}",
                            Item::Root {
                                size: ItemSize::Xs,
                                class: "w-full p-2",
                                Item::Media {
                                    Avatar::Root {
                                        class: "size-[--spacing(6.5)]",
                                        Avatar::Image {
                                            src: person.avatar,
                                            alt: person.username,
                                            class: "grayscale",
                                        }
                                        Avatar::Fallback { "{person.initials}" }
                                    }
                                }
                                Item::Content {
                                    class: "gap-0",
                                    Item::Title { "{person.username}" }
                                    Item::Description {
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
