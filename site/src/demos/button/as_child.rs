use dioxus::prelude::*;
use shadcn_dioxus::Button;

#[component]
pub fn ButtonAsChild() -> Element {
    rsx! {
        Button {
            child: Callback::new(|attrs: Vec<Attribute>| {
                rsx! {
                    a {
                        href: "/docs",
                        ..attrs,
                        "Login"
                    }
                }
            }),
        }
    }
}
