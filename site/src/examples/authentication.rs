use dioxus::prelude::*;
use shadcn_dioxus::icons::CircleCheck;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonType, ButtonVariant, Card, CardContent,
    CardDescription, CardFooter, CardHeader, CardTitle, Field, FieldDescription, FieldError,
    FieldGroup, FieldLabel, Input, Separator,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthMode {
    SignIn,
    CreateAccount,
}

/// Split-screen Sign-In / Create-Account authentication showcase.
#[component]
pub fn AuthenticationExample() -> Element {
    let mut mode = use_signal(|| AuthMode::CreateAccount);
    let mut name = use_signal(String::new);
    let mut email = use_signal(|| "alex@acme.dev".to_string());
    let mut password = use_signal(|| "••••••••••••".to_string());
    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut submitted_notice = use_signal(|| Option::<String>::None);

    let active_mode = mode();
    let is_create = active_mode == AuthMode::CreateAccount;

    rsx! {
        div {
            class: "grid overflow-hidden rounded-xl border border-border bg-background shadow-xs lg:grid-cols-2",
            "data-example": "authentication",

            // Left editorial / brand cover panel
            div {
                class: "relative hidden flex-col justify-between bg-zinc-900 p-10 text-zinc-50 lg:flex",
                div {
                    class: "flex items-center gap-2 text-lg font-semibold tracking-tight",
                    span {
                        class: "inline-flex size-7 items-center justify-center rounded-md bg-zinc-50 text-xs font-bold text-zinc-900",
                        "SD"
                    }
                    span { "Acme Inc" }
                }
                blockquote {
                    class: "space-y-3",
                    p {
                        class: "text-lg leading-relaxed text-zinc-100",
                        "\"This component library saved our team weeks of design-system engineering and let us ship accessible Rust web and desktop interfaces from one codebase.\""
                    }
                    footer {
                        class: "text-sm text-zinc-400",
                        "Sofia Davis · Staff Frontend Engineer"
                    }
                }
            }

            // Right authentication form panel
            div {
                class: "relative flex flex-col justify-center p-6 sm:p-10",
                div {
                    class: "mb-6 flex items-center justify-between",
                    Badge {
                        variant: BadgeVariant::Outline,
                        if is_create { "Create Account" } else { "Sign In" }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            let next = if mode() == AuthMode::CreateAccount {
                                AuthMode::SignIn
                            } else {
                                AuthMode::CreateAccount
                            };
                            mode.set(next);
                            error_msg.set(None);
                            submitted_notice.set(None);
                        },
                        if is_create { "Sign in instead" } else { "Create account" }
                    }
                }

                Card {
                    class: "mx-auto w-full max-w-md",
                    CardHeader {
                        has_description: true,
                        CardTitle {
                            class: "text-xl",
                            if is_create { "Create an account" } else { "Sign in to your account" }
                        }
                        CardDescription {
                            if is_create {
                                "Enter your email below to create your workspace account."
                            } else {
                                "Enter your credentials below to continue to your workspace."
                            }
                        }
                    }
                    CardContent {
                        class: "space-y-4",
                        FieldGroup {
                            class: "gap-4",
                            if is_create {
                                Field {
                                    FieldLabel { r#for: "auth-name", "Full name" }
                                    Input {
                                        id: "auth-name",
                                        r#type: "text",
                                        placeholder: "Alex Rivera",
                                        value: "{name}",
                                        oninput: move |evt: FormEvent| {
                                            name.set(evt.value());
                                            error_msg.set(None);
                                        },
                                    }
                                }
                            }
                            Field {
                                invalid: error_msg().is_some(),
                                FieldLabel { r#for: "auth-email", "Email" }
                                Input {
                                    id: "auth-email",
                                    r#type: "email",
                                    placeholder: "name@example.com",
                                    value: "{email}",
                                    oninput: move |evt: FormEvent| {
                                        email.set(evt.value());
                                        error_msg.set(None);
                                    },
                                }
                                FieldDescription {
                                    "We use your email for workspace invitations and sign-in links."
                                }
                                if let Some(err) = error_msg() {
                                    FieldError {
                                        errors: vec![err],
                                    }
                                }
                            }
                            Field {
                                FieldLabel { r#for: "auth-password", "Password" }
                                Input {
                                    id: "auth-password",
                                    r#type: "password",
                                    placeholder: "Enter password",
                                    value: "{password}",
                                    oninput: move |evt: FormEvent| {
                                        password.set(evt.value());
                                        error_msg.set(None);
                                    },
                                }
                            }
                        }

                        Button {
                            r#type: ButtonType::Button,
                            variant: ButtonVariant::Default,
                            class: "w-full",
                            on_click: move |_| {
                                let current_email = email();
                                if !current_email.contains('@') || current_email.trim().is_empty() {
                                    error_msg.set(Some("Please enter a valid email address.".to_string()));
                                    submitted_notice.set(None);
                                    return;
                                }
                                error_msg.set(None);
                                let action = if mode() == AuthMode::CreateAccount {
                                    "Account created"
                                } else {
                                    "Signed in"
                                };
                                submitted_notice.set(Some(format!(
                                    "{action} for {} (preview mode).",
                                    current_email.trim()
                                )));
                            },
                            if is_create { "Create Account" } else { "Sign In with Email" }
                        }

                        if let Some(notice) = submitted_notice() {
                            div {
                                class: "flex items-center gap-2 rounded-md border border-border bg-muted/50 px-3 py-2 text-xs text-foreground",
                                CircleCheck { class: "size-4 shrink-0 text-primary" }
                                span { "{notice}" }
                            }
                        }

                        div {
                            class: "relative py-2",
                            Separator {}
                            span {
                                class: "absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 bg-card px-2 text-xs uppercase text-muted-foreground",
                                "Or continue with"
                            }
                        }

                        div {
                            class: "grid grid-cols-2 gap-2",
                            Button {
                                variant: ButtonVariant::Outline,
                                on_click: move |_| {
                                    submitted_notice.set(Some("GitHub OAuth flow triggered (preview mode).".to_string()));
                                },
                                "GitHub"
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                on_click: move |_| {
                                    submitted_notice.set(Some("Google OAuth flow triggered (preview mode).".to_string()));
                                },
                                "Google"
                            }
                        }
                    }
                    CardFooter {
                        class: "justify-center",
                        p {
                            class: "text-center text-xs text-muted-foreground",
                            "By continuing, you agree to our Terms of Service and Privacy Policy."
                        }
                    }
                }
            }
        }
    }
}
