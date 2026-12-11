use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselApi, CarouselContent, CarouselItem, CarouselNext,
    CarouselPrevious,
};

#[component]
pub fn CarouselApiDemo() -> Element {
    let mut api = use_signal(|| None::<CarouselApi>);
    let mut current = use_signal(|| 1usize);
    let count = api().map(|a| a.slide_count()).unwrap_or(5);

    rsx! {
        div { class: "mx-auto max-w-[10rem] sm:max-w-xs",
            Carousel {
                class: "w-full max-w-xs",
                set_api: move |carousel_api: CarouselApi| {
                    current.set(carousel_api.selected_scroll_snap() + 1);
                    api.set(Some(carousel_api));
                },
                on_select: move |index: usize| current.set(index + 1),
                CarouselContent {
                    for index in 1..=5usize {
                        CarouselItem { key: "{index}",
                            Card { class: "m-px",
                                CardContent { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-4xl font-semibold", "{index}" }
                                }
                            }
                        }
                    }
                }
                CarouselPrevious {}
                CarouselNext {}
            }
            div { class: "py-2 text-center text-sm text-muted-foreground",
                "Slide {current} of {count}"
            }
        }
    }
}
