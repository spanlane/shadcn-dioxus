use dioxus::prelude::*;
use shadcn_dioxus::InputOTP;

#[component]
pub fn InputOtpDisabled() -> Element {
    rsx! {
        InputOTP::Root {
            input_id: "input-otp-disabled",
            max_length: 6,
            disabled: true,
            value: "123456",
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
