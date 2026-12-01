---
title: Drawer
description: A slide-in drawer component with directional sheets, drag-to-dismiss, and snap points.
section: Components
order: 335
---

<ComponentPreview name="drawer-demo" description="Slide-in drawer with directional sheet, drag handle, header, footer, and close action." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add drawer
```

### Or copy the component source

<ComponentSource name="drawer" title="src/components/ui/drawer.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription,
    DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Drawer {
            DrawerTrigger { "Open Drawer" }
            DrawerContent {
                DrawerHeader {
                    DrawerTitle { "Move Goal" }
                    DrawerDescription {
                        "Set your daily activity goal."
                    }
                }
                DrawerFooter {
                    Button { "Submit" }
                    DrawerClose {
                        Button { variant: ButtonVariant::Outline, "Cancel" }
                    }
                }
            }
        }
    }
}
```

## Accessibility

`Drawer` wraps `monoxus::drawer` primitives with `role="dialog"`, modal focus trapping, scroll locking, `Escape` / outside-click dismissal, and deterministic `aria-labelledby` / `aria-describedby` links to `DrawerTitle` and `DrawerDescription`. `DrawerContent` renders `DrawerPortal`, `DrawerOverlay`, and `DrawerHandle` (for bottom drawers), supporting `DrawerDirection` (`Bottom`, `Top`, `Left`, `Right`), snap points, nested drawers via `DrawerNestedRoot`, and consistent behavior across both Web and Blitz Native.
