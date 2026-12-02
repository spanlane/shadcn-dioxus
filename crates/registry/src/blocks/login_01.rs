//! Centered login card block with email/password inputs, forgot-password link,
//! Google sign-in action, and interactive submission feedback.

use dioxus::prelude::*;

use crate::icons::CircleCheck;
use crate::ui::button::{Button, ButtonType, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::field::{Field, FieldDescription, FieldGroup, FieldLabel};
use crate::ui::input::Input;

/// Centered login card block (`login-01`).
#[component]
pub fn Login01() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut status = use_signal(|| Option::<String>::None);

    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        let current_email = email();
        let target = if current_email.trim().is_empty() {
            "your account".to_string()
        } else {
            current_email.trim().to_string()
        };
        status.set(Some(format!("Signed in as {target}.")));
    };

    rsx! {
        div {
            class: "flex min-h-svh w-full items-center justify-center p-6 md:p-10",
            div {
                class: "flex w-full max-w-sm flex-col gap-6",
                Card {
                    CardHeader {
                        has_description: true,
                        CardTitle { "Login to your account" }
                        CardDescription {
                            "Enter your email below to login to your account"
                        }
                    }
                    CardContent {
                        form {
                            onsubmit: on_submit,
                            FieldGroup {
                                Field {
                                    FieldLabel {
                                        r#for: "login-01-email",
                                        "Email"
                                    }
                                    Input {
                                        id: "login-01-email",
                                        r#type: "email",
                                        placeholder: "m@example.com",
                                        value: "{email}",
                                        required: true,
                                        oninput: move |evt: FormEvent| email.set(evt.value()),
                                    }
                                }
                                Field {
                                    div {
                                        class: "flex items-center",
                                        FieldLabel {
                                            r#for: "login-01-password",
                                            "Password"
                                        }
                                        a {
                                            href: "#forgot-password",
                                            class: "ml-auto inline-block text-sm underline-offset-4 hover:underline",
                                            onclick: move |evt: MouseEvent| {
                                                evt.prevent_default();
                                                status.set(Some(
                                                    "Password reset instructions sent to your email."
                                                        .to_string(),
                                                ));
                                            },
                                            "Forgot your password?"
                                        }
                                    }
                                    Input {
                                        id: "login-01-password",
                                        r#type: "password",
                                        value: "{password}",
                                        required: true,
                                        oninput: move |evt: FormEvent| password.set(evt.value()),
                                    }
                                }
                                if let Some(message) = status() {
                                    div {
                                        role: "status",
                                        "aria-live": "polite",
                                        class: "flex items-center gap-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-sm text-foreground",
                                        CircleCheck { class: "size-4 text-primary" }
                                        span { "{message}" }
                                    }
                                }
                                Field {
                                    Button {
                                        r#type: ButtonType::Submit,
                                        class: "w-full",
                                        "Login"
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        r#type: ButtonType::Button,
                                        class: "w-full",
                                        on_click: move |_| {
                                            status.set(Some(
                                                "Continuing with Google OAuth.".to_string(),
                                            ));
                                        },
                                        "Login with Google"
                                    }
                                    FieldDescription {
                                        class: "text-center",
                                        "Don't have an account? "
                                        a {
                                            href: "#signup",
                                            class: "underline underline-offset-4 hover:text-primary",
                                            onclick: move |evt: MouseEvent| {
                                                evt.prevent_default();
                                                status.set(Some(
                                                    "Switched to account registration.".to_string(),
                                                ));
                                            },
                                            "Sign up"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_01_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(Login01);
        dom.rebuild_in_place();
    }
}
