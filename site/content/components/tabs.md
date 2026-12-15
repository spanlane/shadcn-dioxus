---
title: Tabs
description: A set of layered sections of content, known as tab panels, that are displayed one at a time.
section: Components
order: 190
links:
  doc: monoxus:tabs
  api: monoxus:tabs#api-reference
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
use shadcn_dioxus::Tabs;
```

```rust showLineNumbers
rsx! {
    Tabs::Root {
        default_value: "account",
        class: "w-[400px]",
        Tabs::List {
            Tabs::Trigger { value: "account", "Account" }
            Tabs::Trigger { value: "password", "Password" }
        }
        Tabs::Content { value: "account", "Make changes to your account here." }
        Tabs::Content { value: "password", "Change your password here." }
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
