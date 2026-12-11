---
title: Message
description: Displays a message in a conversation, with optional avatar, header, footer, and alignment.
section: Components
order: 75
---

<ComponentPreview name="message-demo" previewClassName="h-auto" />

The `Message` component lays out a single message in a conversation. It handles the avatar, alignment, header, and footer around the message surface.

For AI apps, you can render reasoning steps, tool calls, and assistant responses using `Message` alongside [`Bubble`](/docs/components/bubble) and [`Marker`](/docs/components/marker).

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

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="message" title="src/components/ui/message.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Bubble, BubbleContent, Message, MessageAvatar,
    MessageContent, MessageFooter, MessageHeader,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Message { has_footer: true,
            MessageAvatar {
                Avatar {
                    AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                    AvatarFallback { "CN" }
                }
            }
            MessageContent {
                MessageHeader { "Jane Doe" }
                Bubble {
                    BubbleContent { "How can I help you today?" }
                }
                MessageFooter { "Just now" }
            }
        }
    }
}
```

<Callout>
`Message` owns the row layout—avatar, alignment, header, and footer. Place `MessageHeader`, [`Bubble`](/docs/components/bubble), and `MessageFooter` inside `MessageContent`. For the scroll container around a conversation, use [`MessageScroller`](/docs/components/message-scroller).
</Callout>

## Composition

Use the following composition to build a message:

```text
Message
├── MessageAvatar
└── MessageContent
    ├── MessageHeader
    ├── Bubble
    └── MessageFooter
```

Use `MessageGroup` to stack consecutive messages from the same sender:

```text
MessageGroup
├── Message
└── Message
```

## Features

- Start and end alignment for receiver and sender rows via the `align` prop
- Avatar slot that anchors to the bottom of the message and stays clear of the footer
- Header and footer slots for sender names, delivery status, and message actions
- Footer follows the message side so actions stay aligned on `MessageAlign::End` rows
- Group wrapper for stacking consecutive messages from the same sender
- Customizable styling through the `class` prop on every part

## Variants

Combine `Message` with [`Bubble`](/docs/components/bubble) variants—including unframed `BubbleVariant::Ghost` with `ghost_bubble: true` for assistant prose.

<ComponentPreview name="message-variants" previewClassName="h-auto" />

## Avatar

Use `MessageAvatar` to render an [`Avatar`](/docs/components/avatar) next to the message. Set `align: MessageAlign::End` on `Message` to align the avatar to the inline end.

<ComponentPreview name="message-avatar" previewClassName="h-auto" />

| Align | Description |
| --- | --- |
| `Start` | Aligns the message to the inline start of the conversation. |
| `End` | Aligns the message to the inline end of the conversation. |

## Group

Use `MessageGroup` to stack consecutive messages from the same sender. Render an empty `MessageAvatar {}` on earlier messages to keep them aligned with the avatar on the last row.

<ComponentPreview name="message-group" previewClassName="h-auto" />

## Header and Footer

Place `MessageHeader` above the bubble for a sender name and `MessageFooter` below it for delivery or read metadata.

<ComponentPreview name="message-header-footer" previewClassName="h-auto" />

## Actions

Place message-level actions such as copy, feedback, or retry buttons inside `MessageFooter`.

<ComponentPreview name="message-actions" previewClassName="h-auto" />

## Streaming

Pair `Message` with a [`Marker`](/docs/components/marker) using `role: "status"`, [`Spinner`](/docs/components/spinner), and the `.shimmer` utility for in-progress responses.

<ComponentPreview name="message-streaming" previewClassName="h-auto" />

## Attachments

Compose [`Attachment`](/docs/components/attachment) cards inside `MessageContent` above or below a bubble.

<ComponentPreview name="message-attachments" previewClassName="h-auto" />

## Thread

Combine `MessageGroup`, `MessageHeader`, `MessageFooter`, [`BubbleReactions`](/docs/components/bubble), and [`Marker`](/docs/components/marker) dividers for full multi-turn threads.

<ComponentPreview name="message-thread" previewClassName="h-auto" />

## Accessibility

`Message` is a presentational layout wrapper. Accessibility comes from the semantic content placed inside it.

### Label Icon-Only Actions

Action buttons inside `MessageFooter` are typically icon-only, so provide a descriptive `"aria-label"` on each button.

```rust showLineNumbers
MessageFooter {
    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Icon, "aria-label": "Copy",
        Copy { class: "size-4", "aria-hidden": "true" }
    }
}
```

### Status Updates

For streaming or in-progress states, use a [`Marker`](/docs/components/marker) with `role: "status"` so assistive technology announces updates as they appear.

```rust showLineNumbers
Message {
    MessageContent {
        Marker { role: "status",
            MarkerIcon { Spinner {} }
            MarkerContent { class: "shimmer", "Checking the logs..." }
        }
    }
}
```

## API Reference

### Message

The message row wrapper.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `align` | `MessageAlign` | `MessageAlign::Start` | Inline alignment (`Start` or `End`). |
| `has_footer` | `bool` | `false` | Offsets `MessageAvatar` upward to align with the bubble when a `MessageFooter` is present. |
| `ghost_bubble` | `bool` | `false` | Resets horizontal header and footer padding when pairing with `BubbleVariant::Ghost`. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the row container. |

### MessageGroup

Groups consecutive messages from the same sender.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the group container. |

### MessageAvatar

Avatar slot aligned to the bottom of the message.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the avatar slot. |

### MessageContent

Vertical flex column wrapping `MessageHeader`, `Bubble`, and `MessageFooter`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the content column. |

### MessageHeader

Metadata row displayed above the message body.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the header row. |

### MessageFooter

Metadata and actions row displayed below the message body. Aligns to the message side.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the footer row. |
