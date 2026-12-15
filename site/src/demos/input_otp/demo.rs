use dioxus::prelude::*;
use shadcn_dioxus::InputOTP;

#[component]
pub fn InputOtpDemo() -> Element {
    rsx! {
        InputOTP::Root {
            max_length: 6,
            default_value: "123456",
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
