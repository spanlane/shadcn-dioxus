use dioxus::prelude::*;
use shadcn_dioxus::icons::{ChevronLeft, ChevronRight, MoreHorizontal};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonGroupOrientation, ButtonGroupSeparator, ButtonGroupText, ButtonSize,
    ButtonVariant,
};

#[component]
pub fn ButtonGroupDemo() -> Element {
    let mut page = use_signal(|| 1u32);

    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            ButtonGroup {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Previous page",
                    on_press: move |_| page.set(page().saturating_sub(1).max(1)),
                    ChevronLeft {}
                }
                ButtonGroupText {
                    outlined: true,
                    class: "px-3 text-sm",
                    "Page {page}"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Next page",
                    on_press: move |_| page.set(page() + 1),
                    ChevronRight {}
                }
            }
            div {
                class: "flex items-center gap-4",
                ButtonGroup {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Archive"
                    }
                    ButtonGroupSeparator {}
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Report"
                    }
                    ButtonGroupSeparator {}
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        "aria-label": "More actions",
                        MoreHorizontal {}
                    }
                }
                ButtonGroup {
                    orientation: ButtonGroupOrientation::Vertical,
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Top"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Bottom"
                    }
                }
            }
        }
    }
}
