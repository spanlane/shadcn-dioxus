---
title: Message
description: Displays structured chat messages with avatar, header, content, and footer slots.
section: Components
order: 75
---

<ComponentPreview name="message-demo" description="MessageGroup with aligned Message items, avatars, headers, content, and footers." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add message
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="message" title="src/components/ui/message.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Message, MessageAlign, MessageAvatar, MessageContent, MessageFooter, MessageGroup,
    MessageHeader,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        MessageGroup {
            Message { align: MessageAlign::Start, has_footer: true,
                MessageAvatar { "JD" }
                MessageHeader { "Jane Doe" }
                MessageContent { "Ready to review the Wave B1 PR." }
                MessageFooter { "Just now" }
            }
        }
    }
}
```

## Accessibility

For Blitz Native compatibility where CSS `:has()` selectors are not evaluated, pass `has_footer: true` on `Message` when rendering a `MessageFooter`, and `ghost_bubble: true` when pairing with a ghost bubble layout.
