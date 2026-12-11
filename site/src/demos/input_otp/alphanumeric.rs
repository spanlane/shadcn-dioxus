use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot, PinInputPattern};

#[component]
pub fn InputOtpAlphanumeric() -> Element {
    rsx! {
        InputOTP {
            max_length: 6,
            pattern: PinInputPattern::Alphanumeric,
            InputOTPGroup {
                InputOTPSlot { index: 0 }
                InputOTPSlot { index: 1 }
                InputOTPSlot { index: 2 }
            }
            InputOTPSeparator {}
            InputOTPGroup {
                InputOTPSlot { index: 3 }
                InputOTPSlot { index: 4 }
                InputOTPSlot { index: 5 }
            }
        }
    }
}
