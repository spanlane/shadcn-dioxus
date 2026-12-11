use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot};

#[component]
pub fn InputOtpInvalid() -> Element {
    let mut value = use_signal(|| "000000".to_string());

    rsx! {
        InputOTP {
            max_length: 6,
            value: Some(value()),
            on_value_change: move |next: String| value.set(next),
            invalid: Some(true),
            InputOTPGroup {
                InputOTPSlot { index: 0 }
                InputOTPSlot { index: 1 }
            }
            InputOTPSeparator {}
            InputOTPGroup {
                InputOTPSlot { index: 2 }
                InputOTPSlot { index: 3 }
            }
            InputOTPSeparator {}
            InputOTPGroup {
                InputOTPSlot { index: 4 }
                InputOTPSlot { index: 5 }
            }
        }
    }
}
