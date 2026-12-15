use dioxus::prelude::*;
use shadcn_dioxus::{Card, Carousel, CarouselAlign, CarouselOptions, CarouselOrientation};

#[component]
pub fn CarouselOrientationDemo() -> Element {
    rsx! {
        Carousel::Root {
            opts: Some(CarouselOptions::new().with_align(CarouselAlign::Start)),
            orientation: Some(CarouselOrientation::Vertical),
            class: "w-full max-w-xs",
            Carousel::Content { class: "-mt-1 h-[270px]",
                for index in 1..=5usize {
                    Carousel::Item {
                        key: "{index}",
                        class: "basis-1/2 pt-1",
                        div { class: "p-1",
                            Card::Root {
                                Card::Content { class: "flex items-center justify-center p-6",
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
