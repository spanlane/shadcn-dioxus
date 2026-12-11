use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot};

#[component]
pub fn InputOtpSeparator() -> Element {
    rsx! {
        InputOTP {
            max_length: 6,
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
