---
title: Sidebar
description: A composable, themeable and customizable sidebar component.
section: Components
order: 300
---

<ComponentPreview
  name="sidebar-07"
  type="block"
  className="w-full"
  caption="A sidebar that collapses to icons."
/>

Sidebars are one of the most complex components to build. They are central to any application and often contain a lot of moving parts.

We now have a solid foundation to build on top of. Composable. Themeable. Customizable.

[Browse the Blocks Library](/blocks).

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

<Steps className="mb-0 pt-2">

<Step>Run the following command:</Step>

```bash
shadcn-dioxus add sidebar
```

<Step>Add the sidebar color tokens to your stylesheet:</Step>

```css showLineNumbers title="assets/input.css"
:root {
  --sidebar: oklch(0.985 0 0);
  --sidebar-foreground: oklch(0.145 0 0);
  --sidebar-primary: oklch(0.205 0 0);
  --sidebar-primary-foreground: oklch(0.985 0 0);
  --sidebar-accent: oklch(0.97 0 0);
  --sidebar-accent-foreground: oklch(0.205 0 0);
  --sidebar-border: oklch(0.922 0 0);
  --sidebar-ring: oklch(0.708 0 0);
}

.dark {
  --sidebar: oklch(0.205 0 0);
  --sidebar-foreground: oklch(0.985 0 0);
  --sidebar-primary: oklch(0.488 0.243 264.376);
  --sidebar-primary-foreground: oklch(0.985 0 0);
  --sidebar-accent: oklch(0.269 0 0);
  --sidebar-accent-foreground: oklch(0.985 0 0);
  --sidebar-border: oklch(1 0 0 / 10%);
  --sidebar-ring: oklch(0.439 0 0);
}
```

</Steps>

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the peer UI components `button`, `input`, `separator`, `sheet`, `skeleton`, and `tooltip` if you have not already.</Step>

<Step>Copy the responsive breakpoint hook into your project:</Step>

<ComponentSource name="use-mobile" title="src/hooks/use_mobile.rs" />

<Step>Copy and paste the sidebar component into your project:</Step>

<ComponentSource name="sidebar" title="src/components/ui/sidebar.rs" />

<Step>Add the `--sidebar-*` CSS variables to your stylesheet and update import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Interactive Demo

Collapse the sidebar to icons using the header trigger, edge rail, or `Cmd/Ctrl+B`:

<ComponentPreview
  name="sidebar-demo"
  description="Interactive icon-collapsible Sidebar with Lucide icons, badges, footer, and SidebarRail."
/>

## Usage

Wrap your layout in `SidebarProvider`, render your `Sidebar`, and place a `SidebarTrigger` alongside your main content:

```rust showLineNumbers title="src/layout.rs"
use dioxus::prelude::*;
use shadcn_dioxus::{SidebarInset, SidebarProvider, SidebarTrigger};

#[component]
pub fn AppLayout(children: Element) -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                header { class: "flex h-12 items-center gap-2 border-b px-4",
                    SidebarTrigger {}
                    span { class: "text-sm font-medium", "Dashboard" }
                }
                {children}
            }
        }
    }
}
```

```rust showLineNumbers title="src/components/app_sidebar.rs"
use dioxus::prelude::*;
use shadcn_dioxus::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarRail,
};

#[component]
pub fn AppSidebar() -> Element {
    rsx! {
        Sidebar {
            SidebarHeader {}
            SidebarContent {
                SidebarGroup {}
                SidebarGroup {}
            }
            SidebarFooter {}
            SidebarRail {}
        }
    }
}
```

## Composition

Use the following composition to build a `Sidebar` layout:

