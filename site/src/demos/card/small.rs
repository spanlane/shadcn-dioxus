use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronRight;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Card, CardSize};

#[component]
pub fn CardSmall() -> Element {
    rsx! {
        Card::Root {
            size: CardSize::Sm,
            has_footer: true,
            class: "mx-auto w-full max-w-xs",
            Card::Header {
                has_description: true,
                Card::Title { "Small Card" }
                Card::Description {
                    "This card uses the small size variant."
                }
            }
            Card::Content {
                ul { class: "grid gap-2 py-2 text-sm",
                    li { class: "flex gap-2",
                        ChevronRight { class: "mt-0.5 size-4 shrink-0 text-muted-foreground", "aria-hidden": "true" }
                        span { "Compact spacing with CardSize::Sm" }
                    }
                    li { class: "flex gap-2",
                        ChevronRight { class: "mt-0.5 size-4 shrink-0 text-muted-foreground", "aria-hidden": "true" }
                        span { "Ideal for dense sidebars and summaries" }
                    }
                }
            }
            Card::Footer {
                class: "flex-col gap-2",
                Button {
                    size: ButtonSize::Sm,
                    class: "w-full",
                    "Continue"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "w-full",
                    "Cancel"
                }
            }
        }
    }
}
