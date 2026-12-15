use dioxus::prelude::*;
use shadcn_dioxus::{Card, Carousel, CarouselAlign, CarouselOptions};

#[component]
pub fn CarouselSize() -> Element {
    rsx! {
        Carousel::Root {
            opts: Some(CarouselOptions::new().with_align(CarouselAlign::Start)),
            class: "w-full max-w-[12rem] sm:max-w-xs md:max-w-sm",
            Carousel::Content {
                for index in 1..=5usize {
                    Carousel::Item {
                        key: "{index}",
                        class: "basis-1/2 lg:basis-1/3",
                        div { class: "p-1",
                            Card::Root {
                                Card::Content { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-3xl font-semibold", "{index}" }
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
