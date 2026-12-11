use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Checkbox, CheckedState, Field, FieldDescription, FieldGroup,
    FieldLabel, FieldLegend, FieldOrientation, FieldSeparator, FieldSet, Input, Select,
    SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue, Textarea,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    payment_method: &'static str,
    secure_transactions: &'static str,
    name_on_card: &'static str,
    card_number: &'static str,
    card_number_description: &'static str,
    month: &'static str,
    year: &'static str,
    cvv: &'static str,
    month_placeholder: &'static str,
    year_placeholder: &'static str,
    months: [&'static str; 12],
    billing_address: &'static str,
    billing_address_description: &'static str,
    same_as_shipping: &'static str,
    comments: &'static str,
    comments_placeholder: &'static str,
    submit: &'static str,
    cancel: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        payment_method: "Payment Method",
        secure_transactions: "All transactions are secure and encrypted",
        name_on_card: "Name on Card",
        card_number: "Card Number",
        card_number_description: "Enter your 16-digit card number",
        month: "Month",
        year: "Year",
        cvv: "CVV",
        month_placeholder: "MM",
        year_placeholder: "YYYY",
        months: ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"],
        billing_address: "Billing Address",
        billing_address_description: "The billing address associated with your payment method",
        same_as_shipping: "Same as shipping address",
        comments: "Comments",
        comments_placeholder: "Add any additional comments",
        submit: "Submit",
        cancel: "Cancel",
    },
    ar: Strings {
        payment_method: "طريقة الدفع",
        secure_transactions: "جميع المعاملات آمنة ومشفرة",
        name_on_card: "الاسم على البطاقة",
        card_number: "رقم البطاقة",
        card_number_description: "أدخل رقم البطاقة المكون من 16 رقمًا",
        month: "الشهر",
        year: "السنة",
        cvv: "CVV",
        month_placeholder: "ش.ش",
        year_placeholder: "س.س",
        months: ["٠١", "٠٢", "٠٣", "٠٤", "٠٥", "٠٦", "٠٧", "٠٨", "٠٩", "١٠", "١١", "١٢"],
        billing_address: "عنوان الفوترة",
        billing_address_description: "عنوان الفوترة المرتبط بطريقة الدفع الخاصة بك",
        same_as_shipping: "نفس عنوان الشحن",
        comments: "تعليقات",
        comments_placeholder: "أضف أي تعليقات إضافية",
        submit: "إرسال",
        cancel: "إلغاء",
    },
    he: Strings {
        payment_method: "אמצעי תשלום",
        secure_transactions: "כל העסקאות מאובטחות ומוצפנות",
        name_on_card: "שם על הכרטיס",
        card_number: "מספר כרטיס",
        card_number_description: "הזן את מספר הכרטיס בן 16 הספרות שלך",
        month: "חודש",
        year: "שנה",
        cvv: "CVV",
        month_placeholder: "MM",
        year_placeholder: "YYYY",
        months: ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"],
        billing_address: "כתובת חיוב",
        billing_address_description: "כתובת החיוב המשויכת לאמצעי התשלום שלך",
        same_as_shipping: "זהה לכתובת המשלוח",
        comments: "הערות",
        comments_placeholder: "הוסף הערות נוספות",
        submit: "שלח",
        cancel: "בטל",
    },
};

#[component]
pub fn FieldRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();

    rsx! {
        div {
            class: "w-full max-w-md py-6",
            dir: dir_str,
            form {
                onsubmit: move |evt: FormEvent| evt.prevent_default(),
                FieldGroup {
                    FieldSet {
                        FieldLegend { "{t.payment_method}" }
                        FieldDescription { "{t.secure_transactions}" }
                        FieldGroup {
                            Field {
                                FieldLabel {
                                    r#for: "checkout-card-name-rtl",
                                    "{t.name_on_card}"
                                }
                                Input {
                                    id: "checkout-card-name-rtl",
                                    placeholder: "Evil Rabbit",
                                    required: true,
                                }
                            }
                            Field {
                                FieldLabel {
                                    r#for: "checkout-card-number-rtl",
                                    "{t.card_number}"
                                }
                                Input {
                                    id: "checkout-card-number-rtl",
                                    placeholder: "1234 5678 9012 3456",
                                    required: true,
                                }
                                FieldDescription { "{t.card_number_description}" }
                            }
                            div {
                                class: "grid grid-cols-3 gap-4",
                                Field {
                                    FieldLabel {
                                        r#for: "checkout-exp-month-rtl",
                                        "{t.month}"
                                    }
                                    Select {
                                        dir: Some(dir),
                                        SelectTrigger {
                                            id: "checkout-exp-month-rtl",
                                            class: "w-full",
                                            SelectValue { placeholder: t.month_placeholder }
                                        }
                                        SelectContent {
                                            "dir": dir_str,
                                            SelectGroup {
                                                for (idx, label) in t.months.iter().enumerate() {
                                                    SelectItem {
                                                        key: "{idx}",
                                                        value: format!("{:02}", idx + 1),
                                                        "{label}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "checkout-exp-year-rtl",
                                        "{t.year}"
                                    }
                                    Select {
                                        dir: Some(dir),
                                        SelectTrigger {
                                            id: "checkout-exp-year-rtl",
                                            class: "w-full",
                                            SelectValue { placeholder: t.year_placeholder }
                                        }
                                        SelectContent {
                                            "dir": dir_str,
                                            SelectGroup {
                                                for y in ["2024", "2025", "2026", "2027", "2028", "2029"] {
                                                    SelectItem { key: "{y}", value: "{y}", "{y}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "checkout-cvv-rtl",
                                        "{t.cvv}"
                                    }
                                    Input {
                                        id: "checkout-cvv-rtl",
                                        placeholder: "123",
                                        required: true,
                                    }
                                }
                            }
                        }
                    }
                    FieldSeparator {}
                    FieldSet {
                        FieldLegend { "{t.billing_address}" }
                        FieldDescription { "{t.billing_address_description}" }
                        FieldGroup {
                            Field {
                                orientation: FieldOrientation::Horizontal,
                                Checkbox {
                                    id: "checkout-same-as-shipping-rtl",
                                    default_checked: CheckedState::Checked,
                                }
                                FieldLabel {
                                    r#for: "checkout-same-as-shipping-rtl",
                                    class: "font-normal",
                                    "{t.same_as_shipping}"
                                }
                            }
                        }
                    }
                    FieldSet {
                        FieldGroup {
                            Field {
                                FieldLabel {
                                    r#for: "checkout-comments-rtl",
                                    "{t.comments}"
                                }
                                Textarea {
                                    id: "checkout-comments-rtl",
                                    placeholder: t.comments_placeholder,
                                    class: "resize-none",
                                }
                            }
                        }
                    }
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Button { r#type: ButtonType::Submit, "{t.submit}" }
                        Button {
                            variant: ButtonVariant::Outline,
                            r#type: ButtonType::Button,
                            "{t.cancel}"
                        }
                    }
                }
            }
        }
    }
}
