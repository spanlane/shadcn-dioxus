---
title: Input OTP
description: Accessible one-time password input with copy/paste support and active-slot caret.
section: Components
order: 160
---

<ComponentPreview name="input-otp-demo" description="Six-digit InputOTP split into two groups with a separator and live value state." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add input-otp
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="input-otp" title="src/components/ui/input_otp.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot};

#[component]
pub fn Example() -> Element {
    let mut code = use_signal(String::new);

    rsx! {
        InputOTP {
            max_length: 6,
            value: Some(code()),
            on_value_change: move |next| code.set(next),
            InputOTPGroup {
                InputOTPSlot { index: 0 }
                InputOTPSlot { index: 1 }
                InputOTPSlot { index: 2 }
            }
            InputOTPSeparator {}
            InputOTPGroup {
                InputOTPSlot { index: 3 }
                InputOTPSlot { index: 4 }
                InputOTPSlot { index: 5 }
            }
        }
    }
}
```

## Accessibility

`InputOTP` wraps `monoxus::pin_input::PinInputRoot` with a single underlying input for screen readers, paste handling, and autofill (`PinInputAutoComplete`). `InputOTPSlot` reads pin-input context to emit `data-active="true"|"false"`, render an animated fake caret when active, and propagate `aria-invalid="true"` when invalid. `InputOTPGroup` also reads pin-input context for Blitz Native-safe invalid border and ring styling without `:has()` selectors.
