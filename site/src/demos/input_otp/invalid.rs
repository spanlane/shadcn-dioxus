use dioxus::prelude::*;
use shadcn_dioxus::InputOTP;

#[component]
pub fn InputOtpInvalid() -> Element {
    let mut value = use_signal(|| "000000".to_string());

    rsx! {
        InputOTP::Root {
            max_length: 6,
            value: Some(value()),
            on_value_change: move |next: String| value.set(next),
            invalid: Some(true),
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
