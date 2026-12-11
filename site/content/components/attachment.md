---
title: Attachment
description: Displays a file or image attachment with media, metadata, upload state, and actions.
section: Components
order: 125
---

<ComponentPreview
  name="attachment-demo"
  previewClassName="h-auto bg-surface dark:bg-background"
  description="Vertical image attachments in an AttachmentGroup alongside uploading and completed file cards."
/>

The `Attachment` component displays a file or image attachment, its media, name, and metadata, with optional actions and upload state. Use it for files and images in chat composers, message threads, and upload lists.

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the required shadcn-dioxus components:</Step>

```bash
shadcn-dioxus add button
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="attachment" title="src/components/ui/attachment.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use dioxus_icons::lucide::{FileText, X};
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentMedia, AttachmentTitle,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Attachment { has_media: true, has_content: true,
            AttachmentMedia {
                FileText { class: "size-4", "aria-hidden": "true" }
            }
            AttachmentContent {
                AttachmentTitle { "sales-dashboard.pdf" }
                AttachmentDescription { "PDF · 2.4 MB" }
            }
            AttachmentActions {
                AttachmentAction { "aria-label": "Remove sales-dashboard.pdf",
                    X { class: "size-3.5", "aria-hidden": "true" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build an attachment:

```text
Attachment
├── AttachmentMedia
├── AttachmentContent
│   ├── AttachmentTitle
│   └── AttachmentDescription
├── AttachmentActions
│   └── AttachmentAction
└── AttachmentTrigger
```

Use `AttachmentGroup` to lay out multiple attachments in a scrollable row:

```text
AttachmentGroup
├── Attachment
└── Attachment
```

## Features

- Icon and image media through `AttachmentMedia`
- Upload states (`Idle`, `Uploading`, `Processing`, `Error`, and `Done`) with built-in styling
- Three density sizes (`Default`, `Sm`, `Xs`) and `Horizontal` or `Vertical` orientation
- A full-card `AttachmentTrigger` that opens a link or dialog while actions stay independently clickable
- Horizontally scrollable, snapping `AttachmentGroup`
- Customizable styling through the `class` prop on every part

## Image

Set `variant: AttachmentMediaVariant::Image` on `AttachmentMedia` and render an `<img>` inside it. Use `orientation: AttachmentOrientation::Vertical` to stack the media above the content.

<ComponentPreview
  name="attachment-image"
  previewClassName="h-auto bg-surface dark:bg-background"
/>

## States

Set `state` to reflect the upload lifecycle across `Idle`, `Uploading`, `Processing`, `Error`, and `Done`.

<ComponentPreview
  name="attachment-states"
  previewClassName="h-auto bg-surface dark:bg-background"
/>

## Sizes

Use `size` to switch between `AttachmentSize::Default`, `AttachmentSize::Sm`, and `AttachmentSize::Xs`.

<ComponentPreview
  name="attachment-sizes"
  previewClassName="h-auto bg-surface dark:bg-background"
/>

## Group

Wrap attachments in `AttachmentGroup` to lay them out in a horizontally scrollable, snapping row.

<ComponentPreview
  name="attachment-group"
  previewClassName="h-auto bg-surface dark:bg-background"
/>

## Trigger

Add an `AttachmentTrigger` to make the whole card open a link or [`Dialog`](/docs/components/dialog). It fills the card behind `AttachmentActions`, so individual action buttons remain clickable.

<ComponentPreview
  name="attachment-trigger"
  previewClassName="h-auto bg-surface dark:bg-background"
/>

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Attachment, AttachmentTrigger, Dialog, DialogContent, DialogTrigger,
};

#[component]
pub fn AttachmentDialogExample() -> Element {
    rsx! {
        Dialog {
            Attachment { interactive: true, has_media: true, has_content: true,
                // media, content, actions
                DialogTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            AttachmentTrigger {
                                "aria-label": "Preview research-summary.pdf",
                                attributes: attrs,
                            }
                        }
                    }),
                }
            }
            DialogContent {
                // preview body
            }
        }
    }
}
```

