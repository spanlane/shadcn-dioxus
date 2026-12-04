---
title: Dark Mode (Native)
description: Switch light and dark CSS token scopes in Dioxus Blitz Native applications.
section: Dark Mode
order: 30
---

In Dioxus Native (Blitz), bind the `.dark` class directly on your root container element using a reactive `Signal<bool>`.

```rust title="src/main.rs" showLineNumbers
use dioxus::prelude::*;

#[component]
pub fn App() -> Element {
    let mut dark = use_signal(|| false);
    let root_class = if dark() {
        "dark min-h-screen bg-background text-foreground"
    } else {
        "min-h-screen bg-background text-foreground"
    };

    rsx! {
        div { class: "{root_class}",
            button {
                onclick: move |_| dark.toggle(),
                "Toggle theme"
            }
        }
    }
}
```
