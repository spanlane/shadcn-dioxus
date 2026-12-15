use dioxus::prelude::*;
use shadcn_dioxus::icons::{Star, StarHalf};
use shadcn_dioxus::{RatingGroup, RatingGroupItemData, RatingGroupItemState};

fn render_sized_stars(icon_size: &'static str) -> Callback<Vec<RatingGroupItemData>, Element> {
    Callback::new(move |items: Vec<RatingGroupItemData>| {
        rsx! {
            for item in items {
                RatingGroup::Item { key: "{item.index}", index: item.index,
                    match item.state {
                        RatingGroupItemState::Active => rsx! {
                            Star { class: "{icon_size} fill-current text-primary" }
                        },
                        RatingGroupItemState::Partial => rsx! {
                            span { class: "relative inline-flex {icon_size} items-center justify-center",
                                Star { class: "{icon_size} text-muted-foreground/40" }
                                StarHalf { class: "cn-rtl-flip absolute inset-0 {icon_size} fill-current text-primary" }
                            }
                        },
                        RatingGroupItemState::Inactive => rsx! {
                            Star { class: "{icon_size} text-muted-foreground/40" }
                        },
                    }
                }
            }
        }
    })
}

#[component]
pub fn RatingGroupSizes() -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-4",
            div { class: "flex items-center gap-3",
                span { class: "w-16 text-xs text-muted-foreground", "Small" }
                RatingGroup::Root {
                    default_value: Some(3.5),
                    max: 5,
                    allow_half: true,
                    render_items: Some(render_sized_stars("size-4")),
                }
            }
            div { class: "flex items-center gap-3",
                span { class: "w-16 text-xs text-muted-foreground", "Default" }
                RatingGroup::Root {
                    default_value: Some(3.5),
                    max: 5,
                    allow_half: true,
                }
            }
            div { class: "flex items-center gap-3",
                span { class: "w-16 text-xs text-muted-foreground", "Large" }
                RatingGroup::Root {
                    default_value: Some(3.5),
                    max: 5,
                    allow_half: true,
                    class: "gap-1.5",
                    render_items: Some(render_sized_stars("size-7")),
                }
            }
        }
    }
}
