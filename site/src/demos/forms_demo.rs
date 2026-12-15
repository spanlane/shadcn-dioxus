use dioxus::prelude::*;
use formoxus::{
    Form, FormModel, ManagedSubmitResult, SubmissionOutcome, ValidationTrigger, use_form_with,
};
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Card, Checkbox, CheckedState, Field, FieldOrientation,
    Input, Select, SelectPosition, Switch,
};

#[derive(Clone, Debug, PartialEq, Form)]
#[form(crate = "formoxus::formcore")]
struct ProfileForm {
    username: String,
    email: String,
    role: String,
    marketing_emails: bool,
    accept_terms: bool,
}

impl Default for ProfileForm {
    fn default() -> Self {
        Self {
            username: String::new(),
            email: String::new(),
            role: "developer".to_string(),
            marketing_emails: true,
            accept_terms: false,
        }
    }
}

#[component]
pub fn FormsDemo() -> Element {
    let form = use_form_with(ProfileForm::default, |core| {
        core.register_sync_field_validator(
            ProfileForm::fields().username(),
            ValidationTrigger::DYNAMIC,
            |username, _| {
                let trimmed = username.trim();
                if trimmed.is_empty() {
                    vec!["Username is required.".to_string()]
                } else if trimmed.len() < 3 {
                    vec!["Username must be at least 3 characters.".to_string()]
                } else {
                    vec![]
                }
            },
        );

        core.register_sync_field_validator(
            ProfileForm::fields().email(),
            ValidationTrigger::DYNAMIC,
            |email, _| {
                let trimmed = email.trim();
                if trimmed.is_empty() {
                    vec!["Email address is required.".to_string()]
                } else if !trimmed.contains('@')
                    || !trimmed
                        .split('@')
                        .nth(1)
                        .is_some_and(|domain| domain.contains('.'))
                {
                    vec!["Enter a valid email address.".to_string()]
                } else {
                    vec![]
                }
            },
        );

        core.register_sync_field_validator(
            ProfileForm::fields().role(),
            ValidationTrigger::DYNAMIC,
            |role, _| {
                if role.trim().is_empty() {
                    vec!["Please select a workspace role.".to_string()]
                } else {
                    vec![]
                }
            },
        );

        core.register_sync_field_validator(
            ProfileForm::fields().accept_terms(),
            ValidationTrigger::DYNAMIC,
            |accepted, _| {
                if *accepted {
                    vec![]
                } else {
                    vec!["You must accept the terms of service.".to_string()]
                }
            },
        );
    });

    let username = form.field(ProfileForm::fields().username());
    let email = form.field(ProfileForm::fields().email());
    let role = form.field(ProfileForm::fields().role());
    let marketing_emails = form.field(ProfileForm::fields().marketing_emails());
    let accept_terms = form.field(ProfileForm::fields().accept_terms());

    let mut submit_status = use_signal(|| Option::<String>::None);
    let mut submitted_payload = use_signal(|| Option::<ProfileForm>::None);

    let username_invalid = username.is_invalid_visible();
    let username_errors = username.visible_errors();
    let email_invalid = email.is_invalid_visible();
    let email_errors = email.visible_errors();
    let role_invalid = role.is_invalid_visible();
    let role_errors = role.visible_errors();
    let terms_invalid = accept_terms.is_invalid_visible();
    let terms_errors = accept_terms.visible_errors();

    let attempts = form.submission_attempts();
    let is_submitting = form.is_submitting();

    let trigger_submit = move || {
        spawn(async move {
            let result = form
                .submit(move |snapshot| {
                    let values = snapshot.values;
                    async move {
                        submitted_payload.set(Some(values));
                        SubmissionOutcome::Accepted
                    }
                })
                .await;

            match result {
                ManagedSubmitResult::Accepted => {
                    submit_status.set(Some("Profile saved.".to_string()));
                }
                ManagedSubmitResult::Blocked(_) => {
                    submit_status.set(Some(
                        "Fix the highlighted fields before submitting.".to_string(),
                    ));
                }
                ManagedSubmitResult::Rejected { .. } => {
                    submit_status.set(Some("Submission rejected.".to_string()));
                }
                ManagedSubmitResult::Cancelled => {
                    submit_status.set(Some("Submission cancelled.".to_string()));
                }
            }
        });
    };

    rsx! {
        Card::Root {
            class: "w-full max-w-md",
            Card::Header {
                has_description: true,
                Card::Title { "Profile Settings" }
                Card::Description {
                    "Typed validation and managed submission powered by formoxus."
                }
            }
            Card::Content {
                form {
                    class: "flex flex-col gap-5",
                    novalidate: true,
                    onsubmit: move |evt: FormEvent| {
                        evt.prevent_default();
                        trigger_submit();
                    },
                    Field::Group {
                        Field::Root {
                            invalid: username_invalid,
                            required: true,
                            Field::Label {
                                r#for: "forms-demo-username",
                                "Username"
                            }
                            Input {
                                id: "forms-demo-username",
                                r#type: "text",
                                placeholder: "shadcn",
                                value: "{username.draft_or_display()}",
                                "aria-invalid": if username_invalid { "true" } else { "false" },
                                oninput: move |evt: FormEvent| username.set_value(evt.value()),
                                onblur: move |_| username.blur(),
                            }
                            Field::Description {
                                "This is your public display handle."
                            }
                            if username_invalid {
                                Field::Error {
                                    errors: username_errors,
                                }
                            }
                        }

                        Field::Root {
                            invalid: email_invalid,
                            required: true,
                            Field::Label {
                                r#for: "forms-demo-email",
                                "Work Email"
                            }
                            Input {
                                id: "forms-demo-email",
                                r#type: "email",
                                placeholder: "alex@company.com",
                                value: "{email.draft_or_display()}",
                                "aria-invalid": if email_invalid { "true" } else { "false" },
                                oninput: move |evt: FormEvent| email.set_value(evt.value()),
                                onblur: move |_| email.blur(),
                            }
                            Field::Description {
                                "Used for security alerts and workspace invitations."
                            }
                            if email_invalid {
                                Field::Error {
                                    errors: email_errors,
                                }
                            }
                        }

                        Field::Root {
                            invalid: role_invalid,
                            required: true,
                            Field::Label {
                                r#for: "forms-demo-role",
                                "Role"
                            }
                            Select::Root {
                                value: Some(role.value()),
                                invalid: Some(role_invalid),
                                on_value_change: move |next: Option<String>| {
                                    role.set_value(next.unwrap_or_default());
                                    role.blur();
                                },
                                Select::Trigger {
                                    id: "forms-demo-role",
                                    class: "w-full",
                                    invalid: Some(role_invalid),
                                    on_blur: move |_| role.blur(),
                                    Select::Value { placeholder: "Select a role" }
                                }
                                Select::Content {
                                    position: SelectPosition::Popper,
                                    Select::Group {
                                        Select::Label { "Workspace Roles" }
                                        Select::Item { value: "developer", "Developer" }
                                        Select::Item { value: "designer", "Designer" }
                                        Select::Item { value: "manager", "Product Manager" }
                                        Select::Item { value: "security", "Security Engineer" }
                                    }
                                }
                            }
                            Field::Description {
                                "Determines default permissions for new projects."
                            }
                            if role_invalid {
                                Field::Error {
                                    errors: role_errors,
                                }
                            }
                        }

                        Field::Root {
                            orientation: FieldOrientation::Horizontal,
                            class: "items-center justify-between rounded-md border p-3",
                            Field::Content {
                                Field::Label {
                                    r#for: "forms-demo-marketing",
                                    "Marketing emails"
                                }
                                Field::Description {
                                    "Receive product updates and release notes."
                                }
                            }
                            Switch {
                                id: "forms-demo-marketing",
                                checked: Some(marketing_emails.value()),
                                on_checked_change: move |checked: bool| {
                                    marketing_emails.set_value(checked);
                                },
                            }
                        }

                        Field::Root {
                            orientation: FieldOrientation::Horizontal,
                            invalid: terms_invalid,
                            required: true,
                            Checkbox {
                                id: "forms-demo-terms",
                                checked: Some(if accept_terms.value() {
                                    CheckedState::Checked
                                } else {
                                    CheckedState::Unchecked
                                }),
                                invalid: Some(terms_invalid),
                                on_checked_change: move |next: CheckedState| {
                                    accept_terms.set_value(next == CheckedState::Checked);
                                    accept_terms.blur();
                                },
                            }
                            Field::Content {
                                Field::Label {
                                    r#for: "forms-demo-terms",
                                    "Accept terms and conditions"
                                }
                                Field::Description {
                                    "You agree to our Terms of Service and Privacy Policy."
                                }
                                if terms_invalid {
                                    Field::Error {
                                        errors: terms_errors,
                                    }
                                }
                            }
                        }
                    }

                    div {
                        class: "flex items-center gap-2",
                        Button {
                            id: "forms-demo-submit",
                            r#type: ButtonType::Button,
                            disabled: is_submitting,
                            on_press: move |_| trigger_submit(),
                            if is_submitting {
                                "Saving..."
                            } else {
                                "Save Profile"
                            }
                        }
                        Button {
                            r#type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            on_press: move |_| {
                                form.reset();
                                submit_status.set(None);
                                submitted_payload.set(None);
                            },
                            "Reset"
                        }
                    }

                    div {
                        class: "rounded-md border bg-muted/40 p-3 text-xs",
                        div {
                            class: "flex items-center justify-between font-medium text-foreground",
                            span { "Submission Readout" }
                            span { class: "text-muted-foreground", "Attempts: {attempts}" }
                        }
                        if let Some(status) = submit_status() {
                            p { class: "mt-1.5 text-muted-foreground", "{status}" }
                        } else {
                            p {
                                class: "mt-1.5 text-muted-foreground",
                                "Complete the fields and submit to inspect the validated payload."
                            }
                        }
                        if let Some(payload) = submitted_payload() {
                            pre {
                                class: "mt-2 overflow-x-auto rounded bg-background p-2 font-mono text-[11px] leading-relaxed",
                                "username: {payload.username}\nemail: {payload.email}\nrole: {payload.role}\nmarketing_emails: {payload.marketing_emails}\naccept_terms: {payload.accept_terms}"
                            }
                        }
                    }
                }
            }
        }
    }
}
