---
title: Navigation Menu
description: A collection of links for navigating websites.
section: Components
order: 230
links:
  doc: monoxus:navigation-menu
  api: monoxus:navigation-menu#api-reference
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
use shadcn_dioxus::{NavigationMenu, navigation_menu_trigger_style};
```

```rust showLineNumbers
rsx! {
    NavigationMenu::Root {
        NavigationMenu::List {
            NavigationMenu::Item { value: "item-1",
                NavigationMenu::Trigger { "Item One" }
                NavigationMenu::Content {
                    NavigationMenu::Link { href: "/docs", active: true, "Introduction" }
                    NavigationMenu::Link { href: "/docs/installation", "Installation" }
                }
            }
            NavigationMenu::Item { value: "docs",
                NavigationMenu::Link {
                    href: "/docs",
                    class: navigation_menu_trigger_style(),
                    "Documentation"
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
└── NavigationMenuPositioner (auto-rendered: Portal > Positioner > Popup > Viewport)
```

`NavigationMenu` automatically renders a portaled Floating UI `NavigationMenuPositioner` (`side: Bottom`, `side_offset: 8.0`, `align: Start`) with inset positioning, collision clamping (`--available-width`), and directional content transitions (`data-activation-direction`).

## Simple

A compact navigation bar with a single dropdown panel and direct links.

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