```text
SidebarProvider
├── Sidebar
│   ├── SidebarHeader
│   ├── SidebarContent
│   │   ├── SidebarGroup
│   │   │   ├── SidebarGroupLabel
│   │   │   ├── SidebarGroupAction
│   │   │   └── SidebarGroupContent
│   │   │       └── SidebarMenu
│   │   │           ├── SidebarMenuItem
│   │   │           │   ├── SidebarMenuButton
│   │   │           │   ├── SidebarMenuAction
│   │   │           │   └── SidebarMenuBadge
│   │   │           └── SidebarMenuItem
│   │   │               ├── SidebarMenuButton
│   │   │               └── SidebarMenuSub
│   │   │                   ├── SidebarMenuSubItem
│   │   │                   │   └── SidebarMenuSubButton
│   │   │                   └── SidebarMenuSubItem
│   │   │                       └── SidebarMenuSubButton
│   │   ├── SidebarSeparator
│   │   └── SidebarGroup
│   │       └── SidebarMenu
│   │           ├── SidebarMenuItem
│   │           └── SidebarMenuItem
│   ├── SidebarFooter
│   └── SidebarRail
├── SidebarInset
└── SidebarTrigger
```

## Structure

- **SidebarProvider** — Handles collapsible state, keyboard shortcuts, cookie persistence, and provides sidebar context to child components.
- **Sidebar** — The main collapsible sidebar panel (renders a `Sheet` automatically on mobile viewports).
- **SidebarHeader** — Sticky at the top; use for branding, titles, or workspace switchers.
- **SidebarFooter** — Sticky at the bottom; use for user menus, settings, or actions.
- **SidebarContent** — Scrollable region between the header and footer.
- **SidebarGroup** — Groups related navigation with optional label, action, and content areas.
- **SidebarMenu** / **SidebarMenuItem** — Menu structure for links, badges, actions, and nested submenus.
- **SidebarRail** — Edge rail for toggling the sidebar between expanded and collapsed states.
- **SidebarInset** — Wraps main content when using the `SidebarVariant::Inset` layout.
- **SidebarTrigger** — Control that toggles the sidebar open or collapsed.

## SidebarProvider

`SidebarProvider` provides sidebar context, CSS width variables, and tooltip configuration to all descendant sidebar parts. Always wrap your application shell in a `SidebarProvider`.

### Props

| Prop | Type | Default | Description |
|---|---|---|---|
| `default_open` | `bool` | `true` | Initial desktop open state when uncontrolled. |
| `open` | `Option<bool>` | `None` | Controlled desktop open state. |
| `on_open_change` | `Option<EventHandler<bool>>` | `None` | Callback invoked when desktop open state changes. |
| `has_inset` | `bool` | `false` | Applies `bg-sidebar` to the wrapper when pairing with `SidebarVariant::Inset`. |
| `class` / `style` | `Option<String>` | `None` | Extra classes or inline CSS variables merged onto the wrapper. |

### Width

Customize default widths globally via the constants in `src/components/ui/sidebar.rs`:

```rust showLineNumbers title="src/components/ui/sidebar.rs"
pub const SIDEBAR_WIDTH: &str = "16rem";
pub const SIDEBAR_WIDTH_MOBILE: &str = "18rem";
pub const SIDEBAR_WIDTH_ICON: &str = "3rem";
```

For multiple sidebars with different widths, override `--sidebar-width` and `--sidebar-width-icon` via the `style` prop on `SidebarProvider`:

```rust showLineNumbers
SidebarProvider {
    style: "--sidebar-width: 20rem; --sidebar-width-icon: 3.5rem;",
    Sidebar { /* ... */ }
}
```

### Keyboard Shortcut

Press `Cmd+B` on macOS or `Ctrl+B` on Windows and Linux to toggle the sidebar. Change the shortcut key by editing `SIDEBAR_KEYBOARD_SHORTCUT` (`"b"` by default) in `src/components/ui/sidebar.rs`.

## Sidebar

The main `Sidebar` component renders a fixed desktop panel or an automatic mobile `Sheet` drawer.

### Props

