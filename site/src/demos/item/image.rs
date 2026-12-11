use dioxus::prelude::*;
use shadcn_dioxus::{
    Item, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemMediaVariant, ItemSize,
    ItemTitle, ItemVariant,
};

#[derive(Clone, Copy)]
struct Song {
    title: &'static str,
    artist: &'static str,
    album: &'static str,
    duration: &'static str,
}

const SONGS: [Song; 3] = [
    Song {
        title: "Midnight City Lights",
        artist: "Neon Dreams",
        album: "Electric Nights",
        duration: "3:45",
    },
    Song {
        title: "Coffee Shop Conversations",
        artist: "The Morning Brew",
        album: "Urban Stories",
        duration: "4:05",
    },
    Song {
        title: "Digital Rain",
        artist: "Cyber Symphony",
        album: "Binary Beats",
        duration: "3:30",
    },
];

#[component]
pub fn ItemImage() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            ItemGroup {
                size: Some(ItemSize::Default),
                for song in SONGS {
                    Item {
                        key: "{song.title}",
                        variant: ItemVariant::Outline,
                        role: "listitem",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let img_src = format!("https://avatar.vercel.sh/{}", song.title);
                            rsx! {
                                a {
                                    href: "#",
                                    ..attrs,
                                    ItemMedia {
                                        variant: ItemMediaVariant::Image,
                                        img {
                                            src: "{img_src}",
                                            alt: "{song.title}",
                                            width: "32",
                                            height: "32",
                                            class: "size-full object-cover grayscale",
                                        }
                                    }
                                    ItemContent {
                                        ItemTitle {
                                            class: "line-clamp-1",
                                            "{song.title} - "
                                            span { class: "text-muted-foreground", "{song.album}" }
                                        }
                                        ItemDescription { "{song.artist}" }
                                    }
                                    ItemContent {
                                        class: "flex-none text-center",
                                        ItemDescription { "{song.duration}" }
                                    }
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
