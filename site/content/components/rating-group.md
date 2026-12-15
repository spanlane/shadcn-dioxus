---
title: Rating Group
description: An interactive star rating input with keyboard slider semantics, hover preview, and optional half-star precision.
section: Components
order: 310
links:
  doc: monoxus:rating-group
  api: monoxus:rating-group#api-reference
---

<ComponentPreview name="rating-group-demo" description="Interactive star rating group supporting whole-star and half-star selection with hover preview." />

<Callout variant="note" icon="info" title="Dedicated Rating Group">
`RatingGroup` is a first-class registry extension (`shadcn-dioxus add rating-group`) styled with semantic Tailwind v4 tokens so it adapts across all registry styles and themes.
</Callout>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add rating-group
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="rating-group" title="src/components/ui/rating_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::RatingGroup;
```

```rust showLineNumbers
let mut rating = use_signal(|| 3.5_f64);

rsx! {
    RatingGroup::Root {
        value: Some(rating()),
        max: 5,
        allow_half: true,
        on_value_change: move |next| rating.set(next),
    }
}
```

## Composition

When `children` and `render_items` are omitted, `RatingGroup` automatically renders `0..max` styled `RatingGroupItem` stars. To customize icons or sizes, pass `render_items` or explicit `RatingGroupItem` children:

```text
RatingGroup
└── RatingGroupItem (index: 0..max)
    └── Custom icon or default Star / StarHalf
```

## Half Ratings

Set `allow_half: true` to support half-star precision (`0.5` increments) via pointer position, arrow keys, or direct decimal typing (such as `3.5`).

<ComponentPreview name="rating-group-half-ratings" />

## Read-Only

Set `read_only: true` to display an existing rating without allowing pointer or keyboard edits.

<ComponentPreview name="rating-group-read-only" />

## Disabled

Set `disabled: true` to disable interaction and remove the rating group from the tab order.

<ComponentPreview name="rating-group-disabled" />

## Sizes

Use `render_items` to customize star dimensions and spacing while keeping full state and RTL half-star flipping.

<ComponentPreview name="rating-group-sizes" />

## Custom Range

Combine `min`, `max`, and `hover_preview: false` to build larger rating scales with a non-zero minimum bound.

<ComponentPreview name="rating-group-custom-max" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl). Half-star icons flip horizontally and horizontal arrow keys reverse automatically in `dir="rtl"`.

<ComponentPreview name="rating-group-rtl" direction="rtl" />

## HTML Forms

Pass `name` (and optionally `required` and `form`) on `RatingGroup` to render a synchronized hidden `<input>` for native HTML form submission:

```rust showLineNumbers
RatingGroup {
    name: "product_rating",
    required: true,
    default_value: Some(4.0),
    max: 5,
}
```
