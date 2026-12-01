use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Direction, DirectionProvider, use_direction};

#[component]
fn DirectionReadout() -> Element {
    let dir = use_direction(None);
    let dir_str = match dir {
        Direction::Ltr => "ltr",
        Direction::Rtl => "rtl",
    };

    rsx! {
        div {
            dir: dir_str,
            class: "rounded-md border bg-muted/40 p-3 text-sm",
            p {
                class: "font-medium",
                "Active direction: {dir_str}"
            }
            p {
                class: "text-muted-foreground",
                "Inline start and end alignment follow the active provider context."
            }
        }
    }
}

#[component]
pub fn DirectionDemo() -> Element {
    let mut dir = use_signal(|| Direction::Ltr);

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-3",
            div {
                class: "flex items-center gap-2",
                Button {
                    variant: if dir() == Direction::Ltr { ButtonVariant::Default } else { ButtonVariant::Outline },
                    size: ButtonSize::Sm,
                    on_press: move |_| dir.set(Direction::Ltr),
                    "LTR"
                }
                Button {
                    variant: if dir() == Direction::Rtl { ButtonVariant::Default } else { ButtonVariant::Outline },
                    size: ButtonSize::Sm,
                    on_press: move |_| dir.set(Direction::Rtl),
                    "RTL"
                }
            }
            DirectionProvider {
                direction: Some(dir()),
                DirectionReadout {}
            }
        }
    }
}
