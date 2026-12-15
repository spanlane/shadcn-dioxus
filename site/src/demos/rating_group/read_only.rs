use dioxus::prelude::*;
use shadcn_dioxus::RatingGroup;

#[component]
pub fn RatingGroupReadOnly() -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5",
            RatingGroup::Root {
                value: Some(4.5),
                max: 5,
                allow_half: true,
                read_only: true,
            }
            span { class: "text-sm font-medium tabular-nums", "4.5" }
            span { class: "text-xs text-muted-foreground", "(128 reviews)" }
        }
    }
}
