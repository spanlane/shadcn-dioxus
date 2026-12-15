use dioxus::prelude::*;
use shadcn_dioxus::InputOTP;

#[component]
pub fn InputOtpControlled() -> Element {
    let mut value = use_signal(String::new);

    rsx! {
        div {
            class: "space-y-2",
            InputOTP::Root {
                max_length: 6,
                value: Some(value()),
                on_value_change: move |next: String| value.set(next),
                InputOTP::Group {
                    InputOTP::Slot { index: 0 }
                    InputOTP::Slot { index: 1 }
                    InputOTP::Slot { index: 2 }
                    InputOTP::Slot { index: 3 }
                    InputOTP::Slot { index: 4 }
                    InputOTP::Slot { index: 5 }
                }
            }
            div {
                class: "text-center text-sm",
                if value().is_empty() {
                    "Enter your one-time password."
                } else {
                    "You entered: {value}"
                }
            }
        }
    }
}
