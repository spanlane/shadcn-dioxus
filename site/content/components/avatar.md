---
title: Avatar
description: An image element with a fallback for representing the user.
section: Components
order: 130
---

<ComponentPreview
  name="avatar-demo"
  description="Avatars with images, fallback initials, status badges, and AvatarGroup."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add avatar
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="avatar" title="src/components/ui/avatar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarFallback, AvatarImage};

#[component]
pub fn Example() -> Element {
    rsx! {
        Avatar {
            AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
            AvatarFallback { "CN" }
        }
    }
}
```

## Composition

Use the following composition to build an `Avatar`:

```text
Avatar
├── AvatarImage
├── AvatarFallback
└── AvatarBadge
```

Use the following composition to build an `AvatarGroup`:

```text
AvatarGroup
├── Avatar
│   ├── AvatarImage
│   ├── AvatarFallback
│   └── AvatarBadge
├── Avatar
│   ├── AvatarImage
│   ├── AvatarFallback
│   └── AvatarBadge
└── AvatarGroupCount
```

## Basic

A basic avatar component with an image and a fallback.

<ComponentPreview name="avatar-basic" />

## Badge

Use the `AvatarBadge` component to add a status badge anchored to the bottom trailing corner of the avatar.

<ComponentPreview name="avatar-badge" />

Use the `class` prop to customize badge colors or dimensions:

```rust showLineNumbers
Avatar {
    AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
    AvatarFallback { "CN" }
    AvatarBadge { class: "bg-green-600 dark:bg-green-800" }
}
```

## Badge with Icon

You can place a compact icon inside `AvatarBadge`.

<ComponentPreview name="avatar-badge-icon" />

## Avatar Group

Use `AvatarGroup` to stack multiple avatars with overlapping rings.

<ComponentPreview name="avatar-group" />

## Avatar Group Count

Use `AvatarGroupCount` to show the number of additional avatars in a group.

<ComponentPreview name="avatar-group-count" />

## Avatar Group with Icon

You can also place an icon inside `AvatarGroupCount`.

<ComponentPreview name="avatar-group-count-icon" />

## Sizes

Use the `size` prop (`AvatarSize::Sm`, `AvatarSize::Default`, `AvatarSize::Lg`) to control the avatar size.

<ComponentPreview name="avatar-size" />

## Dropdown

Compose `Avatar` inside a `Button` passed to `DropdownMenuTrigger`'s `child` callback to build an interactive account menu.

<ComponentPreview name="avatar-dropdown" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="avatar-rtl"
  direction="rtl"
  previewClassName="h-72"
/>

## API Reference

### Avatar

Root container wrapping `AvatarImage`, `AvatarFallback`, and optional `AvatarBadge`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `size` | `AvatarSize` | `AvatarSize::Default` | Avatar dimensions (`Sm`, `Default`, or `Lg`). |
| `loading_status` | `Option<AvatarImageLoadingStatus>` | `None` | Controlled loading status override. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the root container. |

### AvatarImage

Displays the user image and coordinates loading state with `AvatarFallback`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `src` | `Option<String>` | `None` | Image source URL. |
| `alt` | `Option<String>` | `None` | Accessible alternative text for the image. |
| `on_loading_status_change` | `Option<EventHandler<AvatarImageLoadingStatus>>` | `None` | Callback fired when the image loading state changes. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the `<img>`. |

### AvatarFallback

Renders fallback initials or an icon while the image loads or if loading fails.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `delay_ms` | `Option<u64>` | `None` | Optional delay in milliseconds before showing the fallback. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the fallback container. |

### AvatarBadge

Small status indicator anchored to the bottom trailing corner of an `Avatar`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the badge indicator. |

### AvatarGroup

Overlapping horizontal stack of `Avatar` components.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the group container. |

### AvatarGroupCount

Overflow counter or icon tile displayed at the end of an `AvatarGroup`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `size` | `Option<AvatarSize>` | `None` | Optional explicit size matching sibling avatars (`Sm`, `Default`, or `Lg`). |
| `class` | `Option<String>` | `None` | Additional classes merged onto the count tile. |

## Accessibility

Always provide descriptive `alt` text on `AvatarImage` when the avatar conveys who is represented. `AvatarFallback` automatically renders while the image is loading or if it fails to load, ensuring users always see meaningful initials or an icon. When using an avatar as an interactive menu trigger, wrap it in a `<button>` (such as `Button` via `DropdownMenuTrigger`'s `child` callback) so it is keyboard focusable and exposes the proper button role.
