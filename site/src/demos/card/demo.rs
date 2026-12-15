use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonType, ButtonVariant, Card, Input, Label};

#[component]
pub fn CardDemo() -> Element {
    rsx! {
        Card::Root {
            class: "w-full max-w-sm",
            has_footer: true,
            Card::Header {
                has_action: true,
                has_description: true,
                Card::Title { "Login to your account" }
                Card::Description {
                    "Enter your email below to login to your account"
                }
                Card::Action {
                    Button {
                        variant: ButtonVariant::Link,
                        "Sign Up"
                    }
                }
            }
            Card::Content {
                form {
                    div {
                        class: "flex flex-col gap-6",
                        div {
                            class: "grid gap-2",
                            Label { r#for: "card-login-email", "Email" }
                            Input {
                                id: "card-login-email",
                                r#type: "email",
                                placeholder: "m@example.com",
                                required: true,
                            }
                        }
                        div {
                            class: "grid gap-2",
                            div {
                                class: "flex items-center",
                                Label { r#for: "card-login-password", "Password" }
                                a {
                                    href: "#",
                                    class: "ms-auto inline-block text-sm underline-offset-4 hover:underline",
                                    "Forgot your password?"
                                }
                            }
                            Input {
                                id: "card-login-password",
                                r#type: "password",
                                required: true,
                            }
                        }
                    }
                }
            }
            Card::Footer {
                class: "flex-col gap-2",
                Button {
                    r#type: ButtonType::Submit,
                    class: "w-full",
                    "Login"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-full",
                    "Login with Google"
                }
            }
        }
    }
}
