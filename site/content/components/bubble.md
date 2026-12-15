---
title: Bubble
description: Displays conversational content in a message bubble. Supports variants, alignment, grouping, reactions, and collapsible content.
section: Components
order: 30
---

<ComponentPreview
  name="bubble-demo"
  previewClassName="h-auto theme-blue"
  description="Grouped Bubble messages with start and end alignment, variants, and accessible emoji reactions."
/>

The `Bubble` component displays framed conversational content. Use it for chat text, short structured output, quoted replies, suggestions, and reactions.

For full-featured chat interfaces, use the [`Message`](/docs/components/message) component. `Bubble` is intentionally scoped to the bubble surface; place avatars, names, timestamps, metadata, and message-level actions in [`Message`](/docs/components/message).

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add bubble
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="bubble" title="src/components/ui/bubble.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::Bubble;
```

```rust showLineNumbers
rsx! {
    Bubble::Root {
        Bubble::Content { "I checked the registry output and removed the stale route." }
        Bubble::Reactions { role: "img", "aria-label": "Reaction: thumbs up",
            span { "👍" }
        }
    }
}
```

## Composition

Use the following composition to build a bubble:

```text
Bubble
├── BubbleContent
└── BubbleReactions
```

Use `BubbleGroup` to group consecutive bubbles from the same sender:

```text
BubbleGroup
├── Bubble
│   └── BubbleContent
└── Bubble
    └── BubbleContent
```

## Features

- Seven visual variants, from a strong primary bubble to unframed ghost content
- Start and end alignment for receiver and sender bubbles
- Reactions anchored to the bubble edge with configurable `side` and `align`
- Bubbles size to their content up to 80% of the container width (with `Ghost` spanning full width)
- Polymorphic content via `child` for interactive link and button bubbles
- Customizable styling through the `class` prop on every part

## Variants

Use `variant` to change the visual treatment of the bubble.

<ComponentPreview name="bubble-variants" previewClassName="h-auto theme-blue" />

| Variant | Description |
| --- | --- |
| `Default` | A strong primary bubble, usually for the current user. |
| `Secondary` | The standard neutral bubble for conversation content. |
| `Muted` | A lower-emphasis bubble for quiet supporting content. |
| `Tinted` | A subtle primary-tinted bubble. |
| `Outline` | A bordered bubble for secondary or rich content. |
| `Ghost` | Unframed content for assistant text or rich prose spanning the full width. |
| `Destructive` | A destructive bubble for errors or failed actions. |

## Alignment

Use `align` on `Bubble` to align the bubble to the `Start` or `End` of the conversation.

<ComponentPreview name="bubble-alignment" previewClassName="h-auto theme-blue" />

| Align | Description |
| --- | --- |
| `Start` | Aligns the bubble to the inline start of the conversation. |
| `End` | Aligns the bubble to the inline end of the conversation. |

When building full chat threads, prefer alignment on the [`Message`](/docs/components/message) container rather than setting `align` on every nested bubble.

## Bubble Group

Use `BubbleGroup` to group consecutive bubbles from the same sender. Set `align` on each `Bubble` rather than on `BubbleGroup`.

```text
BubbleGroup
├── Bubble
│   └── BubbleContent
└── Bubble
    └── BubbleContent
```

<ComponentPreview name="bubble-group-demo" previewClassName="h-auto theme-blue" />

## Links and Buttons

Turn a bubble into a clickable button or link by passing a `child` callback to `BubbleContent`.

<ComponentPreview name="bubble-link-button" previewClassName="h-auto theme-blue" />

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleContent, BubbleVariant};

#[component]
pub fn BubbleButtonExample() -> Element {
    rsx! {
        Bubble { variant: BubbleVariant::Muted,
            BubbleContent {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        button { r#type: "button", ..attrs, "Click here" }
                    }
                }),
            }
        }
    }
}
```

## Reactions

