use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious,
};

#[component]
pub fn CarouselDemo() -> Element {
    rsx! {
        Carousel { class: "w-full max-w-[12rem] sm:max-w-xs",
            CarouselContent {
                for index in 1..=5usize {
                    CarouselItem { key: "{index}",
                        div { class: "p-1",
                            Card {
                                CardContent { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-4xl font-semibold", "{index}" }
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
