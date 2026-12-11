use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSlot, PinInputPattern};

#[component]
pub fn InputOtpFourDigits() -> Element {
    rsx! {
        InputOTP {
            max_length: 4,
            pattern: PinInputPattern::Digits,
            InputOTPGroup {
                InputOTPSlot { index: 0 }
                InputOTPSlot { index: 1 }
                InputOTPSlot { index: 2 }
                InputOTPSlot { index: 3 }
            }
        }
    }
}
