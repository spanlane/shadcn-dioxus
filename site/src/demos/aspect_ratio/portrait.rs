use dioxus::prelude::*;
use shadcn_dioxus::AspectRatio;

const PORTRAIT_IMAGE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 900 1600'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0%25' y1='0%25' x2='100%25' y2='100%25'%3E%3Cstop offset='0%25' stop-color='%2318181b'/%3E%3Cstop offset='50%25' stop-color='%2352525b'/%3E%3Cstop offset='100%25' stop-color='%23d4d4d8'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='900' height='1600' fill='url(%23g)'/%3E%3Ccircle cx='610' cy='420' r='220' fill='%23ffffff' fill-opacity='0.16'/%3E%3Cpath d='M0 1120 Q 320 940 580 1080 T 900 1020 L 900 1600 L 0 1600 Z' fill='%2309090b' fill-opacity='0.38'/%3E%3C/svg%3E";

#[component]
pub fn AspectRatioPortrait() -> Element {
    rsx! {
        div { class: "w-full max-w-[10rem]",
            AspectRatio { ratio: 9.0 / 16.0, class: "rounded-lg bg-muted",
                img {
                    src: PORTRAIT_IMAGE,
                    alt: "Portrait monochrome artwork",
                    class: "size-full rounded-lg object-cover grayscale dark:brightness-50",
                }
            }
        }
    }
}
