---
title: Message Scroller
description: A conversational transcript scroller with stick-to-bottom tracking, prepend scroll preservation, and edge jump controls.
section: Components
order: 350
---

<ComponentPreview name="message-scroller-demo" description="Auto-scrolling message transcript with live append and floating scroll-to-bottom button." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="message-scroller" title="src/components/ui/message_scroller.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    MessageScroller, MessageScrollerButton, MessageScrollerContent,
    MessageScrollerItem, MessageScrollerViewport,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        MessageScroller { auto_scroll: true, class: "h-72 rounded-lg border",
            MessageScrollerViewport {
                MessageScrollerContent { class: "gap-2 p-4",
                    MessageScrollerItem { message_id: "m1",
                        div { class: "rounded-md bg-muted px-3 py-2 text-sm",
                            "Hello from the transcript."
                        }
                    }
                    MessageScrollerItem { message_id: "m2",
                        div { class: "rounded-md bg-primary px-3 py-2 text-sm text-primary-foreground",
                            "New messages stick to the bottom automatically."
                        }
                    }
                }
            }
            MessageScrollerButton {}
        }
    }
}
```

## Accessibility

`MessageScroller` wraps `shadcn-dioxus-primitives` (`shadcn_dioxus_primitives::message_scroller`), exposing `role="region"` with `aria-label="Messages"` and `tabindex="0"` on `MessageScrollerViewport`, and `role="log"` with `aria-relevant="additions"` on `MessageScrollerContent`. `MessageScrollerButton` toggles `inert` and `tabindex` based on edge visibility, while `MessageScrollerProvider` and hooks (`use_message_scroller`, `use_message_scroller_scrollable`, `use_message_scroller_visibility`) coordinate transcript state across Web and Blitz Native.
