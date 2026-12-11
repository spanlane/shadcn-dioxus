use dioxus::prelude::*;
use shadcn_dioxus::Badge;
use shadcn_dioxus::icons::ArrowUpRight;

#[component]
pub fn BadgeAsLink() -> Element {
    rsx! {
        Badge {
            icon_end: true,
            child: Callback::new(move |attrs: Vec<Attribute>| {
                rsx! {
                    a { href: "#link", ..attrs,
                        "Open Link"
                        ArrowUpRight { class: "size-3", "data-icon": "inline-end" }
                    }
                }
            }),
        }
    }
}
