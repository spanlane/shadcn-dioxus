//! Muted-background login page with centered brand mark, Apple/Google social
//! actions, divider, email/password card, and terms footer.

use dioxus::prelude::*;

use crate::icons::CircleCheck;
use crate::ui::button::{Button, ButtonType, ButtonVariant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::field::{Field, FieldDescription, FieldGroup, FieldLabel, FieldSeparator};
use crate::ui::input::Input;

/// Muted-background centered login card block (`login-03`).
#[component]
pub fn Login03() -> Element {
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
            class: "flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10",
            div {
                class: "flex w-full max-w-sm flex-col gap-6",
                a {
                    href: "#home",
                    class: "flex items-center gap-2 self-center font-medium",
                    onclick: move |evt: MouseEvent| {
                        evt.prevent_default();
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
                            "Welcome back"
                        }
                        CardDescription {
                            "Login with your Apple or Google account"
                        }
                    }
                    CardContent {
                        form {
                            onsubmit: on_submit,
                            FieldGroup {
                                Field {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        r#type: ButtonType::Button,
                                        class: "w-full gap-2",
                                        on_click: move |_| {
                                            status.set(Some(
                                                "Continuing with Apple sign-in.".to_string(),
                                            ));
                                        },
                                        svg {
                                            xmlns: "http://www.w3.org/2000/svg",
                                            view_box: "0 0 24 24",
                                            fill: "currentColor",
                                            "aria-hidden": "true",
                                            class: "size-4 shrink-0",
                                            path {
                                                d: "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701",
                                            }
                                        }
                                        "Login with Apple"
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        r#type: ButtonType::Button,
                                        class: "w-full gap-2",
                                        on_click: move |_| {
                                            status.set(Some(
                                                "Continuing with Google sign-in.".to_string(),
                                            ));
                                        },
                                        svg {
                                            xmlns: "http://www.w3.org/2000/svg",
                                            view_box: "0 0 24 24",
                                            fill: "currentColor",
                                            "aria-hidden": "true",
                                            class: "size-4 shrink-0",
                                            path {
                                                d: "M12.48 10.92v3.28h7.84c-.24 1.84-.853 3.187-1.787 4.133-1.147 1.147-2.933 2.4-6.053 2.4-4.827 0-8.6-3.893-8.6-8.72s3.773-8.72 8.6-8.72c2.6 0 4.507 1.027 5.907 2.347l2.307-2.307C18.747 1.44 16.133 0 12.48 0 5.867 0 .307 5.387.307 12s5.56 12 12.173 12c3.573 0 6.267-1.173 8.373-3.36 2.16-2.16 2.84-5.213 2.84-7.667 0-.76-.053-1.467-.173-2.053H12.48z",
                                            }
                                        }
                                        "Login with Google"
                                    }
                                }
                                FieldSeparator {
                                    "Or continue with"
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "login-03-email",
                                        "Email"
                                    }
                                    Input {
                                        id: "login-03-email",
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
                                            r#for: "login-03-password",
                                            "Password"
                                        }
                                        a {
                                            href: "#forgot-password",
                                            class: "ml-auto text-sm underline-offset-4 hover:underline",
                                            onclick: move |evt: MouseEvent| {
                                                evt.prevent_default();
                                                status.set(Some(
                                                    "Password reset email queued.".to_string(),
                                                ));
                                            },
                                            "Forgot your password?"
                                        }
                                    }
                                    Input {
                                        id: "login-03-password",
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
                FieldDescription {
                    class: "px-6 text-center text-xs text-muted-foreground",
                    "By clicking continue, you agree to our "
                    a {
                        href: "#terms",
                        class: "underline underline-offset-4 hover:text-primary",
                        onclick: move |evt: MouseEvent| {
                            evt.prevent_default();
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
