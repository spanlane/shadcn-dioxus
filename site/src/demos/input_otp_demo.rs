use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot};

#[component]
pub fn InputOtpDemo() -> Element {
    let mut code = use_signal(String::new);
    let mut completed = use_signal(|| None::<String>);

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            InputOTP {
                max_length: 6,
                value: Some(code()),
                on_value_change: move |next| {
                    code.set(next);
                    completed.set(None);
                },
                on_complete: move |full| completed.set(Some(full)),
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
            p {
                class: "text-xs text-muted-foreground",
                if let Some(full) = completed() {
                    "Verified code: {full}"
                } else if code().is_empty() {
                    "Enter your 6-digit one-time passcode."
                } else {
                    "Entered: {code}"
                }
            }
        }
    }
}