## Accessibility

`AttachmentAction` renders a [`Button`](/docs/components/button) and `AttachmentTrigger` renders a `<button>` (or a custom element via `child`). Follow the guidelines below so both controls are operable and clearly announced.

### Label icon-only actions

`AttachmentAction` is typically icon-only, so provide an `aria-label` describing both the action and the target file.

```rust showLineNumbers
AttachmentAction { "aria-label": "Remove sales-dashboard.pdf",
    X { class: "size-3.5", "aria-hidden": "true" }
}
```

### Label the trigger

`AttachmentTrigger` covers the card without visible text of its own, so always give it an `aria-label` explaining what activating it does.

```rust showLineNumbers
AttachmentTrigger {
    child: Callback::new(move |attrs: Vec<Attribute>| {
        rsx! {
            a {
                href: url,
                target: "_blank",
                rel: "noreferrer",
                "aria-label": "Open workspace.png",
                ..attrs,
            }
        }
    }),
}
```

Because `AttachmentTrigger` sits behind `AttachmentActions` in stacking order, the full-card trigger and action buttons remain independently focusable and clickable.

### Keyboard scrolling

An `AttachmentGroup` scrolls horizontally. When attachments contain interactive triggers or actions, keyboard users reach off-screen cards by tabbing through them. For a row of non-interactive attachments, add `tabindex: "0"`, `role: "group"`, and an `aria-label` on `AttachmentGroup` so keyboard users can scroll it.

### Meaning beyond color

The `AttachmentState::Error` state uses a destructive treatment. Keep the failure reason in `AttachmentDescription` so error states are never conveyed by color alone.

## API Reference

### Attachment

The root attachment container.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `state` | `AttachmentState` | `AttachmentState::Done` | Upload lifecycle state (`Idle`, `Uploading`, `Processing`, `Error`, `Done`). |
| `size` | `AttachmentSize` | `AttachmentSize::Default` | Density size (`Default`, `Sm`, `Xs`). |
| `orientation` | `AttachmentOrientation` | `AttachmentOrientation::Horizontal` | Places media beside (`Horizontal`) or above (`Vertical`) the content. |
| `interactive` | `bool` | `false` | Applies hover background styling when an `AttachmentTrigger` is present. |
| `has_content` | `bool` | `false` | Applies content padding and vertical width rules when `AttachmentContent` is rendered. |
| `has_media` | `bool` | `false` | Applies media padding when `AttachmentMedia` is rendered. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the root container. |

### AttachmentMedia

The media slot for an icon or thumbnail image preview.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `AttachmentMediaVariant` | `AttachmentMediaVariant::Icon` | Renders either an icon slot (`Icon`) or an aspect-square image frame (`Image`). |
| `class` | `Option<String>` | `None` | Additional classes merged onto the media slot. |

### AttachmentContent

Wraps `AttachmentTitle` and `AttachmentDescription`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the content column. |

### AttachmentTitle

Truncated filename or primary label.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the title element. |

### AttachmentDescription

Secondary metadata such as file type, size, or transfer status.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the description element. |

### AttachmentActions

Container for one or more action buttons aligned to the end of the card.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the actions group. |

### AttachmentAction

Compact action button built on [`Button`](/docs/components/button).

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `ButtonVariant` | `ButtonVariant::Ghost` | Button style variant. |
| `size` | `ButtonSize` | `ButtonSize::IconXs` | Button size. |
| `on_press` / `on_click` | `Option<EventHandler<...>>` | `None` | Press and click handlers forwarded to `Button`. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the button. |

### AttachmentTrigger

Full-card overlay trigger that activates the attachment behind `AttachmentActions`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `r#type` | `Option<String>` | `Some("button")` | HTML button `type` when rendered as `<button>`. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering an `<a>` or custom trigger element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the trigger. |

### AttachmentGroup

Horizontally scrollable, snapping container for multiple `Attachment` cards.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the group container. |
