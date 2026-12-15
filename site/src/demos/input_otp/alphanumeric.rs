use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, PinInputPattern};

#[component]
pub fn InputOtpAlphanumeric() -> Element {
    rsx! {
        InputOTP::Root {
            max_length: 6,
            pattern: PinInputPattern::Alphanumeric,
            InputOTP::Group {
                InputOTP::Slot { index: 0 }
                InputOTP::Slot { index: 1 }
                InputOTP::Slot { index: 2 }
            }
            InputOTP::Separator {}
            InputOTP::Group {
                InputOTP::Slot { index: 3 }
                InputOTP::Slot { index: 4 }
                InputOTP::Slot { index: 5 }
            }
        }
    }
}
