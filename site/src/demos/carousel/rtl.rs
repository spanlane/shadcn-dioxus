use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselOptions,
    CarouselPrevious,
};

use crate::components::language_selector::{Language, use_current_language};

fn format_slide_number(index: usize, lang: Language) -> String {
    if lang != Language::Ar {
        return index.to_string();
    }
    const ARABIC_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
    index
        .to_string()
        .chars()
        .map(|ch| {
            ch.to_digit(10)
                .map(|d| ARABIC_DIGITS[d as usize])
                .unwrap_or(ch)
        })
        .collect()
}

#[component]
pub fn CarouselRtl() -> Element {
    let lang = use_current_language(Language::Ar);

    rsx! {
        Carousel {
            dir: Some(lang.dir()),
            opts: Some(CarouselOptions::new().with_direction(lang.dir())),
            class: "w-full max-w-[12rem] sm:max-w-xs",
            CarouselContent {
                for index in 1..=5usize {
                    CarouselItem { key: "{index}",
                        div { class: "p-1",
                            Card {
                                CardContent { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-4xl font-semibold",
                                        "{format_slide_number(index, lang)}"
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
    }
}
