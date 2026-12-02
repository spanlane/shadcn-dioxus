//! Centered signup card block with full name, email, password, confirm
//! password, Google sign-up CTA, and interactive validation feedback.

use dioxus::prelude::*;

use crate::icons::{CircleCheck, TriangleAlert};
use crate::ui::button::{Button, ButtonType, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::field::{Field, FieldDescription, FieldGroup, FieldLabel};
use crate::ui::input::Input;

/// Centered signup card block (`signup-01`).
#[component]
pub fn Signup01() -> Element {
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);
    let mut status = use_signal(|| Option::<String>::None);

    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        let pwd = password();
        let confirm = confirm_password();
        if pwd.len() < 8 {
            status.set(None);
            error.set(Some(
                "Password must be at least 8 characters long.".to_string(),
            ));
            return;
        }
        if pwd != confirm {
            status.set(None);
            error.set(Some("Passwords do not match.".to_string()));
            return;
        }
        error.set(None);
        let name = full_name();
        let display = if name.trim().is_empty() {
            email().trim().to_string()
        } else {
            name.trim().to_string()
        };
        status.set(Some(format!("Account created for {display}.")));
    };

    rsx! {
        div {
            class: "flex min-h-svh w-full items-center justify-center p-6 md:p-10",
            div {
                class: "w-full max-w-sm",
                Card {
                    CardHeader {
                        has_description: true,
                        CardTitle { "Create an account" }
                        CardDescription {
                            "Enter your information below to create your account"
                        }
                    }
                    CardContent {
                        form {
                            onsubmit: on_submit,
                            FieldGroup {
                                Field {
                                    FieldLabel {
                                        r#for: "signup-01-name",
                                        "Full Name"
                                    }
                                    Input {
                                        id: "signup-01-name",
                                        r#type: "text",
                                        placeholder: "John Doe",
                                        value: "{full_name}",
                                        required: true,
                                        oninput: move |evt: FormEvent| full_name.set(evt.value()),
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "signup-01-email",
                                        "Email"
                                    }
                                    Input {
                                        id: "signup-01-email",
                                        r#type: "email",
                                        placeholder: "m@example.com",
                                        value: "{email}",
                                        required: true,
                                        oninput: move |evt: FormEvent| email.set(evt.value()),
                                    }
                                    FieldDescription {
                                        "We'll use this to contact you. We will not share your email with anyone else."
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "signup-01-password",
                                        "Password"
                                    }
                                    Input {
                                        id: "signup-01-password",
                                        r#type: "password",
                                        value: "{password}",
                                        required: true,
                                        oninput: move |evt: FormEvent| password.set(evt.value()),
                                    }
                                    FieldDescription {
                                        "Must be at least 8 characters long."
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "signup-01-confirm-password",
                                        "Confirm Password"
                                    }
                                    Input {
                                        id: "signup-01-confirm-password",
                                        r#type: "password",
                                        value: "{confirm_password}",
                                        required: true,
                                        oninput: move |evt: FormEvent| {
                                            confirm_password.set(evt.value());
                                        },
                                    }
                                    FieldDescription {
                                        "Please confirm your password."
                                    }
                                }
                                if let Some(err) = error() {
                                    div {
                                        role: "alert",
                                        class: "flex items-center gap-2 rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive",
                                        TriangleAlert { class: "size-4 shrink-0" }
                                        span { "{err}" }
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
                                        "Create Account"
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        r#type: ButtonType::Button,
                                        class: "w-full",
                                        on_click: move |_| {
                                            error.set(None);
                                            status.set(Some(
                                                "Continuing registration with Google OAuth."
                                                    .to_string(),
                                            ));
                                        },
                                        "Sign up with Google"
                                    }
                                    FieldDescription {
                                        class: "px-6 text-center",
                                        "Already have an account? "
                                        a {
                                            href: "#login",
                                            class: "underline underline-offset-4 hover:text-primary",
                                            onclick: move |evt: MouseEvent| {
                                                evt.prevent_default();
                                                error.set(None);
                                                status.set(Some("Switched to sign in.".to_string()));
                                            },
                                            "Sign in"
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
    fn signup_01_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(Signup01);
        dom.rebuild_in_place();
    }
}
