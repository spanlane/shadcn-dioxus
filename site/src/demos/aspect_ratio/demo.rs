use dioxus::prelude::*;
use shadcn_dioxus::AspectRatio;

const DEMO_IMAGE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1600 900'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0%25' y1='0%25' x2='100%25' y2='100%25'%3E%3Cstop offset='0%25' stop-color='%2318181b'/%3E%3Cstop offset='50%25' stop-color='%2352525b'/%3E%3Cstop offset='100%25' stop-color='%23e4e4e7'/%3E%3C/linearGradient%3E%3CradialGradient id='r' cx='32%25' cy='28%25' r='62%25'%3E%3Cstop offset='0%25' stop-color='%23ffffff' stop-opacity='0.35'/%3E%3Cstop offset='100%25' stop-color='%2318181b' stop-opacity='0'/%3E%3C/radialGradient%3E%3C/defs%3E%3Crect width='1600' height='900' fill='url(%23g)'/%3E%3Crect width='1600' height='900' fill='url(%23r)'/%3E%3Ccircle cx='1180' cy='240' r='260' fill='%23ffffff' fill-opacity='0.14'/%3E%3Cpath d='M0 680 Q 420 520 820 640 T 1600 580 L 1600 900 L 0 900 Z' fill='%2309090b' fill-opacity='0.35'/%3E%3C/svg%3E";

#[component]
pub fn AspectRatioDemo() -> Element {
    rsx! {
        div { class: "w-full max-w-sm",
            AspectRatio { ratio: 16.0 / 9.0, class: "rounded-lg bg-muted",
                img {
                    src: DEMO_IMAGE,
                    alt: "Monochrome landscape graphic",
                    class: "size-full rounded-lg object-cover grayscale dark:brightness-50",
                }
            }
        }
    }
}
