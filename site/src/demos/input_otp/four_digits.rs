use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, PinInputPattern};

#[component]
pub fn InputOtpFourDigits() -> Element {
    rsx! {
        InputOTP::Root {
            max_length: 4,
            pattern: PinInputPattern::Digits,
            InputOTP::Group {
                InputOTP::Slot { index: 0 }
                InputOTP::Slot { index: 1 }
                InputOTP::Slot { index: 2 }
                InputOTP::Slot { index: 3 }
            }
        }
    }
}
