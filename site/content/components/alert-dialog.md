---
title: Alert Dialog
description: A modal dialog that interrupts the user with important content and expects a response.
section: Components
order: 200
---

<ComponentPreview
  name="alert-dialog-demo"
  previewClassName="h-56"
  description="Confirmation Alert Dialog with cancel and continue actions."
/>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the required shadcn-dioxus components:</Step>

```bash
shadcn-dioxus add button
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="alert-dialog" title="src/components/ui/alert_dialog.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
    AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
    AlertDialogTrigger, Button, ButtonVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        AlertDialog {
            AlertDialogTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Show Dialog"
                        }
                    }
                }),
            }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Are you absolutely sure?" }
                    AlertDialogDescription {
                        "This action cannot be undone. This will permanently delete your account from our servers."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction { "Continue" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build an `AlertDialog`:

```text
AlertDialog
├── AlertDialogTrigger
└── AlertDialogContent
    ├── AlertDialogHeader
    │   ├── AlertDialogMedia
    │   ├── AlertDialogTitle
    │   └── AlertDialogDescription
    └── AlertDialogFooter
        ├── AlertDialogCancel
        └── AlertDialogAction
```

## Basic

A basic alert dialog with a title, description, and cancel and continue buttons.

<ComponentPreview name="alert-dialog-basic" previewClassName="h-56" />

## Small

Use `size: AlertDialogSize::Sm` on `AlertDialogContent` to render a compact alert dialog.

<ComponentPreview name="alert-dialog-small" previewClassName="h-56" />

## Media

Use the `AlertDialogMedia` component to display an icon or graphic inside the dialog header.

<ComponentPreview name="alert-dialog-media" previewClassName="h-56" />

## Small with Media

Combine `size: AlertDialogSize::Sm` with `AlertDialogMedia` for compact confirmation prompts.

<ComponentPreview name="alert-dialog-small-media" previewClassName="h-56" />

## Destructive

Use `variant: ButtonVariant::Destructive` on `AlertDialogAction` and destructive styling on `AlertDialogMedia` for irreversible actions.

<ComponentPreview name="alert-dialog-destructive" previewClassName="h-56" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="alert-dialog-rtl"
  direction="rtl"
  previewClassName="h-56"
/>

## API Reference

### AlertDialog

Root state provider managing open state for the alert dialog.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `open` | `Option<bool>` | `None` | Controlled open state. |
| `default_open` | `bool` | `false` | Initial open state when uncontrolled. |
| `on_open_change` | `Option<EventHandler<bool>>` | `None` | Callback fired when the dialog opens or closes. |

### AlertDialogTrigger

Interactive trigger that opens the alert dialog. Use the `child` callback to compose with [`Button`](/docs/components/button) without nesting `<button>` elements.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `disabled` | `bool` | `false` | Prevents the trigger from opening the dialog. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback receiving trigger attributes. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the trigger. |

### AlertDialogContent

Portaled modal surface paired with a backdrop overlay.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `size` | `AlertDialogSize` | `AlertDialogSize::Default` | Dialog width and footer grid layout (`Default` or `Sm`). |
| `force_mount` | `bool` | `false` | Keeps overlay and content mounted when closed. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the dialog surface. |

### AlertDialogAction & AlertDialogCancel

Action buttons that close the alert dialog on activation.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `ButtonVariant` | `Default` (Action) / `Outline` (Cancel) | Button style variant. |
| `size` | `ButtonSize` | `ButtonSize::Default` | Button size. |
| `on_click` | `Option<EventHandler<MouseEvent>>` | `None` | Click handler invoked alongside closing the dialog. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the button. |

## Accessibility

`AlertDialog` implements the WAI-ARIA Alert Dialog pattern with `role="alertdialog"`, `aria-modal="true"`, and automatic `aria-labelledby` and `aria-describedby` associations to `AlertDialogTitle` and `AlertDialogDescription`. Focus moves to `AlertDialogCancel` on open so destructive actions cannot be accidentally confirmed with `Enter`. Unlike a standard [`Dialog`](/docs/components/dialog), clicking outside the backdrop does not dismiss an alert dialog; users must choose an explicit action or press `Escape`.
