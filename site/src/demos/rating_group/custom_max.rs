use dioxus::prelude::*;
use shadcn_dioxus::RatingGroup;

#[component]
pub fn RatingGroupCustomMax() -> Element {
    let mut score = use_signal(|| 7.0_f64);
    let current = score();

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            RatingGroup::Root {
                value: Some(current),
                min: 1.0,
                max: 10,
                hover_preview: false,
                on_value_change: move |next: f64| score.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "Score (min 1, max 10, no hover preview): {current:.0} / 10"
            }
        }
    }
}
