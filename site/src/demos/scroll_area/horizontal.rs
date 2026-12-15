use dioxus::prelude::*;
use shadcn_dioxus::{ScrollArea, ScrollAreaOrientation};

struct Artwork {
    artist: &'static str,
    art: &'static str,
}

const WORKS: &[Artwork] = &[
    Artwork {
        artist: "Ornella Binni",
        art: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 300 400'%3E%3Cdefs%3E%3ClinearGradient id='g1' x1='0%25' y1='0%25' x2='100%25' y2='100%25'%3E%3Cstop offset='0%25' stop-color='%230f172a'/%3E%3Cstop offset='55%25' stop-color='%23334155'/%3E%3Cstop offset='100%25' stop-color='%23cbd5e1'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='300' height='400' fill='url(%23g1)'/%3E%3Ccircle cx='215' cy='115' r='52' fill='%23f8fafc' fill-opacity='0.22'/%3E%3Cpath d='M0 295 Q 90 235 170 270 T 300 245 L 300 400 L 0 400 Z' fill='%23020617' fill-opacity='0.45'/%3E%3C/svg%3E",
    },
    Artwork {
        artist: "Tom Byrom",
        art: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 300 400'%3E%3Cdefs%3E%3ClinearGradient id='g2' x1='0%25' y1='0%25' x2='100%25' y2='100%25'%3E%3Cstop offset='0%25' stop-color='%231e293b'/%3E%3Cstop offset='50%25' stop-color='%23475569'/%3E%3Cstop offset='100%25' stop-color='%23e2e8f0'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='300' height='400' fill='url(%23g2)'/%3E%3Ccircle cx='95' cy='130' r='64' fill='%23ffffff' fill-opacity='0.18'/%3E%3Cpath d='M0 260 L 125 190 L 220 250 L 300 205 L 300 400 L 0 400 Z' fill='%230f172a' fill-opacity='0.5'/%3E%3C/svg%3E",
    },
    Artwork {
        artist: "Vladimir Malyavko",
        art: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 300 400'%3E%3Cdefs%3E%3ClinearGradient id='g3' x1='0%25' y1='0%25' x2='0%25' y2='100%25'%3E%3Cstop offset='0%25' stop-color='%2318181b'/%3E%3Cstop offset='50%25' stop-color='%2352525b'/%3E%3Cstop offset='100%25' stop-color='%23d4d4d8'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='300' height='400' fill='url(%23g3)'/%3E%3Ccircle cx='150' cy='150' r='70' fill='%23fafafa' fill-opacity='0.16'/%3E%3Cpath d='M0 310 Q 150 245 300 305 L 300 400 L 0 400 Z' fill='%2309090b' fill-opacity='0.5'/%3E%3C/svg%3E",
    },
];

#[component]
pub fn ScrollAreaHorizontal() -> Element {
    rsx! {
        ScrollArea::Root {
            orientation: ScrollAreaOrientation::Horizontal,
            class: "w-96 rounded-md border whitespace-nowrap",
            div { class: "flex w-max gap-4 p-4",
                for artwork in WORKS {
                    figure { key: "{artwork.artist}", class: "shrink-0",
                        div { class: "overflow-hidden rounded-md",
                            img {
                                src: "{artwork.art}",
                                alt: "Photo by {artwork.artist}",
                                class: "aspect-[3/4] h-fit w-fit object-cover",
                            }
                        }
                        figcaption { class: "pt-2 text-xs text-muted-foreground",
                            "Photo by "
                            span { class: "font-semibold text-foreground",
                                "{artwork.artist}"
                            }
                        }
                    }
                }
            }
        }
    }
}
