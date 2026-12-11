---
title: Dialog
description: A window overlaid on either the primary window or another dialog window, rendering the content underneath inert.
section: Components
order: 210
---

<ComponentPreview
  name="dialog-demo"
  description="Modal Dialog with form fields, header, footer, and close actions."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add dialog
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the peer UI component `button` if you have not already.</Step>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="dialog" title="src/components/ui/dialog.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Use the `child` callback on `DialogTrigger` and `DialogClose` when rendering a `Button` so the trigger attributes merge onto a single `<button>` element instead of nesting buttons:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Dialog {
            DialogTrigger {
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
            DialogContent {
                DialogHeader {
                    DialogTitle { "Edit profile" }
                    DialogDescription {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                DialogFooter {
                    DialogClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    attributes: attrs,
                                    "Save changes"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Dialog`:

```text
Dialog
├── DialogTrigger
└── DialogContent
    ├── DialogHeader
    │   ├── DialogTitle
    │   └── DialogDescription
    └── DialogFooter
        └── DialogClose
```

## Custom Close Button

Compose a custom close action inside `DialogFooter` using `DialogClose` and the `child` callback.

<ComponentPreview name="dialog-custom-close-button" />

## No Close Button

Pass `show_close_button: false` on `DialogContent` to hide the corner close button.

<ComponentPreview name="dialog-no-close-button" />

## Sticky Footer

Keep footer actions pinned while a tall dialog body scrolls internally.

<ComponentPreview name="dialog-sticky-footer" />

## Scrollable Content

Constrain the body height with `overflow-y-auto` so long content scrolls while the header remains visible.

<ComponentPreview name="dialog-scrollable-content" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="dialog-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Dialog` | `open`, `default_open`, `on_open_change`, `mode` | Root state provider managing modal (`DialogMode::Modal`) or non-modal open state. |
| `DialogTrigger` | `disabled`, `child`, `class` | Trigger element opening the dialog; use `child` when composing with `Button`. |
| `DialogContent` | `show_close_button`, `force_mount`, `keep_mounted`, `escape_key_down_behavior`, `interact_outside_behavior`, `class` | Portaled dialog panel including backdrop overlay and optional corner close button (`show_close_button: true` by default). |
| `DialogHeader` | `class` | Vertical header container for `DialogTitle` and `DialogDescription`. |
| `DialogTitle` | `class`, `child` | Accessible heading linked via `aria-labelledby`. |
| `DialogDescription` | `class`, `child` | Accessible description linked via `aria-describedby`. |
| `DialogFooter` | `show_close_button`, `class` | Responsive action row with an optional built-in `Close` outline button. |
| `DialogClose` | `disabled`, `child`, `class` | Control that closes the enclosing dialog; use `child` when composing with `Button`. |
| `DialogPortal` / `DialogOverlay` | `host`, `disabled`, `force_mount` | Lower-level portal and backdrop primitives for custom layouts. |

## Accessibility

`Dialog` implements the WAI-ARIA Dialog pattern with `role="dialog"`, modal focus trapping, background scroll locking, `Escape` and outside-click dismissal, focus restoration to the trigger on close, and automatic `aria-labelledby` / `aria-describedby` wiring to `DialogTitle` and `DialogDescription`.
