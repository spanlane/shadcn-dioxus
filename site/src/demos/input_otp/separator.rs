use dioxus::prelude::*;
use shadcn_dioxus::InputOTP;

#[component]
pub fn InputOtpSeparator() -> Element {
    rsx! {
        InputOTP::Root {
            max_length: 6,
            InputOTP::Group {
                InputOTP::Slot { index: 0 }
                InputOTP::Slot { index: 1 }
            }
            InputOTP::Separator {}
            InputOTP::Group {
                InputOTP::Slot { index: 2 }
                InputOTP::Slot { index: 3 }
            }
            InputOTP::Separator {}
            InputOTP::Group {
                InputOTP::Slot { index: 4 }
                InputOTP::Slot { index: 5 }
            }
        }
    }
}
