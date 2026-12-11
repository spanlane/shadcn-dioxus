use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselAlign, CarouselContent, CarouselItem, CarouselNext,
    CarouselOptions, CarouselOrientation, CarouselPrevious,
};

#[component]
pub fn CarouselOrientationDemo() -> Element {
    rsx! {
        Carousel {
            opts: Some(CarouselOptions::new().with_align(CarouselAlign::Start)),
            orientation: Some(CarouselOrientation::Vertical),
            class: "w-full max-w-xs",
            CarouselContent { class: "-mt-1 h-[270px]",
                for index in 1..=5usize {
                    CarouselItem {
                        key: "{index}",
                        class: "basis-1/2 pt-1",
                        div { class: "p-1",
                            Card {
                                CardContent { class: "flex items-center justify-center p-6",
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
