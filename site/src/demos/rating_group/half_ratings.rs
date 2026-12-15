use dioxus::prelude::*;
use shadcn_dioxus::RatingGroup;

#[component]
pub fn RatingGroupHalfRatings() -> Element {
    let mut rating = use_signal(|| 3.5_f64);
    let current = rating();

    rsx! {
        div { class: "flex flex-col items-center gap-2",
            RatingGroup::Root {
                value: Some(current),
                max: 5,
                allow_half: true,
                on_value_change: move |next: f64| rating.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "{current:.1} out of 5 stars"
            }
        }
    }
}
