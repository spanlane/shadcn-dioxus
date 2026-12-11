---
title: Tabs
description: A set of layered sections of content, known as tab panels, that are displayed one at a time.
section: Components
order: 190
---

<ComponentPreview
  name="tabs-demo"
  previewClassName="h-96"
  description="Four-tab Card showcase switching between Overview, Analytics, Reports, and Settings panels."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add tabs
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="tabs" title="src/components/ui/tabs.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsContent, TabsList, TabsTrigger};

#[component]
pub fn Example() -> Element {
    rsx! {
        Tabs {
            default_value: "account",
            class: "w-[400px]",
            TabsList {
                TabsTrigger { value: "account", "Account" }
                TabsTrigger { value: "password", "Password" }
            }
            TabsContent { value: "account", "Make changes to your account here." }
            TabsContent { value: "password", "Change your password here." }
        }
    }
}
```

## Composition

Use the following composition to build `Tabs`:

```text
Tabs
├── TabsList
│   ├── TabsTrigger
│   └── TabsTrigger
├── TabsContent
└── TabsContent
```

## Line

Set `variant: TabsListVariant::Line` on `TabsList` for an underlined tab bar:

<ComponentPreview name="tabs-line" />

## Vertical

Set `orientation: TabsOrientation::Vertical` on `Tabs` for a vertical tab list:

<ComponentPreview name="tabs-vertical" />

## Disabled

Pass `disabled: true` on `TabsTrigger` to prevent selecting a tab:

<ComponentPreview name="tabs-disabled" />

## Icons

Compose icons alongside labels inside `TabsTrigger`:

<ComponentPreview name="tabs-icons" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="tabs-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Tabs` | `value`, `default_value`, `on_value_change`, `orientation`, `dir`, `activation_mode`, `disabled` | Root state container managing active tab value, orientation (`Horizontal` / `Vertical`), and activation mode. |
| `TabsList` | `variant`, `loop_focus`, `class` | Tab bar container supporting `TabsListVariant::Default` (pill) and `TabsListVariant::Line`. |
| `TabsTrigger` | `value`, `disabled`, `child`, `class` | Interactive tab button that activates the matching `TabsContent`. |
| `TabsContent` | `value`, `force_mount`, `class` | Tab panel displayed when its `value` matches the active tab. |

## Accessibility

`Tabs` implements the WAI-ARIA Tabs pattern with `role="tablist"`, `role="tab"`, `role="tabpanel"`, `aria-selected`, `aria-controls`, and `aria-labelledby`. Users can navigate tabs with `Arrow` keys (respecting horizontal/vertical orientation and LTR/RTL reading direction), `Home`, and `End`.
