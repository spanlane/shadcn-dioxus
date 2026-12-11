use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter,
    CardHeader, CardTitle, Input, Label,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct CardCopy {
    title: &'static str,
    description: &'static str,
    sign_up: &'static str,
    email: &'static str,
    password: &'static str,
    forgot_password: &'static str,
    login: &'static str,
    login_with_google: &'static str,
}

const TRANSLATIONS: Translations<CardCopy> = Translations {
    en: CardCopy {
        title: "Login to your account",
        description: "Enter your email below to login to your account",
        sign_up: "Sign Up",
        email: "Email",
        password: "Password",
        forgot_password: "Forgot your password?",
        login: "Login",
        login_with_google: "Login with Google",
    },
    ar: CardCopy {
        title: "تسجيل الدخول إلى حسابك",
        description: "أدخل بريدك الإلكتروني أدناه لتسجيل الدخول إلى حسابك",
        sign_up: "إنشاء حساب",
        email: "البريد الإلكتروني",
        password: "كلمة المرور",
        forgot_password: "نسيت كلمة المرور؟",
        login: "تسجيل الدخول",
        login_with_google: "تسجيل الدخول باستخدام Google",
    },
    he: CardCopy {
        title: "התחבר לחשבון שלך",
        description: "הזן את האימייל שלך למטה כדי להתחבר לחשבון שלך",
        sign_up: "הירשם",
        email: "אימייל",
        password: "סיסמה",
        forgot_password: "שכחת את הסיסמה?",
        login: "התחבר",
        login_with_google: "התחבר עם Google",
    },
};

#[component]
pub fn CardRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        Card {
            class: "w-full max-w-sm",
            has_footer: true,
            "dir": lang.dir_str(),
            CardHeader {
                has_action: true,
                has_description: true,
                CardTitle { "{t.title}" }
                CardDescription { "{t.description}" }
                CardAction {
                    Button { variant: ButtonVariant::Link, "{t.sign_up}" }
                }
            }
            CardContent {
                form {
                    div {
                        class: "flex flex-col gap-6",
                        div {
                            class: "grid gap-2",
                            Label { r#for: "card-rtl-email", "{t.email}" }
                            Input {
                                id: "card-rtl-email",
                                r#type: "email",
                                placeholder: "m@example.com",
                                required: true,
                            }
                        }
                        div {
                            class: "grid gap-2",
                            div {
                                class: "flex items-center",
                                Label { r#for: "card-rtl-password", "{t.password}" }
                                a {
                                    href: "#",
                                    class: "ms-auto inline-block text-sm underline-offset-4 hover:underline",
                                    "{t.forgot_password}"
                                }
                            }
                            Input {
                                id: "card-rtl-password",
                                r#type: "password",
                                required: true,
                            }
                        }
                    }
                }
            }
            CardFooter {
                class: "flex-col gap-2",
                Button {
                    r#type: ButtonType::Submit,
                    class: "w-full",
                    "{t.login}"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-full",
                    "{t.login_with_google}"
                }
            }
        }
    }
}
