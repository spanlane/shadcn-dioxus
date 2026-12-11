---
title: Navigation Menu
description: A collection of links for navigating websites.
section: Components
order: 230
---

<ComponentPreview
  name="navigation-menu-demo"
  previewClassName="h-96"
  className="overflow-visible"
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add navigation-menu
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="navigation-menu" title="src/components/ui/navigation_menu.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, NavigationMenuTrigger, navigation_menu_trigger_style,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        NavigationMenu {
            NavigationMenuList {
                NavigationMenuItem { value: "item-1",
                    NavigationMenuTrigger { "Item One" }
                    NavigationMenuContent {
                        NavigationMenuLink { href: "/docs", active: true, "Introduction" }
                        NavigationMenuLink { href: "/docs/installation", "Installation" }
                    }
                }
                NavigationMenuItem { value: "docs",
                    NavigationMenuLink {
                        href: "/docs",
                        class: navigation_menu_trigger_style(),
                        "Documentation"
                    }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `NavigationMenu`:

```text
NavigationMenu
├── NavigationMenuList
│   ├── NavigationMenuItem
│   │   ├── NavigationMenuTrigger
│   │   └── NavigationMenuContent
│   │       ├── NavigationMenuLink
│   │       └── NavigationMenuLink
│   └── NavigationMenuItem
│       └── NavigationMenuLink
└── NavigationMenuIndicator
```

When `viewport` is `true` (default), `NavigationMenu` renders a shared animated `NavigationMenuViewport` automatically. Pass `viewport: false` for lightweight inline dropdown panels positioned directly beneath each item.

## Simple

Set `viewport: false` for compact navigation bars with inline dropdown panels.

<ComponentPreview
  name="navigation-menu-simple"
  previewClassName="h-72"
  className="overflow-visible"
/>

## Link Component

Use the `child` callback on `NavigationMenuLink` alongside `navigation_menu_trigger_style()` to compose Dioxus Router `Link` components without nested anchors:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{NavigationMenuItem, NavigationMenuLink, navigation_menu_trigger_style};

#[component]
pub fn RouterNavItem() -> Element {
    rsx! {
        NavigationMenuItem { value: "docs",
            NavigationMenuLink {
                class: navigation_menu_trigger_style(),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Link { to: "/docs", ..attrs, "Documentation" }
                    }
                }),
            }
        }
    }
}
```

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="navigation-menu-rtl"
  direction="rtl"
  previewClassName="h-96"
  className="overflow-visible"
/>

## Accessibility

`NavigationMenu` renders a semantic `<nav>` landmark with `aria-label` (default `"Main"`), connects each `NavigationMenuTrigger` to its panel with `aria-expanded` and `aria-controls`, and supports full keyboard navigation (`Tab`, `ArrowLeft`, `ArrowRight`, `Enter`, `Space`, and `Escape`). Active links receive `aria-current="page"` and `data-active="true"`.

## API Reference

| Component | Key Props |
| --- | --- |
| `NavigationMenu` | `viewport` (`true`), `value`, `default_value`, `on_value_change`, `delay_duration`, `skip_delay_duration`, `dir`, `orientation`, `activation_mode`, `aria_label`, `class` |
| `NavigationMenuList` | `child`, `class` |
| `NavigationMenuItem` | `value`, `open_on_hover`, `child`, `class` |
| `NavigationMenuTrigger` | `disabled`, `child`, `class` |
| `NavigationMenuContent` | `force_mount`, `escape_keydown_behavior`, `interact_outside_behavior`, `child`, `class` |
| `NavigationMenuLink` | `href`, `target`, `rel`, `active`, `on_select`, `child`, `class` |
| `NavigationMenuViewport` | `force_mount`, `child`, `class` |
| `NavigationMenuIndicator` | `force_mount`, `child`, `class` |
