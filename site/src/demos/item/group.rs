use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{Avatar, Button, ButtonSize, ButtonVariant, Item, ItemSize, ItemVariant};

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
pub fn ItemGroupExample() -> Element {
    rsx! {
        Item::Group {
            size: Some(ItemSize::Default),
            class: "max-w-sm",
            for person in PEOPLE {
                Item::Root {
                    key: "{person.username}",
                    variant: ItemVariant::Outline,
                    Item::Media {
                        Avatar::Root {
                            Avatar::Image {
                                src: person.avatar,
                                alt: person.username,
                                class: "grayscale",
                            }
                            Avatar::Fallback { "{person.initials}" }
                        }
                    }
                    Item::Content {
                        class: "gap-1",
                        Item::Title { "{person.username}" }
                        Item::Description { "{person.email}" }
                    }
                    Item::Actions {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "rounded-full",
                            "aria-label": "Add {person.username}",
                            Plus { class: "size-4", "aria-hidden": "true" }
                        }
                    }
                }
            }
        }
    }
}
