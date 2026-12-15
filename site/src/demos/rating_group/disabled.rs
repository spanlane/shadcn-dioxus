use dioxus::prelude::*;
use shadcn_dioxus::RatingGroup;

#[component]
pub fn RatingGroupDisabled() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-2",
            RatingGroup::Root {
                default_value: Some(3.0),
                max: 5,
                disabled: true,
            }
            p { class: "text-xs text-muted-foreground",
                "Rating input is disabled."
            }
        }
    }
}
