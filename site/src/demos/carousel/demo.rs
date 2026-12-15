use dioxus::prelude::*;
use shadcn_dioxus::{Card, Carousel};

#[component]
pub fn CarouselDemo() -> Element {
    rsx! {
        Carousel::Root { class: "w-full max-w-[12rem] sm:max-w-xs",
            Carousel::Content {
                for index in 1..=5usize {
                    Carousel::Item { key: "{index}",
                        div { class: "p-1",
                            Card::Root {
                                Card::Content { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-4xl font-semibold", "{index}" }
                                }
                            }
                        }
                    }
                }
            }
            Carousel::Previous {}
            Carousel::Next {}
        }
    }
}
