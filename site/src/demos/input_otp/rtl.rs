use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, InputOTP, InputOTPGroup, InputOTPSlot};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    verification_code: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        verification_code: "Verification code",
    },
    ar: Strings {
        verification_code: "رمز التحقق",
    },
    he: Strings {
        verification_code: "קוד אימות",
    },
};

#[component]
pub fn InputOtpRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        Field {
            class: "mx-auto max-w-xs",
            dir: dir_str,
            FieldLabel { r#for: "input-otp-rtl", "{t.verification_code}" }
            InputOTP {
                max_length: 6,
                default_value: "123456",
                input_id: "input-otp-rtl",
                dir: dir_str,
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