Use `BubbleReactions` to attach emoji reactions or quick action buttons to the bubble edge. Configure `side` (`Top` or `Bottom`) and `align` (`Start` or `End`), and leave vertical gap between rows because reactions overlap the bubble edge.

<ComponentPreview name="bubble-reactions" previewClassName="h-auto theme-blue" />

## Show More / Collapsible

Compose long bubble content with [`Collapsible`](/docs/components/collapsible) and a `CollapsibleTrigger` button to toggle between a compact preview and the full message.

<ComponentPreview name="bubble-collapsible" previewClassName="h-auto theme-blue" />

## Tooltip

Compose `BubbleReactions` with [`Tooltip`](/docs/components/tooltip) to reveal read receipts or timestamps on hover and focus.

<ComponentPreview name="bubble-tooltip" previewClassName="h-auto theme-blue" />

## Popover

Pair a destructive bubble with [`Popover`](/docs/components/popover) to inspect detailed error output on demand.

<ComponentPreview name="bubble-popover" previewClassName="h-auto theme-blue" />

## Accessibility

`Bubble` renders the presentational message surface. Keep conversation-level semantics on the surrounding container and follow the guidelines below.

### Labeling Reactions

Reactions render as a row of emoji. Screen readers read each glyph individually without context and announce counters like `+8` as "plus eight". Group non-interactive emoji rows with `role: "img"` and a descriptive `"aria-label"` so assistive technology announces the summary once.

```rust showLineNumbers
BubbleReactions {
    role: "img",
    "aria-label": "Reactions: thumbs up, fire, and 8 more",
    span { "👍" }
    span { "🔥" }
    span { "+8" }
}
```

When reactions are interactive, pass `interactive: true` and render real `Button` controls with descriptive `"aria-label"` attributes for icon-only buttons.

```rust showLineNumbers
BubbleReactions { interactive: true,
    Button {
        variant: ButtonVariant::Secondary,
        size: ButtonSize::IconXs,
        "aria-label": "Thumbs up",
        ThumbsUp { class: "size-3.5", "aria-hidden": "true" }
    }
}
```

### Interactive Bubbles

When a bubble is clickable, render a semantic `<button>` or `<a>` through `BubbleContent`'s `child` callback so it receives keyboard focus, exposes the proper interactive role, and uses the built-in focus ring.

```rust showLineNumbers
Bubble { variant: BubbleVariant::Muted, align: BubbleAlign::End,
    BubbleContent {
        child: Callback::new(move |attrs: Vec<Attribute>| {
            rsx! {
                button { r#type: "button", ..attrs, "I forgot my password" }
            }
        }),
    }
}
```

### Meaning Beyond Color

Bubble variants signal role and tone with color. Pair color treatments with text, alignment, or icons so meaning is never conveyed by color alone—especially for `BubbleVariant::Destructive`.

## API Reference

### Bubble

The root bubble container.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `BubbleVariant` | `BubbleVariant::Default` | Visual treatment (`Default`, `Secondary`, `Muted`, `Tinted`, `Outline`, `Ghost`, `Destructive`). |
| `align` | `BubbleAlign` | `BubbleAlign::Start` | Inline alignment (`Start` or `End`). |
| `class` | `Option<String>` | `None` | Additional classes merged onto the root container. |

### BubbleContent

Primary content surface inside a `Bubble`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering a `<button>`, `<a>`, or custom element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the content surface. |

### BubbleReactions

Floating reaction bar anchored to the bubble edge.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `side` | `BubbleReactionsSide` | `BubbleReactionsSide::Bottom` | Vertical edge anchor (`Top` or `Bottom`). |
| `align` | `BubbleAlign` | `BubbleAlign::End` | Inline alignment (`Start` or `End`). |
| `interactive` | `bool` | `false` | Removes inner padding when rendering interactive `Button` controls inside the bar. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the reaction bar. |

### BubbleGroup

Groups consecutive bubbles from the same sender.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the group container. |
