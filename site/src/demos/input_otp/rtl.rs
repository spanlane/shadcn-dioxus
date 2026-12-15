use dioxus::prelude::*;
use shadcn_dioxus::{Field, InputOTP};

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
        Field::Root {
            class: "mx-auto max-w-xs",
            dir: dir_str,
            Field::Label { r#for: "input-otp-rtl", "{t.verification_code}" }
            InputOTP::Root {
                max_length: 6,
                default_value: "123456",
                input_id: "input-otp-rtl",
                dir: dir_str,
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
