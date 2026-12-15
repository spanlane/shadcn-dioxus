---
title: Sheet
description: Extends the Dialog component to display content that complements the main content of the screen.
section: Components
order: 250
links:
  doc: monoxus:dialog
  api: monoxus:dialog#api-reference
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
use shadcn_dioxus::{Button, ButtonVariant, Sheet, SheetSide};
```

```rust showLineNumbers
rsx! {
    Sheet::Root {
        Sheet::Trigger {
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
        Sheet::Content {
            side: SheetSide::Right,
            Sheet::Header {
                Sheet::Title { "Are you absolutely sure?" }
                Sheet::Description {
                    "This action cannot be undone."
                }
            }
            Sheet::Footer {
                Sheet::Close {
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
