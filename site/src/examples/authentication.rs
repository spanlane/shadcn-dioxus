use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Field, FieldDescription, FieldGroup, FieldLabel,
    FieldSeparator, Input, Spinner,
};

use crate::components::icons::GithubIcon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthMode {
    CreateAccount,
    Login,
}

fn schedule_loading_reset(is_loading: Signal<bool>, load_gen: Signal<u64>, expected_gen: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut sig = is_loading;
            let cb = Closure::once_into_js(move || {
                let matches = load_gen
                    .try_read()
                    .map(|g| *g == expected_gen)
                    .unwrap_or(false);
                if matches {
                    let _ = sig.try_write().map(|mut s| *s = false);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1500,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (is_loading, load_gen, expected_gen);
    }
}

#[component]
fn UserAuthForm() -> Element {
    let mut is_loading = use_signal(|| false);
    let mut load_gen = use_signal(|| 0u64);

    use_drop(move || {
        let _ = load_gen.try_write().map(|mut g| *g = g.wrapping_add(1));
    });

    let loading = is_loading();

    rsx! {
        div {
            class: "grid gap-6",
            form {
                onsubmit: move |evt: FormEvent| {
                    evt.prevent_default();
                    let next_gen = load_gen().wrapping_add(1);
                    load_gen.set(next_gen);
                    is_loading.set(true);
                    schedule_loading_reset(is_loading, load_gen, next_gen);
                },
                FieldGroup {
                    Field {
                        FieldLabel {
                            r#for: "email",
                            class: "sr-only",
                            "Email"
                        }
                        Input {
                            id: "email",
                            r#type: "email",
                            placeholder: "name@example.com",
                            disabled: loading,
                            "autocomplete": "email",
                            "autocapitalize": "none",
                            "autocorrect": "off",
                        }
                    }
                    Field {
                        Button {
                            r#type: ButtonType::Submit,
                            disabled: loading,
                            if loading {
                                Spinner {}
                            }
                            "Sign In with Email"
                        }
                    }
                }
            }
            FieldSeparator { "Or continue with" }
            Button {
                variant: ButtonVariant::Outline,
                r#type: ButtonType::Button,
                disabled: loading,
                if loading {
                    Spinner {}
                } else {
                    GithubIcon { class: "mr-2 h-4 w-4" }
                }
                "GitHub"
            }
        }
    }
}

/// Frameless 2-column split authentication showcase aligned to upstream v4.
#[component]
pub fn AuthenticationExample() -> Element {
    let mut mode = use_signal(|| AuthMode::CreateAccount);
    let is_create = mode() == AuthMode::CreateAccount;

    rsx! {
        div {
            class: "relative flex flex-1 shrink-0 flex-col items-center justify-center px-4 py-12 md:grid md:py-0 lg:max-w-none lg:grid-cols-2 lg:px-0",
            "data-example": "authentication",

            Button {
                variant: ButtonVariant::Ghost,
                class: "absolute top-4 right-4 md:top-8 md:right-8",
                on_click: move |_| {
                    let next = if mode() == AuthMode::CreateAccount {
                        AuthMode::Login
                    } else {
                        AuthMode::CreateAccount
                    };
                    mode.set(next);
                },
                if is_create { "Login" } else { "Create account" }
            }

            div {
                class: "relative hidden h-full flex-col p-10 text-primary lg:flex dark:border-r",
                div { class: "absolute inset-0 bg-primary/5" }
                div {
                    class: "relative z-20 flex items-center text-lg font-medium",
                    svg {
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        class: "mr-2 h-6 w-6",
                        "aria-hidden": "true",
                        path { d: "M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3" }
                    }
                    "Acme Inc"
                }
                div {
                    class: "relative z-20 mt-auto",
                    blockquote {
                        class: "leading-normal text-balance",
                        "\u{201C}This library has saved me countless hours of work and helped me deliver stunning designs to my clients faster than ever before.\u{201D} - Sofia Davis"
                    }
                }
            }

            div {
                class: "flex items-center justify-center lg:h-[800px] lg:p-8",
                div {
                    class: "mx-auto flex w-full flex-col justify-center gap-6 sm:w-[350px]",
                    div {
                        class: "flex flex-col gap-2 text-center",
                        h1 {
                            class: "text-2xl font-semibold tracking-tight",
                            if is_create { "Create an account" } else { "Sign in to your account" }
                        }
                        p {
                            class: "text-sm text-muted-foreground",
                            if is_create {
                                "Enter your email below to create your account"
                            } else {
                                "Enter your email below to sign in to your account"
                            }
                        }
                    }
                    UserAuthForm {}
                    FieldDescription {
                        class: "px-6 text-center",
                        "By clicking continue, you agree to our "
                        a {
                            href: "#terms",
                            onclick: move |evt: MouseEvent| evt.prevent_default(),
                            "Terms of Service"
                        }
                        " and "
                        a {
                            href: "#privacy",
                            onclick: move |evt: MouseEvent| evt.prevent_default(),
                            "Privacy Policy"
                        }
                        "."
                    }
                }
            }
        }
    }
}
