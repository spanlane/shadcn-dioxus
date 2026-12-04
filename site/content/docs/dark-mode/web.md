---
title: Dark Mode (Web)
description: Hydration-safe dark mode with localStorage and pre-paint script in Dioxus Web and Fullstack.
section: Dark Mode
order: 20
---

To prevent a flash of unstyled content (FOUC) on initial load, apply the `.dark` class in an inline `<script>` inside `index.html` before WebAssembly hydrates, and initialize your Dioxus theme signal to `None` on SSR so server and client markup match.

<Steps>

### Add the pre-paint script to `index.html`

```html title="index.html" showLineNumbers
<script>
  (function () {
    try {
      var stored = localStorage.getItem("shadcn-dioxus-theme");
      var prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
      if (stored === "dark" || (!stored && prefersDark)) {
        document.documentElement.classList.add("dark");
      }
    } catch (_) {}
  })();
</script>
```

### Sync the theme in a WASM `use_effect`

```rust title="src/components/theme_toggle.rs" showLineNumbers
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[component]
pub fn ThemeToggle() -> Element {
    let mut mode = use_signal(|| None::<ThemeMode>);
    // Populate from localStorage / prefers-color-scheme inside use_effect on wasm32
    rsx! {
        button {
            onclick: move |_| {
                let next = match mode() {
                    Some(ThemeMode::Dark) => ThemeMode::Light,
                    _ => ThemeMode::Dark,
                };
                mode.set(Some(next));
            },
            "Toggle theme"
        }
    }
}
```

</Steps>
