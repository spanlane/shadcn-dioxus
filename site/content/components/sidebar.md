---
title: Sidebar
description: A composable, themeable and customizable sidebar component.
section: Components
order: 300
---

<ComponentPreview name="sidebar-demo" description="Collapsible application sidebar with groups, menu items, rail toggle, and keyboard shortcut." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add sidebar
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="sidebar" title="src/components/ui/sidebar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarGroupLabel,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
    SidebarTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        SidebarProvider {
            Sidebar {
                SidebarContent {
                    SidebarGroup {
                        SidebarGroupLabel { "Application" }
                        SidebarGroupContent {
                            SidebarMenu {
                                SidebarMenuItem {
                                    SidebarMenuButton { is_active: true, "Overview" }
                                }
                                SidebarMenuItem {
                                    SidebarMenuButton { "Settings" }
                                }
                            }
                        }
                    }
                }
            }
            SidebarInset {
                header { class: "flex h-12 items-center gap-2 border-b px-4",
                    SidebarTrigger {}
                    span { class: "text-sm font-medium", "Dashboard" }
                }
            }
        }
    }
}
```

## Accessibility

`SidebarProvider` manages desktop expanded/collapsed state and switches automatically to a `Sheet` drawer (`show_close_button: false`) on mobile viewports via `use_is_mobile()`. Pressing `Cmd/Ctrl+B` toggles the sidebar via a leak-free `wasm32` `window` `keydown` listener (with root `onkeydown` fallback on Blitz Native), and desktop state persists via `document.cookie` (`sidebar_state`) on `wasm32` while remaining a safe no-op on SSR and Native. `SidebarMenuSkeleton` uses deterministic preset widths (default `"70%"`) without random values so SSR and hydration match across Web and Blitz Native.