| Prop | Type | Default | Description |
|---|---|---|---|
| `side` | `SidebarSide` | `SidebarSide::Left` | Viewport edge (`Left` or `Right`). |
| `variant` | `SidebarVariant` | `SidebarVariant::Sidebar` | Visual style (`Sidebar`, `Floating`, or `Inset`). |
| `collapsible` | `SidebarCollapsible` | `SidebarCollapsible::Offcanvas` | Collapse mode (`Offcanvas`, `Icon`, or `None`). |
| `dir` | `Option<String>` | `None` | Explicit text direction (`"ltr"` or `"rtl"`). |

- `SidebarCollapsible::Offcanvas` — Slides completely out of view when collapsed.
- `SidebarCollapsible::Icon` — Collapses to an icon rail (`--sidebar-width-icon`) with tooltips on menu buttons.
- `SidebarCollapsible::None` — Static, non-collapsible sidebar.

<Callout>
When using `SidebarVariant::Inset`, wrap your main page area in `SidebarInset` and pass `has_inset: true` on `SidebarProvider` for consistent background framing.
</Callout>

```rust showLineNumbers
SidebarProvider {
    has_inset: true,
    Sidebar { variant: SidebarVariant::Inset }
    SidebarInset {
        div { class: "p-4", "Main content" }
    }
}
```

## use_sidebar

Call `use_sidebar()` (or `try_use_sidebar()`) inside any descendant of `SidebarProvider` to inspect or control sidebar state:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::use_sidebar;

