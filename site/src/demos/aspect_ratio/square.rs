use dioxus::prelude::*;
use shadcn_dioxus::AspectRatio;

const SQUARE_IMAGE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 900 900'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0%25' y1='0%25' x2='100%25' y2='100%25'%3E%3Cstop offset='0%25' stop-color='%2327272a'/%3E%3Cstop offset='55%25' stop-color='%2371717a'/%3E%3Cstop offset='100%25' stop-color='%23f4f4f5'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='900' height='900' fill='url(%23g)'/%3E%3Ccircle cx='620' cy='280' r='210' fill='%23ffffff' fill-opacity='0.18'/%3E%3Cpath d='M0 640 Q 280 510 540 620 T 900 560 L 900 900 L 0 900 Z' fill='%2309090b' fill-opacity='0.32'/%3E%3C/svg%3E";

#[component]
pub fn AspectRatioSquare() -> Element {
    rsx! {
        div { class: "w-full max-w-[12rem]",
            AspectRatio { ratio: 1.0, class: "rounded-lg bg-muted",
                img {
                    src: SQUARE_IMAGE,
                    alt: "Square monochrome artwork",
                    class: "size-full rounded-lg object-cover grayscale dark:brightness-50",
                }
            }
        }
    }
}
