---
title: Button
description: Displays a button or a component that looks like a button.
section: Components
order: 10
---

<ComponentPreview name="button-demo" description="Interactive Button component rendered with Tailwind CSS v4 tokens." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add button
```

### Or copy the component source

<ComponentSource name="button" title="src/components/ui/button.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::Button;

#[component]
pub fn Example() -> Element {
    rsx! {
        Button { "Click me" }
    }
}
```

<Callout type="note">
`Button` forwards `id`, `class`, `gui_test_id`, and `children` directly to the underlying `<button type="button">` element.
</Callout>

### Notes

Pass custom Tailwind utility classes via `class` to adjust spacing or color tokens.

## Accessibility

### Notes

Uses a native `<button type="button">` element so keyboard activation (`Enter` and `Space`) and focus indicators work across Web and Blitz Native.

## Documentation Shortcode Example

When authoring component docs, shortcodes inside fenced code blocks are rendered as literal code and are not expanded:

```markdown
<ComponentPreview name="ignored-in-fence" />
```
