---
title: Navigation Menu
description: A collection of links for navigating websites.
section: Components
order: 230
---

<ComponentPreview name="navigation-menu-demo" description="Navigation Menu with expandable content panels, links, and animated viewport." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="navigation-menu" title="src/components/ui/navigation_menu.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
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
                NavigationMenuItem { value: "getting-started",
                    NavigationMenuTrigger { "Getting started" }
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

## Accessibility

`NavigationMenu` wraps `monoxus::navigation_menu` primitives with semantic `<nav>` landmarks, `aria-expanded` / `aria-controls` trigger-panel wiring, and full keyboard navigation (`Tab`, `ArrowLeft`, `ArrowRight`, `Enter`, `Space`, and `Escape`). `NavigationMenuLink` emits an explicit `data-active="true"` attribute when `active` is set, ensuring active-state selectors and `NavigationMenuViewport` transitions behave identically across Web and Blitz Native.
