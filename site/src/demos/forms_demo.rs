use dioxus::prelude::*;
use formoxus::{
    Form, FormModel, ManagedSubmitResult, SubmissionOutcome, ValidationTrigger, use_form_with,
};
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardTitle,
    Checkbox, CheckedState, Field, FieldContent, FieldDescription, FieldError, FieldGroup,
    FieldLabel, FieldOrientation, Input, Select, SelectContent, SelectGroup, SelectItem,
    SelectLabel, SelectPosition, SelectTrigger, SelectValue, Switch,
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

    rsx! {
        Card {
            class: "w-full max-w-md",
            CardHeader {
                has_description: true,
                CardTitle { "Profile Settings" }
                CardDescription {
                    "Typed validation and managed submission powered by formoxus."
                }
            }
            CardContent {
                form {
                    class: "flex flex-col gap-5",
                    novalidate: true,
                    onsubmit: move |evt: FormEvent| {
                        evt.prevent_default();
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
                    },
                    FieldGroup {
                        Field {
                            invalid: username_invalid,
                            required: true,
                            FieldLabel {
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
                            FieldDescription {
                                "This is your public display handle."
                            }
                            if username_invalid {
                                FieldError {
                                    errors: username_errors,
                                }
                            }
                        }

                        Field {
                            invalid: email_invalid,
                            required: true,
                            FieldLabel {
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
                            FieldDescription {
                                "Used for security alerts and workspace invitations."
                            }
                            if email_invalid {
                                FieldError {
                                    errors: email_errors,
                                }
                            }
                        }

                        Field {
                            invalid: role_invalid,
                            required: true,
                            FieldLabel {
                                r#for: "forms-demo-role",
                                "Role"
                            }
                            Select {
                                value: Some(role.value()),
                                invalid: Some(role_invalid),
                                on_value_change: move |next: Option<String>| {
                                    role.set_value(next.unwrap_or_default());
                                    role.blur();
                                },
                                SelectTrigger {
                                    id: "forms-demo-role",
                                    class: "w-full",
                                    invalid: Some(role_invalid),
                                    on_blur: move |_| role.blur(),
                                    SelectValue { placeholder: "Select a role" }
                                }
                                SelectContent {
                                    position: SelectPosition::Popper,
                                    SelectGroup {
                                        SelectLabel { "Workspace Roles" }
                                        SelectItem { value: "developer", "Developer" }
                                        SelectItem { value: "designer", "Designer" }
                                        SelectItem { value: "manager", "Product Manager" }
                                        SelectItem { value: "security", "Security Engineer" }
                                    }
                                }
                            }
                            FieldDescription {
                                "Determines default permissions for new projects."
                            }
                            if role_invalid {
                                FieldError {
                                    errors: role_errors,
                                }
                            }
                        }

                        Field {
                            orientation: FieldOrientation::Horizontal,
                            class: "items-center justify-between rounded-md border p-3",
                            FieldContent {
                                FieldLabel {
                                    r#for: "forms-demo-marketing",
                                    "Marketing emails"
                                }
                                FieldDescription {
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

                        Field {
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
                            FieldContent {
                                FieldLabel {
                                    r#for: "forms-demo-terms",
                                    "Accept terms and conditions"
                                }
                                FieldDescription {
                                    "You agree to our Terms of Service and Privacy Policy."
                                }
                                if terms_invalid {
                                    FieldError {
                                        errors: terms_errors,
                                    }
                                }
                            }
                        }
                    }

                    div {
                        class: "flex items-center gap-2",
                        Button {
                            r#type: ButtonType::Submit,
                            disabled: is_submitting,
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
