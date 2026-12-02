//! Two-column split login page with brand header, email/password form, GitHub
//! social button, and a right-hand visual cover panel.

use dioxus::prelude::*;

use crate::icons::CircleCheck;
use crate::ui::button::{Button, ButtonType, ButtonVariant};
use crate::ui::field::{Field, FieldDescription, FieldGroup, FieldLabel, FieldSeparator};
use crate::ui::input::Input;

/// Two-column split login block (`login-02`).
#[component]
pub fn Login02() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut status = use_signal(|| Option::<String>::None);

    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        let current_email = email();
        let target = if current_email.trim().is_empty() {
            "your workspace".to_string()
        } else {
            current_email.trim().to_string()
        };
        status.set(Some(format!("Signed in to {target}.")));
    };

    rsx! {
        div {
            class: "grid min-h-svh lg:grid-cols-2",
            div {
                class: "flex flex-col gap-4 p-6 md:p-10",
                div {
                    class: "flex justify-center gap-2 md:justify-start",
                    a {
                        href: "#home",
                        class: "flex items-center gap-2 font-medium",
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
                }
                div {
                    class: "flex flex-1 items-center justify-center",
                    div {
                        class: "w-full max-w-xs",
                        form {
                            class: "flex flex-col gap-6",
                            onsubmit: on_submit,
                            FieldGroup {
                                div {
                                    class: "flex flex-col items-center gap-1 text-center",
                                    h1 {
                                        class: "text-2xl font-bold",
                                        "Login to your account"
                                    }
                                    p {
                                        class: "text-sm text-balance text-muted-foreground",
                                        "Enter your email below to login to your account"
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "login-02-email",
                                        "Email"
                                    }
                                    Input {
                                        id: "login-02-email",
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
                                            r#for: "login-02-password",
                                            "Password"
                                        }
                                        a {
                                            href: "#forgot-password",
                                            class: "ml-auto text-sm underline-offset-4 hover:underline",
                                            onclick: move |evt: MouseEvent| {
                                                evt.prevent_default();
                                                status.set(Some(
                                                    "Password recovery link requested.".to_string(),
                                                ));
                                            },
                                            "Forgot your password?"
                                        }
                                    }
                                    Input {
                                        id: "login-02-password",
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
                                }
                                FieldSeparator {
                                    "Or continue with"
                                }
                                Field {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        r#type: ButtonType::Button,
                                        class: "w-full gap-2",
                                        on_click: move |_| {
                                            status.set(Some(
                                                "Continuing with GitHub OAuth.".to_string(),
                                            ));
                                        },
                                        svg {
                                            xmlns: "http://www.w3.org/2000/svg",
                                            view_box: "0 0 24 24",
                                            fill: "currentColor",
                                            "aria-hidden": "true",
                                            class: "size-4 shrink-0",
                                            path {
                                                d: "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12",
                                            }
                                        }
                                        "Login with GitHub"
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
            div {
                class: "relative hidden overflow-hidden bg-muted lg:flex lg:flex-col lg:justify-between lg:p-10",
                div {
                    class: "pointer-events-none absolute inset-0 flex items-center justify-center opacity-25",
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 400 400",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "1",
                        "aria-hidden": "true",
                        class: "size-full max-w-xl text-foreground",
                        circle { cx: "200", cy: "200", r: "160" }
                        circle { cx: "200", cy: "200", r: "110" }
                        circle { cx: "200", cy: "200", r: "60" }
                        line { x1: "0", y1: "200", x2: "400", y2: "200" }
                        line { x1: "200", y1: "0", x2: "200", y2: "400" }
                    }
                }
                div {
                    class: "relative z-10 text-sm font-medium text-muted-foreground",
                    "Workspace Access"
                }
                blockquote {
                    class: "relative z-10 space-y-2 rounded-xl border border-border bg-background/80 p-6 backdrop-blur-sm",
                    p {
                        class: "text-base leading-relaxed text-foreground",
                        "\"This platform streamlined our entire release pipeline and cut onboarding time in half.\""
                    }
                    footer {
                        class: "text-sm text-muted-foreground",
                        "Sofia Davis, Principal Engineer"
                    }
                }
            }
        }
    }
}
