use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, RatingGroup};

#[component]
pub fn RatingGroupDemo() -> Element {
    let mut rating = use_signal(|| 3.5_f64);
    let mut allow_half = use_signal(|| true);

    let current = rating();
    let half_enabled = allow_half();

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            RatingGroup::Root {
                value: Some(current),
                max: 5,
                allow_half: half_enabled,
                on_value_change: move |next: f64| rating.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                if half_enabled {
                    "Rating: {current:.1} / 5"
                } else {
                    "Rating: {current:.0} / 5"
                }
            }
            div { class: "flex items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_press: move |_| {
                        let next = !allow_half();
                        allow_half.set(next);
                        if !next {
                            rating.set(rating().round());
                        }
                    },
                    if half_enabled {
                        "Half stars: On"
                    } else {
                        "Half stars: Off"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_press: move |_| {
                        let default_rating = if allow_half() { 3.5 } else { 4.0 };
                        rating.set(default_rating);
                    },
                    "Reset"
                }
            }
        }
    }
}
