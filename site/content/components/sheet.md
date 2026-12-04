---
title: Sheet
description: Extends the Dialog component to display content that complements the main content of the screen.
section: Components
order: 250
---

<ComponentPreview name="sheet-demo" description="Slide-over Sheet panel anchored to the right edge with header, footer, and close button." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="sheet" title="src/components/ui/sheet.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter,
    SheetHeader, SheetSide, SheetTitle, SheetTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Sheet {
            SheetTrigger { "Open Sheet" }
            SheetContent { side: SheetSide::Right,
                SheetHeader {
                    SheetTitle { "Edit profile" }
                    SheetDescription {
                        "Make changes to your profile here. Click save when you are done."
                    }
                }
                SheetFooter {
                    SheetClose {
                        Button { "Save changes" }
                    }
                }
            }
        }
    }
}
```

## Accessibility

`Sheet` composes atop `monoxus::dialog` primitives with `role="dialog"`, modal focus trapping, scroll locking, `Escape` / backdrop dismissal, and deterministic `aria-labelledby` / `aria-describedby` wiring to `SheetTitle` and `SheetDescription`. `SheetContent` accepts `SheetSide::{Top, Right, Bottom, Left}` (default `Right`), emits `data-side`, and renders an accessible close button when `show_close_button` is `true` across both Web and Blitz Native.
