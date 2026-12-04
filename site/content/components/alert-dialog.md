---
title: Alert Dialog
description: A modal dialog that interrupts the user with important content and expects a response.
section: Components
order: 200
---

<ComponentPreview name="alert-dialog-demo" description="Confirmation Alert Dialog with destructive action and cancel button." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add alert-dialog
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="alert-dialog" title="src/components/ui/alert_dialog.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
    AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
    AlertDialogTrigger, ButtonVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        AlertDialog {
            AlertDialogTrigger { "Delete account" }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Are you absolutely sure?" }
                    AlertDialogDescription {
                        "This action cannot be undone. This will permanently delete your account."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction { variant: ButtonVariant::Destructive, "Continue" }
                }
            }
        }
    }
}
```

## Accessibility

`AlertDialog` wraps `monoxus::alert_dialog` primitives with `role="alertdialog"`, `aria-modal="true"`, and deterministic `aria-labelledby` / `aria-describedby` wiring to `AlertDialogTitle` and `AlertDialogDescription`. Unlike a standard `Dialog`, clicking the backdrop overlay does not dismiss an alert dialog; users must explicitly choose `AlertDialogCancel`, `AlertDialogAction`, or press `Escape`. `AlertDialogContent` supports `AlertDialogSize::Default` and `AlertDialogSize::Sm` via `data-size` for consistent layout across Web and Blitz Native.
