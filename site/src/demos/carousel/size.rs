use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselAlign, CarouselContent, CarouselItem, CarouselNext,
    CarouselOptions, CarouselPrevious,
};

#[component]
pub fn CarouselSize() -> Element {
    rsx! {
        Carousel {
            opts: Some(CarouselOptions::new().with_align(CarouselAlign::Start)),
            class: "w-full max-w-[12rem] sm:max-w-xs md:max-w-sm",
            CarouselContent {
                for index in 1..=5usize {
                    CarouselItem {
                        key: "{index}",
                        class: "basis-1/2 lg:basis-1/3",
                        div { class: "p-1",
                            Card {
                                CardContent { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-3xl font-semibold", "{index}" }
                                }
                            }
                        }
                    }
                }
            }
            CarouselPrevious {}
            CarouselNext {}
        }
    }
}
