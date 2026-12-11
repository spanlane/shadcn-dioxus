use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ButtonLink() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Link,
            "Link"
        }
    }
}
