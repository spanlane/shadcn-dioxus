use dioxus::prelude::*;
use shadcn_dioxus::{Field, InputOTP, PinInputPattern};

#[component]
pub fn InputOtpPattern() -> Element {
    rsx! {
        Field::Root {
            class: "w-fit",
            Field::Label { r#for: "digits-only", "Digits Only" }
            InputOTP::Root {
                input_id: "digits-only",
                max_length: 6,
                pattern: PinInputPattern::Digits,
                InputOTP::Group {
                    InputOTP::Slot { index: 0 }
                    InputOTP::Slot { index: 1 }
                    InputOTP::Slot { index: 2 }
                    InputOTP::Slot { index: 3 }
                    InputOTP::Slot { index: 4 }
                    InputOTP::Slot { index: 5 }
                }
            }
        }
    }
}
