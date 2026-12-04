---
title: Forms
description: Build statically typed, validated forms with formoxus and shadcn-dioxus Field components across Web and Blitz Native.
section: Get Started
order: 60
---

<ComponentPreview name="forms-demo" description="Validated profile form powered by formoxus and shadcn-dioxus Field, Input, Select, Switch, and Checkbox components." />

## Overview

`shadcn-dioxus` pairs [`formoxus`](https://crates.io/crates/formoxus) — a headless, statically typed Dioxus form state engine — with `shadcn_dioxus::ui::field` (`Field`, `FieldLabel`, `FieldDescription`, `FieldError`) to build accessible forms that run identically on Web WASM and Blitz Native with zero `web-sys` or `tokio` dependencies.

## Define a Form Model

Derive `formoxus::Form` on your form struct to generate typed `ProfileForm::fields()` accessors for every field:

```rust title="src/forms/profile.rs" showLineNumbers
use formoxus::{Form, FormModel};

#[derive(Clone, Debug, Default, PartialEq, Form)]
#[form(crate = "formoxus::formcore")]
pub struct ProfileForm {
    pub username: String,
    pub role: String,
    pub marketing_emails: bool,
    pub accept_terms: bool,
}
```

## Initialize State & Sync Validators

Use `use_form_with` to create a `FormHandle<ProfileForm>` and register field-level validators with `register_sync_field_validator`:

```rust title="src/forms/profile.rs" showLineNumbers
use dioxus::prelude::*;
use formoxus::{
    Form, FormModel, ManagedSubmitResult, SubmissionOutcome, ValidationTrigger, use_form_with,
};
use shadcn_dioxus::ui::button::{Button, ButtonType};
use shadcn_dioxus::ui::checkbox::{Checkbox, CheckedState};
use shadcn_dioxus::ui::field::{Field, FieldDescription, FieldError, FieldLabel};
use shadcn_dioxus::ui::input::Input;
use shadcn_dioxus::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use shadcn_dioxus::ui::switch::Switch;

#[component]
pub fn ProfileFormExample() -> Element {
    let form = use_form_with(ProfileForm::default, |core| {
        core.register_sync_field_validator(
            ProfileForm::fields().username(),
            ValidationTrigger::DYNAMIC,
            |value, _| {
                if value.trim().len() < 3 {
                    vec!["Username must be at least 3 characters.".to_string()]
                } else {
                    vec![]
                }
            },
        );
        core.register_sync_field_validator(
            ProfileForm::fields().role(),
            ValidationTrigger::DYNAMIC,
            |value, _| {
                if value.trim().is_empty() {
                    vec!["Please select a role.".to_string()]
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
                    vec!["You must accept the terms to continue.".to_string()]
                }
            },
        );
    });

    let username = form.field(ProfileForm::fields().username());
    let role = form.field(ProfileForm::fields().role());
    let marketing = form.field(ProfileForm::fields().marketing_emails());
    let terms = form.field(ProfileForm::fields().accept_terms());

    let username_invalid = username.is_invalid_visible();
    let username_errors = username.visible_errors();
    let role_invalid = role.is_invalid_visible();
    let role_errors = role.visible_errors();
    let terms_invalid = terms.is_invalid_visible();
    let terms_errors = terms.visible_errors();

    rsx! {
        form {
            class: "space-y-6",
            onsubmit: move |evt| {
                evt.prevent_default();
                let form = form;
                spawn(async move {
                    let _res: ManagedSubmitResult = form
                        .submit(|_snapshot| async move { SubmissionOutcome::Accepted })
                        .await;
                });
            },

            // Text Input
            Field { invalid: username_invalid,
                FieldLabel { "Username" }
                Input {
                    value: username.draft_or_display(),
                    placeholder: "shadcn",
                    "aria-invalid": if username_invalid { "true" } else { "false" },
                    oninput: move |evt: FormEvent| username.set_value(evt.value()),
                    onblur: move |_| username.blur(),
                }
                FieldDescription { "Your public display name." }
                if username_invalid {
                    FieldError { errors: username_errors }
                }
            }

            // Select
            Field { invalid: role_invalid,
                FieldLabel { "Role" }
                Select {
                    value: if role.value().is_empty() { None } else { Some(role.value()) },
                    on_value_change: move |next: Option<String>| {
                        role.set_value(next.unwrap_or_default());
                        role.blur();
                    },
                    SelectTrigger {
                        SelectValue { placeholder: "Select a role" }
                    }
                    SelectContent {
                        SelectItem { value: "engineer".to_string(), "Engineer" }
                        SelectItem { value: "designer".to_string(), "Designer" }
                    }
                }
                FieldDescription { "Controls default workspace permissions." }
                if role_invalid {
                    FieldError { errors: role_errors }
                }
            }

            // Switch
            Field {
                FieldLabel { "Marketing emails" }
                Switch {
                    checked: Some(marketing.value()),
                    on_checked_change: move |checked: bool| marketing.set_value(checked),
                }
                FieldDescription { "Receive product updates and release notes." }
            }

            // Checkbox
            Field { invalid: terms_invalid,
                FieldLabel { "Terms of service" }
                Checkbox {
                    checked: Some(if terms.value() {
                        CheckedState::Checked
                    } else {
                        CheckedState::Unchecked
                    }),
                    on_checked_change: move |state: CheckedState| {
                        terms.set_value(state == CheckedState::Checked);
                        terms.blur();
                    },
                }
                FieldDescription { "I agree to the terms and privacy policy." }
                if terms_invalid {
                    FieldError { errors: terms_errors }
                }
            }

            Button { r#type: ButtonType::Submit, "Save profile" }
        }
    }
}
```

## Binding Controls to `Field`

Each `FieldHandle<F, T>` exposes `.value()`, `.draft_or_display()`, `.set_value(value)`, `.blur()`, `.is_invalid_visible()`, and `.visible_errors()`, which map directly onto `shadcn_dioxus::ui::field`:

| Control | Value Binding | Change Callback |
| --- | --- | --- |
| `Input` | `value: handle.draft_or_display()` | `oninput: move \|evt\| handle.set_value(evt.value())` |
| `Select` | `value: Some(handle.value())` | `on_value_change: move \|v: Option<String>\| handle.set_value(v.unwrap_or_default())` |
| `Switch` | `checked: Some(handle.value())` | `on_checked_change: move \|v\| handle.set_value(v)` |
| `Checkbox` | `checked: Some(if handle.value() { CheckedState::Checked } else { CheckedState::Unchecked })` | `on_checked_change: move \|s\| handle.set_value(s == CheckedState::Checked)` |

## Accessibility

Pass `invalid: field.is_invalid_visible()` to `Field` so `data-invalid="true"` is emitted consistently in both Web and Blitz Native. `FieldError` deduplicates repeated error messages and announces validation updates through its ARIA live region.
