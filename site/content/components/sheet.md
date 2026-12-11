---
title: Sheet
description: Extends the Dialog component to display content that complements the main content of the screen.
section: Components
order: 250
---

<ComponentPreview
  name="sheet-demo"
  description="Slide-over Sheet panel anchored to the viewport edge with header, form fields, footer, and close actions."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add sheet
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

<ComponentSource name="sheet" title="src/components/ui/sheet.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Use the `child` callback on `SheetTrigger` and `SheetClose` when rendering a `Button` so the trigger attributes merge onto a single `<button>` element instead of nesting buttons:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter,
    SheetHeader, SheetSide, SheetTitle, SheetTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Sheet {
            SheetTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open"
                        }
                    }
                }),
            }
            SheetContent {
                side: SheetSide::Right,
                SheetHeader {
                    SheetTitle { "Are you absolutely sure?" }
                    SheetDescription {
                        "This action cannot be undone."
                    }
                }
                SheetFooter {
                    SheetClose {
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

Use the following composition to build a `Sheet`:

```text
Sheet
├── SheetTrigger
└── SheetContent
    ├── SheetHeader
    │   ├── SheetTitle
    │   └── SheetDescription
    └── SheetFooter
        └── SheetClose
```

## Side

Use the `side` prop on `SheetContent` to set the edge of the screen where the sheet appears. Accepted values are `SheetSide::Top`, `SheetSide::Right`, `SheetSide::Bottom`, and `SheetSide::Left`.

<ComponentPreview name="sheet-side" />

## No Close Button

Pass `show_close_button: false` on `SheetContent` to hide the corner close button.

<ComponentPreview name="sheet-no-close-button" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="sheet-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Sheet` | `open`, `default_open`, `on_open_change`, `mode` | Root state provider managing modal (`DialogMode::Modal`) or non-modal open state. |
| `SheetTrigger` | `disabled`, `child`, `class` | Trigger element opening the sheet; use `child` when composing with `Button`. |
| `SheetContent` | `side`, `show_close_button`, `force_mount`, `keep_mounted`, `escape_key_down_behavior`, `interact_outside_behavior`, `class` | Portaled slide-over panel anchored to `SheetSide::{Top, Right, Bottom, Left}` (`Right` by default) with an optional corner close button. |
| `SheetHeader` | `class` | Vertical header container for `SheetTitle` and `SheetDescription`. |
| `SheetTitle` | `class`, `child` | Accessible heading linked via `aria-labelledby`. |
| `SheetDescription` | `class`, `child` | Accessible description linked via `aria-describedby`. |
| `SheetFooter` | `class` | Action row pinned to the bottom of the sheet (`mt-auto`). |
| `SheetClose` | `disabled`, `child`, `class` | Control that closes the enclosing sheet; use `child` when composing with `Button`. |
| `SheetPortal` / `SheetOverlay` | `host`, `disabled`, `force_mount` | Lower-level portal and backdrop primitives for custom layouts. |

## Accessibility

`Sheet` implements the WAI-ARIA Dialog pattern with `role="dialog"`, modal focus trapping, background scroll locking, `Escape` and outside-click dismissal, focus restoration to the trigger on close, and automatic `aria-labelledby` / `aria-describedby` wiring to `SheetTitle` and `SheetDescription`.
