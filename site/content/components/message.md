---
title: Message
description: Displays structured chat messages with avatar, header, content, and footer slots.
section: Components
order: 75
---

<ComponentPreview name="message-demo" description="MessageGroup with aligned Message items, avatars, headers, content, and footers." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add message
```

### Or copy the component source

<ComponentSource name="message" title="src/components/ui/message.rs" />

</Steps>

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
