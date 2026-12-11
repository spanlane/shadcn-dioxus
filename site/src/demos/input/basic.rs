use dioxus::prelude::*;
use shadcn_dioxus::Input;

#[component]
pub fn InputBasic() -> Element {
    rsx! {
        Input {
            class: "w-full max-w-xs",
            placeholder: "Enter text",
        }
    }
}
