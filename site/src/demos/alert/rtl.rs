use dioxus::prelude::*;
use shadcn_dioxus::icons::{CircleCheck, Info};
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct AlertCopy {
    payment_title: &'static str,
    payment_description: &'static str,
    feature_title: &'static str,
    feature_description: &'static str,
}

const TRANSLATIONS: Translations<AlertCopy> = Translations {
    en: AlertCopy {
        payment_title: "Payment successful",
        payment_description: "Your payment of $29.99 has been processed. A receipt has been sent to your email address.",
        feature_title: "New feature available",
        feature_description: "We've added dark mode support. You can enable it in your account settings.",
    },
    ar: AlertCopy {
        payment_title: "تم الدفع بنجاح",
        payment_description: "تمت معالجة دفعتك البالغة 29.99 دولارًا. تم إرسال إيصال إلى عنوان بريدك الإلكتروني.",
        feature_title: "ميزة جديدة متاحة",
        feature_description: "لقد أضفنا دعم الوضع الداكن. يمكنك تفعيله في إعدادات حسابك.",
    },
    he: AlertCopy {
        payment_title: "התשלום בוצע בהצלחה",
        payment_description: "התשלום שלך בסך 29.99 דולר עובד. קבלה נשלחה לכתובת האימייל שלך.",
        feature_title: "תכונה חדשה זמינה",
        feature_description: "הוספנו תמיכה במצב כהה. אתה יכול להפעיל אותו בהגדרות החשבון שלך.",
    },
};

#[component]
pub fn AlertRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let copy = TRANSLATIONS.get(lang);

    rsx! {
        div {
            class: "grid w-full max-w-md items-start gap-4",
            dir: "{lang.dir_str()}",
            Alert { has_icon: true,
                CircleCheck {}
                AlertTitle { "{copy.payment_title}" }
                AlertDescription { "{copy.payment_description}" }
            }
            Alert { has_icon: true,
                Info {}
                AlertTitle { "{copy.feature_title}" }
                AlertDescription { "{copy.feature_description}" }
            }
        }
    }
}
