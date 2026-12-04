---
title: Avatar
description: An image element with a fallback for representing the user.
section: Components
order: 130
---

<ComponentPreview name="avatar-demo" description="Avatars in small, default, and large sizes with fallback initials, badges, and AvatarGroup." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="avatar" title="src/components/ui/avatar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage, AvatarSize,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        AvatarGroup {
            Avatar { size: AvatarSize::Default,
                AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                AvatarFallback { "CN" }
                AvatarBadge {}
            }
            AvatarGroupCount { size: Some(AvatarSize::Default), "+3" }
        }
    }
}
```

## Accessibility

`Avatar`, `AvatarImage`, and `AvatarFallback` wrap `monoxus::avatar` primitives so `AvatarFallback` automatically renders while the image is loading or if loading fails. Always provide descriptive `alt` text on `AvatarImage`. For Blitz Native compatibility where group-size descendant selectors are limited, pass `size: Some(AvatarSize::...)` on `AvatarGroupCount` to match the sibling avatar size.
