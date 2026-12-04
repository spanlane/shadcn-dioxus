---
title: Attachment
description: Displays a file or media attachment card with state, metadata, and actions.
section: Components
order: 125
---

<ComponentPreview name="attachment-demo" description="Attachment items across idle, uploading, error, and done states inside an AttachmentGroup." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add attachment
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="attachment" title="src/components/ui/attachment.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentMediaVariant, AttachmentSize, AttachmentState,
    AttachmentTitle,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        AttachmentGroup {
            Attachment {
                state: AttachmentState::Done,
                size: AttachmentSize::Default,
                has_media: true,
                has_content: true,
                AttachmentMedia { variant: AttachmentMediaVariant::Icon, "PDF" }
                AttachmentContent {
                    AttachmentTitle { "quarterly-report.pdf" }
                    AttachmentDescription { "2.4 MB" }
                }
                AttachmentActions {
                    AttachmentAction { "Remove" }
                }
            }
        }
    }
}
```

## Accessibility

`AttachmentAction` wraps `Button` with `Ghost` and `IconXs` defaults for keyboard-focusable action triggers, and `AttachmentTrigger` supports polymorphic `child` rendering. For Blitz Native compatibility where CSS `:has()` selectors are not evaluated, pass `interactive: true`, `has_content: true`, or `has_media: true` on `Attachment` to apply the matching layout and hover styles.
