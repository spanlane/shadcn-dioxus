---
title: Kbd
description: Used to display textual user input from keyboard.
section: Components
order: 60
---

<ComponentPreview name="kbd-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add kbd
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="kbd" title="src/components/ui/kbd.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Kbd, KbdGroup};

#[component]
pub fn Example() -> Element {
    rsx! {
        KbdGroup {
            Kbd { "Ctrl" }
            Kbd { "B" }
        }
    }
}
```

## Composition

Use the following composition to build `Kbd` and `KbdGroup`:

```text
Kbd
KbdGroup
├── Kbd
└── Kbd
```

## Group

Use `KbdGroup` to group keyboard keys together inline.

<ComponentPreview name="kbd-group" />

## Button

Use `Kbd` inside a `Button` to display a keyboard shortcut alongside the label.

<ComponentPreview name="kbd-button" />

## Tooltip

Use `Kbd` or `KbdGroup` inside `TooltipContent` to surface shortcuts on hover or focus.

<ComponentPreview name="kbd-tooltip" />

## Input Group

Use `Kbd` inside `InputGroupAddon` to advertise search or command shortcuts.

<ComponentPreview name="kbd-input-group" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="kbd-rtl" direction="rtl" />

## Accessibility

`Kbd` renders a native `<kbd>` element, and `KbdGroup` nests individual keycaps inside a semantic `<kbd>` sequence so screen readers recognize multi-key combinations.

## API Reference

### Kbd

Displays a single keyboard keycap.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### KbdGroup

Groups multiple `Kbd` keycaps into a shortcut sequence.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |
