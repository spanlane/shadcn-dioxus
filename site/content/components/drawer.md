---
title: Drawer
description: A slide-in drawer component with directional sheets, drag-to-dismiss, nested drawers, and snap points.
section: Components
order: 335
links:
  doc: monoxus:drawer
  api: monoxus:drawer#api-reference
---

<ComponentPreview
  name="drawer-demo"
  description="Slide-in delivery time picker drawer with responsive swipe direction, scrollable radio list, and confirmation toast."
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
use shadcn_dioxus::{Button, ButtonVariant, Drawer};
```

```rust showLineNumbers
rsx! {
    Drawer::Root {
        Drawer::Trigger {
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
        Drawer::Content {
            Drawer::Header {
                Drawer::Title { "Are you absolutely sure?" }
                Drawer::Description { "This action cannot be undone." }
            }
            Drawer::Footer {
                Button { "Submit" }
                Drawer::Close {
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
```

## Composition

Use the following composition to build a `Drawer` (and optional nested `Drawer` or `DrawerOutlet`):

```text
Drawer
├── DrawerTrigger (inline or detached via handle + payload)
├── DrawerSwipeArea (optional edge swipe-to-open zone)
├── DrawerOutlet (optional background scale target)
└── DrawerContent (Portal > [Overlay] + Viewport > Popup > [SwipeHandle] + Content)
    ├── DrawerSwipeHandle (rendered automatically when show_swipe_handle = true)
    ├── DrawerHeader
    │   ├── DrawerTitle
    │   └── DrawerDescription
    ├── Drawer (optional nested stacked drawer)
    └── DrawerFooter
        └── DrawerClose
```

## Swipe Handle

Set `show_swipe_handle: true` on `Drawer` to render a draggable `DrawerSwipeHandle` inside `DrawerContent`.

<ComponentPreview name="drawer-swipe-handle" />

## Detached Handle

Use `use_drawer_handle::<P>()` to attach multiple external `DrawerTrigger` buttons with typed `OverlayPayload` values—or open the drawer imperatively via `handle.open_with_payload(...)`—and read the active payload reactively with `use_drawer_payload::<P>()` or `handle.payload()`.

<ComponentPreview name="drawer-detached-handle" />

## Swipe Area

Render `DrawerSwipeArea` inside `Drawer` to capture edge pointer and touch gestures that interactively drag the drawer open from a closed state.

<ComponentPreview name="drawer-swipe-area" />

## Scrollable Content

Keep header and footer actions visible while the drawer body scrolls internally.

<ComponentPreview name="drawer-scrollable-content" />

## Sides

Pass `swipe_direction: DrawerSwipeDirection::Up | Right | Down | Left` (or compat `direction`) to anchor the drawer to any edge of the viewport.

<ComponentPreview name="drawer-sides" />

## Nested

Nest plain `Drawer` components inside a parent `DrawerContent` to stack up to 4+ sheets while automatically freezing parent height and updating `--nested-drawers` / `--drawer-frontmost-height`.

<ComponentPreview name="drawer-nested" />

## Non Modal

Set `modal: false` and `disable_pointer_dismissal: true` to allow pointer interaction with background page content while the drawer stays open and closes on `Escape`.

<ComponentPreview name="drawer-non-modal" />

## Snap Points

Configure `snap_points` with `DrawerSnapPoint::Rem`, `Pixels`, `Fraction`, `Percent`, or `Content` and `show_swipe_handle: true` to snap between heights.

<ComponentPreview name="drawer-snap-points" />

## Responsive Dialog

Combine `use_is_mobile()` with `Dialog` and `Drawer` to render a centered dialog on desktop and a bottom drawer on mobile viewports.

<ComponentPreview name="drawer-responsive-dialog" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="drawer-rtl" direction="rtl" />
