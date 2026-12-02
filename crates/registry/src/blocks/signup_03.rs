//! Muted-background signup page with centered brand mark, signup card with
//! paired password inputs, and terms footer.

use dioxus::prelude::*;

use crate::icons::{CircleCheck, TriangleAlert};
use crate::ui::button::{Button, ButtonType};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::field::{Field, FieldDescription, FieldGroup, FieldLabel};
use crate::ui::input::Input;

/// Muted-background centered signup card block (`signup-03`).
#[component]
pub fn Signup03() -> Element {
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
            class: "flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10",
            div {
                class: "flex w-full max-w-sm flex-col gap-6",
                a {
                    href: "#home",
                    class: "flex items-center gap-2 self-center font-medium",
                    onclick: move |evt: MouseEvent| {
                        evt.prevent_default();
                        error.set(None);
                        status.set(Some("Navigated to Acme Inc. home.".to_string()));
                    },
                    div {
                        class: "flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground",
                        svg {
                            xmlns: "http://www.w3.org/2000/svg",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            class: "size-4 shrink-0",
                            path { d: "M2 7v10" }
                            path { d: "M6 5v14" }
                            rect { width: "12", height: "18", x: "10", y: "3", rx: "2" }
                        }
                    }
                    "Acme Inc."
                }
                Card {
                    CardHeader {
                        has_description: true,
                        class: "text-center",
                        CardTitle {
                            class: "text-xl",
                            "Create your account"
                        }
                        CardDescription {
                            "Enter your email below to create your account"
                        }
                    }
                    CardContent {
                        form {
                            onsubmit: on_submit,
                            FieldGroup {
                                Field {
                                    FieldLabel {
                                        r#for: "signup-03-name",
                                        "Full Name"
                                    }
                                    Input {
                                        id: "signup-03-name",
                                        r#type: "text",
                                        placeholder: "John Doe",
                                        value: "{full_name}",
                                        required: true,
                                        oninput: move |evt: FormEvent| full_name.set(evt.value()),
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "signup-03-email",
                                        "Email"
                                    }
                                    Input {
                                        id: "signup-03-email",
                                        r#type: "email",
                                        placeholder: "m@example.com",
                                        value: "{email}",
                                        required: true,
                                        oninput: move |evt: FormEvent| email.set(evt.value()),
                                    }
                                }
                                Field {
                                    div {
                                        class: "grid grid-cols-2 gap-4",
                                        Field {
                                            FieldLabel {
                                                r#for: "signup-03-password",
                                                "Password"
                                            }
                                            Input {
                                                id: "signup-03-password",
                                                r#type: "password",
                                                value: "{password}",
                                                required: true,
                                                oninput: move |evt: FormEvent| {
                                                    password.set(evt.value());
                                                },
                                            }
                                        }
                                        Field {
                                            FieldLabel {
                                                r#for: "signup-03-confirm-password",
                                                "Confirm Password"
                                            }
                                            Input {
                                                id: "signup-03-confirm-password",
                                                r#type: "password",
                                                value: "{confirm_password}",
                                                required: true,
                                                oninput: move |evt: FormEvent| {
                                                    confirm_password.set(evt.value());
                                                },
                                            }
                                        }
                                    }
                                    FieldDescription {
                                        "Must be at least 8 characters long."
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
                                    FieldDescription {
                                        class: "text-center",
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
                FieldDescription {
                    class: "px-6 text-center text-xs text-muted-foreground",
                    "By clicking continue, you agree to our "
                    a {
                        href: "#terms",
                        class: "underline underline-offset-4 hover:text-primary",
                        onclick: move |evt: MouseEvent| {
                            evt.prevent_default();
                            error.set(None);
                            status.set(Some("Opened Terms of Service.".to_string()));
                        },
                        "Terms of Service"
                    }
                    " and "
                    a {
                        href: "#privacy",
                        class: "underline underline-offset-4 hover:text-primary",
                        onclick: move |evt: MouseEvent| {
                            evt.prevent_default();
                            error.set(None);
                            status.set(Some("Opened Privacy Policy.".to_string()));
                        },
                        "Privacy Policy"
                    }
                    "."
                }
            }
        }
    }
}
