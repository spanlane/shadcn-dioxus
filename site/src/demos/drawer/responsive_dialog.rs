use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Dialog, Drawer, Input, Label, cn, use_is_mobile,
};

#[component]
fn ProfileForm(
    #[props(default, into)] class: Option<String>,
    on_save: EventHandler<()>,
) -> Element {
    let mut email = use_signal(|| "shadcn@example.com".to_string());
    let mut username = use_signal(|| "@shadcn".to_string());
    let form_class = cn(["grid items-start gap-6", class.as_deref().unwrap_or("")]);

    rsx! {
        form {
            class: "{form_class}",
            onsubmit: move |evt: FormEvent| {
                evt.prevent_default();
                on_save.call(());
            },
            div {
                class: "grid gap-3",
                Label { r#for: "email", "Email" }
                Input {
                    r#type: "email",
                    id: "email",
                    value: "{email}",
                    oninput: move |evt: FormEvent| email.set(evt.value()),
                }
            }
            div {
                class: "grid gap-3",
                Label { r#for: "username", "Username" }
                Input {
                    id: "username",
                    value: "{username}",
                    oninput: move |evt: FormEvent| username.set(evt.value()),
                }
            }
            Button {
                r#type: ButtonType::Submit,
                "Save changes"
            }
        }
    }
}

#[component]
pub fn DrawerResponsiveDialog() -> Element {
    let mut open = use_signal(|| false);
    let is_mobile = use_is_mobile();

    if !is_mobile() {
        return rsx! {
            Dialog::Root {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                Dialog::Trigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "Edit Profile"
                            }
                        }
                    }),
                }
                Dialog::Content {
                    class: "sm:max-w-[425px]",
                    Dialog::Header {
                        Dialog::Title { "Edit profile" }
                        Dialog::Description {
                            "Make changes to your profile here. Click save when you're done."
                        }
                    }
                    ProfileForm {
                        on_save: move |_| open.set(false),
                    }
                }
            }
        };
    }

    rsx! {
        Drawer::Root {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            Drawer::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Edit Profile"
                        }
                    }
                }),
            }
            Drawer::Content {
                Drawer::Header {
                    class: "text-left",
                    Drawer::Title { "Edit profile" }
                    Drawer::Description {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                ProfileForm {
                    class: "p-4",
                    on_save: move |_| open.set(false),
                }
                Drawer::Footer {
                    class: "pt-2",
                    Drawer::Close {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "Cancel"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
