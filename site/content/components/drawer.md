---
title: Drawer
description: A slide-in drawer component with directional sheets, drag-to-dismiss, nested drawers, and snap points.
section: Components
order: 335
---

<ComponentPreview
  name="drawer-demo"
  description="Slide-in bottom drawer with interactive drag handle, goal adjuster, header, and footer."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add drawer
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="drawer" title="src/components/ui/drawer.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Use the `child` callback on `DrawerTrigger` and `DrawerClose` when composing with `Button` so attributes merge onto a single `<button>` element instead of nesting buttons:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter,
    DrawerHeader, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Drawer {
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                DrawerHeader {
                    DrawerTitle { "Are you absolutely sure?" }
                    DrawerDescription { "This action cannot be undone." }
                }
                DrawerFooter {
                    Button { "Submit" }
                    DrawerClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "Cancel"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Drawer` (and optional `DrawerNestedRoot` or `DrawerOutlet`):

```text
Drawer
├── DrawerTrigger
├── DrawerOutlet (optional background scale target)
└── DrawerContent
    ├── DrawerHandle (rendered automatically for bottom drawers when show_handle = true)
    ├── DrawerHeader
    │   ├── DrawerTitle
    │   └── DrawerDescription
    ├── DrawerNestedRoot (optional stacked drawer)
    └── DrawerFooter
        └── DrawerClose
```

## Scrollable Content

Keep header and footer actions visible while the drawer body scrolls internally.

<ComponentPreview name="drawer-scrollable-content" />

## Sides

Pass `direction: DrawerDirection::Top | Right | Bottom | Left` to anchor the drawer to any edge of the viewport.

<ComponentPreview name="drawer-sides" />

## Nested

Nest `DrawerNestedRoot` inside a parent `DrawerContent` to stack secondary sheets while keeping the parent mounted behind them.

<ComponentPreview name="drawer-nested" />

## Non-Modal

Set `modal: false` to allow pointer interaction with background page content while the drawer stays open.

<ComponentPreview name="drawer-non-modal" />

## Snap Points

Configure `snap_points` with `DrawerSnapPoint::Pixels`, `Fraction`, `Percent`, `Rem`, or `Content` and synchronize `active_snap_point` / `on_snap_point_change`.

<ComponentPreview name="drawer-snap-points" />

## Responsive Dialog

Combine `use_is_mobile()` with `Dialog` and `Drawer` to render a centered dialog on desktop and a bottom drawer on mobile viewports.

<ComponentPreview name="drawer-responsive-dialog" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="drawer-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Drawer` | `open`, `default_open`, `on_open_change`, `direction`, `dir`, `snap_points`, `active_snap_point`, `on_snap_point_change`, `modal`, `dismissible`, `should_scale_background`, `physics` | Root state provider controlling drawer visibility, edge direction, modality, and snap points. |
| `DrawerNestedRoot` | Same props as `Drawer` (nested automatically) | Stacked child drawer rendered inside a parent `DrawerContent`. |
| `DrawerTrigger` | `disabled`, `child`, `class` | Trigger element opening the drawer; use `child` when composing with `Button`. |
| `DrawerContent` | `show_handle` (`true`), `force_mount`, `keep_mounted`, `class` | Portaled drawer surface with backdrop overlay and an interactive `DrawerHandle` on bottom drawers. |
| `DrawerHandle` | `class`, `child` | Interactive drag/keyboard handle for cycling or resizing snap points. |
| `DrawerHeader` / `DrawerFooter` | `class` | Structured header and bottom-pinned footer sections. |
| `DrawerTitle` / `DrawerDescription` | `class`, `child` | Accessible heading (`aria-labelledby`) and description (`aria-describedby`). |
| `DrawerClose` | `disabled`, `child`, `class` | Control closing the enclosing drawer; use `child` when composing with `Button`. |
| `DrawerOutlet` | `class`, `child` | Optional background container that scales when `should_scale_background` is enabled. |

## Accessibility

`Drawer` exposes `role="dialog"` with modal focus trapping, background scroll locking (when `modal: true`), `Escape` and outside-click dismissal, focus restoration on close, and deterministic `aria-labelledby` / `aria-describedby` links. When snap points are configured, `DrawerHandle` supports keyboard stepping (`ArrowUp`, `ArrowDown`, `Home`, `End`) alongside pointer drag gestures.
