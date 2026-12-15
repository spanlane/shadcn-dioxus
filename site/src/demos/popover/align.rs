use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Popover, PopoverAlign};

#[component]
pub fn PopoverAlignDemo() -> Element {
    let items = [
        ("start", "Start", PopoverAlign::Start, "Aligned to start"),
        (
            "center",
            "Center",
            PopoverAlign::Center,
            "Aligned to center",
        ),
        ("end", "End", PopoverAlign::End, "Aligned to end"),
    ];

    rsx! {
        div { class: "flex gap-6",
            for (key, label, align, body) in items {
                Popover::Root { key: "{key}",
                    Popover::Trigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    attributes: attrs,
                                    "{label}"
                                }
                            }
                        }),
                    }
                    Popover::Content { align, class: "w-40", "{body}" }
                }
            }
        }
    }
}
