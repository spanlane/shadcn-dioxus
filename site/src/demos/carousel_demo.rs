use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselApi, CarouselContent, CarouselItem, CarouselNext,
    CarouselPrevious,
};

#[component]
pub fn CarouselDemo() -> Element {
    let mut api = use_signal(|| None::<CarouselApi>);
    let mut current = use_signal(|| 1usize);

    rsx! {
        div {
            class: "mx-auto flex w-full max-w-xs flex-col items-center gap-2",
            Carousel {
                class: "w-full max-w-xs",
                set_api: move |carousel_api: CarouselApi| api.set(Some(carousel_api)),
                on_select: move |index: usize| current.set(index + 1),
                CarouselContent {
                    for index in 1..=5usize {
                        CarouselItem {
                            key: "{index}",
                            div {
                                class: "p-1",
                                Card {
                                    CardContent {
                                        class: "flex aspect-square items-center justify-center p-6",
                                        span {
                                            class: "text-4xl font-semibold",
                                            "{index}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                CarouselPrevious {}
                CarouselNext {}
            }
            div {
                class: "py-2 text-center text-sm text-muted-foreground",
                "Slide {current} of 5"
                if api().is_some() {
                    " · Ready"
                }
            }
        }
    }
}