#[component]
pub fn SidebarStatus() -> Element {
    let mut sidebar = use_sidebar();

    rsx! {
        button {
            onclick: move |_| sidebar.toggle_sidebar(),
            "State: {sidebar.state().as_str()}"
        }
    }
}
```

| Method | Signature | Description |
|---|---|---|
| `state()` | `SidebarState` | Returns `SidebarState::Expanded` or `SidebarState::Collapsed`. |
| `open()` | `bool` | Whether the desktop sidebar is open. |
| `set_open(value)` | `bool` | Updates desktop open state and persists the state cookie. |
| `open_mobile()` | `bool` | Whether the mobile sheet drawer is open. |
| `set_open_mobile(value)` | `bool` | Updates the mobile sheet open state. |
| `is_mobile()` | `bool` | Whether the viewport is below the mobile breakpoint. |
| `toggle_sidebar()` | `()` | Toggles the desktop sidebar or mobile sheet depending on viewport. |

## SidebarHeader

Use `SidebarHeader` to add a sticky header at the top of the sidebar, such as a workspace switcher:

```rust showLineNumbers
Sidebar {
    SidebarHeader {
        SidebarMenu {
            SidebarMenuItem {
                SidebarMenuButton { "Select Workspace" }
            }
        }
    }
}
```

## SidebarFooter

Use `SidebarFooter` to add a sticky footer at the bottom of the sidebar, such as an account menu:

```rust showLineNumbers
Sidebar {
    SidebarFooter {
        SidebarMenu {
            SidebarMenuItem {
                SidebarMenuButton { "Account" }
            }
        }
    }
}
```

## SidebarContent

`SidebarContent` wraps the scrollable body region between `SidebarHeader` and `SidebarFooter` where `SidebarGroup` sections live:

```rust showLineNumbers
Sidebar {
    SidebarContent {
        SidebarGroup { /* ... */ }
        SidebarGroup { /* ... */ }
    }
}
```

## SidebarGroup

Use `SidebarGroup` to organize related navigation entries. Wrap a `SidebarGroup` in `Collapsible` to make an entire section expandable and collapsible:

```rust showLineNumbers
Collapsible {
    default_open: true,
    class: "group/collapsible",
    SidebarGroup {
        SidebarGroupLabel {
            child: Callback::new(move |attrs: Vec<Attribute>| {
                rsx! {
                    CollapsibleTrigger {
                        attributes: attrs,
                        "Help"
                    }
                }
            }),
        }
        CollapsibleContent {
            SidebarGroupContent { /* ... */ }
        }
    }
}
```

## SidebarGroupLabel

`SidebarGroupLabel` renders a section heading inside `SidebarGroup`. Use the `child` callback when rendering it as an interactive trigger or link.

```rust showLineNumbers
SidebarGroup {
    SidebarGroupLabel { "Application" }
}
```

## SidebarGroupAction

`SidebarGroupAction` places an icon action button at the trailing edge of a `SidebarGroup`:

```rust showLineNumbers
SidebarGroup {
    SidebarGroupLabel { "Projects" }
    SidebarGroupAction {
        title: "Add Project",
        Plus { class: "size-4", "aria-hidden": "true" }
        span { class: "sr-only", "Add Project" }
    }
    SidebarGroupContent { /* ... */ }
}
```

## SidebarGroupContent

`SidebarGroupContent` wraps the body of a `SidebarGroup`, typically containing a `SidebarMenu` or form controls.

```rust showLineNumbers
SidebarGroup {
    SidebarGroupLabel { "Navigation" }
    SidebarGroupContent {
        SidebarMenu { /* ... */ }
    }
}
```

## SidebarMenu

`SidebarMenu` renders an unordered navigation list (`<ul>`) inside `SidebarGroupContent`:

```rust showLineNumbers
SidebarMenu {
    for (title, href) in [("Home", "#"), ("Inbox", "#"), ("Settings", "#")] {
        SidebarMenuItem {
            key: "{title}",
            SidebarMenuButton {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a { href: "{href}", ..attrs,
                            span { "{title}" }
                        }
                    }
                }),
            }
        }
    }
}
```

## SidebarMenuItem

`SidebarMenuItem` renders an individual `<li>` container for a `SidebarMenuButton`, optional `SidebarMenuAction`, `SidebarMenuBadge`, or nested `SidebarMenuSub`.

## SidebarMenuButton

`SidebarMenuButton` renders the primary interactive control inside a `SidebarMenuItem`. Pass `is_active: true` to highlight the current route, `tooltip: "Label"` to display a tooltip when collapsed to icon mode, and `child` to render a link element instead of `<button>`:

```rust showLineNumbers
SidebarMenuItem {
    SidebarMenuButton {
        is_active: true,
        tooltip: "Overview",
        variant: SidebarMenuButtonVariant::Default,
        size: SidebarMenuButtonSize::Default,
        span { "Overview" }
    }
}
```

## SidebarMenuAction

`SidebarMenuAction` renders a secondary action button beside a `SidebarMenuButton`. Pass `show_on_hover: true` to reveal it on item hover or focus, and pass `has_action: true` on the sibling `SidebarMenuButton` to reserve trailing space:

```rust showLineNumbers
SidebarMenuItem {
    SidebarMenuButton {
        has_action: true,
        span { "Design Engineering" }
    }
    SidebarMenuAction {
        show_on_hover: true,
        Ellipsis { class: "size-4", "aria-hidden": "true" }
        span { class: "sr-only", "More actions" }
    }
}
```

## SidebarMenuSub

`SidebarMenuSub`, `SidebarMenuSubItem`, and `SidebarMenuSubButton` render nested secondary navigation links beneath a `SidebarMenuItem`:

```rust showLineNumbers
SidebarMenuItem {
    SidebarMenuButton { span { "Getting Started" } }
    SidebarMenuSub {
        SidebarMenuSubItem {
            SidebarMenuSubButton { href: "#installation", "Installation" }
        }
        SidebarMenuSubItem {
            SidebarMenuSubButton { href: "#routing", is_active: true, "Routing" }
        }
    }
}
```

## SidebarMenuBadge

`SidebarMenuBadge` displays a trailing counter or status label inside a `SidebarMenuItem` (automatically hidden when collapsed to icons):

```rust showLineNumbers
SidebarMenuItem {
    SidebarMenuButton { span { "Inbox" } }
    SidebarMenuBadge { "24" }
}
```

## SidebarMenuSkeleton

`SidebarMenuSkeleton` renders deterministic loading placeholders for sidebar navigation items. Pass `show_icon: true` to include a leading icon placeholder and `seed: Some(index)` for varied widths without hydration mismatches:

```rust showLineNumbers
SidebarMenu {
    for index in 0..5 {
        SidebarMenuItem {
            key: "{index}",
            SidebarMenuSkeleton {
                show_icon: true,
                seed: Some(index),
            }
        }
    }
}
```

## SidebarSeparator

`SidebarSeparator` renders a horizontal divider between `SidebarGroup` sections:

```rust showLineNumbers
SidebarContent {
    SidebarGroup { /* ... */ }
    SidebarSeparator {}
    SidebarGroup { /* ... */ }
}
```

## SidebarTrigger

Use `SidebarTrigger` to render the default toggle icon button, or build a custom trigger using `use_sidebar()`:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, use_sidebar};

#[component]
pub fn CustomTrigger() -> Element {
    let mut sidebar = use_sidebar();

    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| sidebar.toggle_sidebar(),
            "Toggle Sidebar"
        }
    }
}
```

