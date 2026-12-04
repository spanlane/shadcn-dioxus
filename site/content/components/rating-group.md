---
title: Rating Group
description: An interactive star rating input with keyboard slider semantics, hover preview, and optional half-star precision.
section: Components
order: 310
---

<ComponentPreview name="rating-group-demo" description="Interactive star rating group supporting whole-star and half-star selection with hover preview." />

> **Note:** `RatingGroup` is a Monoxus-native registry extension (`shadcn-dioxus add rating-group`) styled with Tailwind v4 semantic tokens so it adapts across all registry styles.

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="rating-group" title="src/components/ui/rating_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::RatingGroup;

#[component]
pub fn Example() -> Element {
    let mut rating = use_signal(|| 3.5);

    rsx! {
        RatingGroup {
            value: Some(rating()),
            max: 5,
            allow_half: true,
            on_value_change: move |next| rating.set(next),
        }
    }
}
```

## Parts & Props

- `RatingGroup`: Wraps `monoxus::rating_group::RatingGroupRoot` (`data-slot="rating-group"`). Accepts `value`, `default_value`, `on_value_change`, `min: f64` (default `0.0`), `max: usize` (default `5`), `allow_half: bool` (default `false`), `hover_preview: bool` (default `true`), `disabled`, `read_only`, `required`, `invalid`, `orientation: RatingGroupOrientation`, `dir: Option<RatingGroupDirection>`, `name`, `form`, `aria_describedby`, `aria_valuetext: Option<RatingGroupAriaValuetext>`, `render_items`, `child`, and `children`. Automatically renders `0..max` styled `RatingGroupItem` stars when both `children` and `render_items` are omitted.
- `RatingGroupItem`: Individual star item (`data-slot="rating-group-item"`). Requires `index: usize`; accepts `disabled`, `on_click`, `on_pointer_move`, `on_mounted`, `id`, `class`, `style`, `child`, and `children`. Renders reactive Lucide `Star` / `StarHalf` icons driven by `RatingGroupItemState` (`Active`, `Partial`, `Inactive`) when `children` is omitted.

## Accessibility

`RatingGroup` exposes WAI-ARIA `role="slider"` with `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and optional `aria-valuetext`. Users can adjust the rating via pointer click, hover preview, or keyboard navigation (`ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `Home`, and `End`).
