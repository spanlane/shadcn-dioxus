use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSlot};

#[component]
pub fn InputOtpDemo() -> Element {
    rsx! {
        InputOTP {
            max_length: 6,
            default_value: "123456",
            InputOTPGroup {
                InputOTPSlot { index: 0 }
                InputOTPSlot { index: 1 }
                InputOTPSlot { index: 2 }
                InputOTPSlot { index: 3 }
                InputOTPSlot { index: 4 }
                InputOTPSlot { index: 5 }
            }
        }
    }
}
