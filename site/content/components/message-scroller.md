---
title: Message Scroller
description: A chat scroll container that anchors turns, opens saved transcripts, follows streamed responses, loads history without jumping, and jumps to any message.
section: Components
order: 350
---

<ComponentPreview
  name="message-scroller-demo"
  className="rounded-[34px] sm:rounded-4xl"
  previewClassName="h-auto theme-blue bg-surface dark:bg-background p-4 min-[480px]:p-8 min-[560px]:p-10 sm:px-10 sm:py-16"
/>

## What Makes a Great Streaming Chat Experience

Streaming breaks the naive bottom-pinned chat list model. Messages arrive in chunks while the reader may still be reading, scrolling, or inspecting an earlier answer.

`MessageScroller` is designed around preserving reader intent:

1. **Move only when the reader asked to move.** Auto-scroll should never be forced when someone is reading earlier messages.
2. **Follow only while at the live edge.** Keep streamed output in view while pinned to the end; release immediately when the reader scrolls up.
3. **Start a new turn near the top of the viewport.** Anchoring gives each new exchange room to grow into the screen without disorienting jumps.
4. **Keep previous context visible.** Leave a configurable peek of the preceding item above a newly anchored row.
5. **Preserve scroll position on prepend.** Loading older history above the viewport should never shift the message currently on screen.
6. **Make returning effortless.** Show a jump control only when content lies off-screen in that direction.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add message-scroller
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add shadcn-dioxus-primitives
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="message-scroller" title="src/components/ui/message_scroller.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Bubble, Message, MessageAlign, MessageScroller};
```

```rust showLineNumbers
rsx! {
    div { class: "h-96 rounded-lg border",
        MessageScroller::Provider {
            MessageScroller::Root {
                MessageScroller::Viewport {
                    MessageScroller::Content { class: "gap-4 p-4",
                        MessageScroller::Item { message_id: "m1", scroll_anchor: true,
                            Message::Root { align: MessageAlign::End,
                                Message::Content {
                                    Bubble::Root {
                                        Bubble::Content { "How does turn anchoring work?" }
                                    }
                                }
                            }
                        }
                        MessageScroller::Item { message_id: "m2",
                            Message::Root {
                                Message::Content {
                                    Bubble::Root {
                                        Bubble::Content {
                                            "Anchored turns settle near the top of the viewport so replies stream into view naturally."
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                MessageScroller::Button {}
            }
        }
    }
}
```

`MessageScroller` fills its parent container, so place it inside a height-constrained wrapper such as `h-96` or `flex-1 min-h-0`.

## Composition

```text
MessageScrollerProvider
└── MessageScroller
    ├── MessageScrollerViewport
    │   └── MessageScrollerContent
    │       ├── MessageScrollerItem
    │       └── MessageScrollerItem
    └── MessageScrollerButton
```

- **`MessageScrollerProvider`** — owns shared scroll state, configuration defaults, imperative commands, and visibility tracking for descendant and sibling controls.
- **`MessageScroller`** — the styled frame laying out the viewport, content, and floating jump controls.
- **`MessageScrollerViewport`** — the scrollable region handling user scroll intent and prepend preservation.
- **`MessageScrollerContent`** — the live transcript log container (`role="log"`).
- **`MessageScrollerItem`** — the row boundary for measurement, anchoring (`scroll_anchor`), visibility tracking, and `message_id` jumps.
- **`MessageScrollerButton`** — floating edge-jump button targeting `ButtonDirection::Start` or `ButtonDirection::End`.

## Core Concepts

### Anchoring Turns

Mark the starting row of a turn with `scroll_anchor: true` on `MessageScrollerItem`. When appended, the viewport moves that row near the top while keeping `scroll_previous_item_peek` pixels of the previous item visible above it.

<ComponentPreview
  name="message-scroller-anchoring"
  className="rounded-[34px] sm:rounded-4xl"
  previewClassName="h-auto theme-blue bg-surface dark:bg-background p-4 min-[480px]:p-8 min-[560px]:p-10 sm:px-10 sm:py-16"
/>

### Opening Saved Threads

Use `default_scroll_position` (`DefaultScrollPosition::Start`, `DefaultScrollPosition::LastAnchor`, or `DefaultScrollPosition::End`) to control where a saved transcript opens on its first non-empty render.

<ComponentPreview
  name="message-scroller-default-position"
  className="rounded-[34px] sm:rounded-4xl"
  previewClassName="h-auto theme-blue bg-surface dark:bg-background p-4 min-[480px]:p-8 min-[560px]:p-10 sm:px-10 sm:py-16"
  hideCode
/>

### Following the Live Edge

Enable `auto_scroll: true` on `MessageScrollerProvider` or `MessageScroller` to keep streamed additions in view while the reader stays at the live edge. Scrolling up releases auto-scroll immediately.

<ComponentPreview
  name="message-scroller-auto-scroll"
  previewClassName="h-auto bg-surface dark:bg-background p-4 sm:p-8"
/>

### Scroll Controls and Edge State

Place `MessageScrollerButton` with `ButtonDirection::Start` or `ButtonDirection::End` inside `MessageScroller`, and read live edge flags with `use_message_scroller_scrollable()`.

<ComponentPreview
  name="message-scroller-scroll-button"
  previewClassName="h-auto bg-surface dark:bg-background p-4 sm:p-8"
/>

### Streaming Responses

Combine `auto_scroll: true`, `scroll_anchor: true`, and `aria-busy` on `MessageScrollerContent` so streaming responses grow smoothly without overwhelming screen readers.

<ComponentPreview
  name="message-scroller-streaming"
  className="rounded-[34px] sm:rounded-4xl"
  previewClassName="h-auto theme-blue bg-surface dark:bg-background p-4 min-[480px]:p-8 min-[560px]:p-10 sm:px-10 sm:py-16"
/>

### Loading Earlier History

Keep `preserve_scroll_on_prepend: true` (enabled by default) and provide stable `message_id` values so prepending older messages keeps the currently visible row anchored in place.

<ComponentPreview
  name="message-scroller-load-history"
  className="rounded-[34px] sm:rounded-4xl"
  previewClassName="h-auto theme-blue bg-surface dark:bg-background p-4 min-[480px]:p-8 min-[560px]:p-10 sm:px-10 sm:py-16"
/>

### Jumping to Messages and Visibility

Use `use_message_scroller()` (`scroll_to_message`, `scroll_to_start`, `scroll_to_end`) and `use_message_scroller_visibility()` (`current_anchor_id`, `visible_message_ids`) from any component inside `MessageScrollerProvider`.

<ComponentPreview
  name="message-scroller-commands"
  className="rounded-[34px] sm:rounded-4xl"
  previewClassName="h-auto theme-blue bg-surface dark:bg-background p-4 min-[480px]:p-8 min-[560px]:p-10 sm:px-10 sm:py-16"
  hideCode
/>

## Performance

`MessageScrollerItem` applies `content-visibility: auto` and `contain-intrinsic-size` so off-screen rows remain in the DOM for text selection, find-in-page, and assistive technology while skipping unnecessary paint work. Visibility tracking only activates when a component subscribes via `use_message_scroller_visibility()`.

## Accessibility

- `MessageScrollerViewport` renders with `role="region"`, `aria-label="Messages"`, and `tabindex="0"` so keyboard users can focus and scroll the transcript directly.
- `MessageScrollerContent` sets `role="log"` and `aria-relevant="additions"`. Pass `"aria-busy": "true"` while tokens are actively streaming so announcements wait for completed updates.
- `MessageScrollerButton` toggles `inert`, `tabindex="-1"`, and `data-active="false"` when already at the target edge so inactive controls do not create extra focus stops.

## API Reference

### MessageScrollerProvider / MessageScroller

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `auto_scroll` | `Option<bool>` | `Some(false)` | Follow new content while pinned to the live edge. |
| `default_scroll_position` | `Option<DefaultScrollPosition>` | `Some(End)` | Initial scroll target (`Start`, `End`, or `LastAnchor`). |
| `scroll_edge_threshold` | `Option<f64>` | `Some(8.0)` | Pixel tolerance for start/end edge detection. |
| `scroll_previous_item_peek` | `Option<f64>` | `Some(64.0)` | Pixels of the preceding row kept visible above an anchored turn. |
| `scroll_margin` | `Option<f64>` | `Some(0.0)` | Margin offset applied to programmatic scroll alignments. |
| `preserve_scroll_on_prepend` | `Option<bool>` | `Some(true)` | Keeps the visible row stationary when prepending history (`MessageScroller` / `MessageScrollerViewport`). |
| `on_visibility_change` | `Option<EventHandler<MessageScrollerVisibilityState>>` | `None` | Callback fired when visible rows or active anchor change. |

### MessageScrollerItem

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `message_id` | `Option<String>` | `None` | Stable identifier used for prepend preservation, visibility tracking, and `scroll_to_message`. |
| `scroll_anchor` | `bool` | `false` | Marks this row as a turn anchor when appended or reopening with `LastAnchor`. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the item container. |

### MessageScrollerButton

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `direction` | `ButtonDirection` | `ButtonDirection::End` | Target edge (`Start` or `End`). |
| `behavior` | `ScrollBehavior` | `ScrollBehavior::Smooth` | Scroll animation behavior (`Auto`, `Instant`, or `Smooth`). |
| `variant` | `ButtonVariant` | `ButtonVariant::Secondary` | Visual button variant. |
| `size` | `ButtonSize` | `ButtonSize::IconSm` | Button size. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Custom render callback replacing the default `Button`. |

### Hooks

| Hook | Return Type | Description |
| --- | --- | --- |
| `use_message_scroller()` | `MessageScrollerHandle` | Exposes `scroll_to_start`, `scroll_to_end`, `scroll_to_message`, `mode`, `scrollable`, and `visibility`. |
| `use_message_scroller_scrollable()` | `MessageScrollerScrollable` | Subscribes to `start` and `end` edge scrollability flags. |
| `use_message_scroller_visibility()` | `MessageScrollerVisibilityState` | Subscribes to `current_anchor_id` and `visible_message_ids`. |
