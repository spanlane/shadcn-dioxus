use dioxus::prelude::*;
use shadcn_dioxus::Input;

#[component]
pub fn InputBasic() -> Element {
    rsx! {
        Input {
            placeholder: "Enter text",
        }
    }
}
