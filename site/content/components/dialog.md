---
title: Dialog
description: A window overlaid on either the primary window or another dialog window, rendering the content underneath inert.
section: Components
order: 210
---

<ComponentPreview name="dialog-demo" description="Modal Dialog with form fields, header, footer, and close button." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="dialog" title="src/components/ui/dialog.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Dialog {
            DialogTrigger { "Edit Profile" }
            DialogContent {
                DialogHeader {
                    DialogTitle { "Edit profile" }
                    DialogDescription {
                        "Make changes to your profile here. Click save when you are done."
                    }
                }
                DialogFooter {
                    DialogClose {
                        Button { "Save changes" }
                    }
                }
            }
        }
    }
}
```

## Accessibility

`Dialog` wraps `monoxus::dialog` primitives with `role="dialog"`, modal focus trapping, scroll locking, `Escape` / outside-click dismissal, and deterministic `aria-labelledby` / `aria-describedby` links to `DialogTitle` and `DialogDescription`. `DialogContent` renders `DialogPortal`, `DialogOverlay`, and an accessible close button (`sr-only` label) when `show_close_button` is `true` (default), working consistently in both Web and Blitz Native.
