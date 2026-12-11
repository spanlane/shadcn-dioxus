use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious,
};

#[component]
pub fn CarouselSpacing() -> Element {
    rsx! {
        Carousel { class: "w-full max-w-[12rem] sm:max-w-xs md:max-w-sm",
            CarouselContent { class: "-ms-1",
                for index in 1..=5usize {
                    CarouselItem {
                        key: "{index}",
                        class: "basis-1/2 ps-1 lg:basis-1/3",
                        div { class: "p-1",
                            Card {
                                CardContent { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-2xl font-semibold", "{index}" }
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
