---
title: Dialog
description: A window overlaid on either the primary window or another dialog window, rendering the content underneath inert.
section: Components
order: 210
links:
  doc: monoxus:dialog
  api: monoxus:dialog#api-reference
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
use shadcn_dioxus::{Button, ButtonVariant, Dialog};
```

```rust showLineNumbers
rsx! {
    Dialog::Root {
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
            Dialog::Header {
                Dialog::Title { "Edit profile" }
                Dialog::Description {
                    "Make changes to your profile here. Click save when you're done."
                }
            }
            Dialog::Footer {
                Dialog::Close {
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
