use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter,
    CardHeader, CardTitle, Input, Label,
};

#[component]
pub fn CardDemo() -> Element {
    rsx! {
        Card {
            class: "w-full max-w-sm",
            has_footer: true,
            CardHeader {
                has_action: true,
                has_description: true,
                CardTitle { "Login to your account" }
                CardDescription {
                    "Enter your email below to login to your account"
                }
                CardAction {
                    Button {
                        variant: ButtonVariant::Link,
                        "Sign Up"
                    }
                }
            }
            CardContent {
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
            CardFooter {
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