## SidebarRail

Place `SidebarRail {}` as the last child inside `Sidebar` to render an edge-mounted rail that toggles the sidebar when clicked:

```rust showLineNumbers
Sidebar {
    SidebarHeader {}
    SidebarContent {
        SidebarGroup {}
    }
    SidebarFooter {}
    SidebarRail {}
}
```

## Controlled

Pass `open: Some(open())` and `on_open_change` to `SidebarProvider` to manage the sidebar state in parent component state:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Sidebar, SidebarProvider};

#[component]
pub fn ControlledSidebar() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        SidebarProvider {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            Sidebar { /* ... */ }
        }
    }
}
```

## Theming

Customize sidebar surface, foreground, accent, and border colors using the `--sidebar-*` CSS custom properties:

```css showLineNumbers
:root {
  --sidebar: oklch(0.985 0 0);
  --sidebar-foreground: oklch(0.145 0 0);
  --sidebar-primary: oklch(0.205 0 0);
  --sidebar-primary-foreground: oklch(0.985 0 0);
  --sidebar-accent: oklch(0.97 0 0);
  --sidebar-accent-foreground: oklch(0.205 0 0);
  --sidebar-border: oklch(0.922 0 0);
  --sidebar-ring: oklch(0.708 0 0);
}

.dark {
  --sidebar: oklch(0.205 0 0);
  --sidebar-foreground: oklch(0.985 0 0);
  --sidebar-primary: oklch(0.488 0.243 264.376);
  --sidebar-primary-foreground: oklch(0.985 0 0);
  --sidebar-accent: oklch(0.269 0 0);
  --sidebar-accent-foreground: oklch(0.985 0 0);
  --sidebar-border: oklch(1 0 0 / 10%);
  --sidebar-ring: oklch(0.439 0 0);
}
```

Style elements conditionally based on sidebar state using Tailwind group data selectors:

```rust showLineNumbers
Sidebar {
    collapsible: SidebarCollapsible::Icon,
    SidebarContent {
        SidebarGroup {
            class: "group-data-[collapsible=icon]:hidden",
        }
    }
}
```

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl). Pass `dir: "rtl"` and `side: SidebarSide::Right` on `Sidebar` to anchor the drawer and tooltips for right-to-left layouts:

```rust showLineNumbers
Sidebar {
    dir: "rtl",
    side: SidebarSide::Right,
    /* ... */
}
```

## Accessibility

`SidebarProvider` coordinates keyboard toggling (`Cmd/Ctrl+B`), automatic mobile drawer presentation via `Sheet` on compact viewports, and collapsed-icon tooltips on `SidebarMenuButton` without remounting buttons or losing keyboard focus when toggling states. Provide descriptive `sr-only` labels for icon-only actions in `SidebarGroupAction` and `SidebarMenuAction`.
