use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, InputOTP, InputOTPGroup, InputOTPSlot, PinInputPattern};

#[component]
pub fn InputOtpPattern() -> Element {
    rsx! {
        Field {
            class: "w-fit",
            FieldLabel { r#for: "digits-only", "Digits Only" }
            InputOTP {
                input_id: "digits-only",
                max_length: 6,
                pattern: PinInputPattern::Digits,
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
}
