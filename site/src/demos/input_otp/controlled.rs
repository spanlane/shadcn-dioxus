use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSlot};

#[component]
pub fn InputOtpControlled() -> Element {
    let mut value = use_signal(String::new);

    rsx! {
        div {
            class: "space-y-2",
            InputOTP {
                max_length: 6,
                value: Some(value()),
                on_value_change: move |next: String| value.set(next),
                InputOTPGroup {
                    InputOTPSlot { index: 0 }
                    InputOTPSlot { index: 1 }
                    InputOTPSlot { index: 2 }
                    InputOTPSlot { index: 3 }
                    InputOTPSlot { index: 4 }
                    InputOTPSlot { index: 5 }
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
