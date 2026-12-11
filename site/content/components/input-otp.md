---
title: Input OTP
description: Accessible one-time password component with copy-paste functionality.
section: Components
order: 160
---

<ComponentPreview name="input-otp-demo" />

## About

Input OTP provides a single accessible underlying `<input>` paired with visual slot cells, supporting clipboard paste, SMS autofill (`one-time-code`), active-slot caret rendering, and typed character validation patterns (`PinInputPattern`).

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

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="input-otp" title="src/components/ui/input_otp.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot};

#[component]
pub fn Example() -> Element {
    rsx! {
        InputOTP {
            max_length: 6,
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

## Composition

Use the following composition to build an `InputOTP`:

```text
InputOTP
├── InputOTPGroup
│   ├── InputOTPSlot
│   ├── InputOTPSlot
│   └── InputOTPSlot
├── InputOTPSeparator
└── InputOTPGroup
    ├── InputOTPSlot
    ├── InputOTPSlot
    └── InputOTPSlot
```

## Pattern

Use the `pattern` prop with `PinInputPattern` (`Any`, `Digits`, `Alpha`, `Alphanumeric`, or `Custom(Callback<String, bool>)`) to restrict accepted characters.

```rust showLineNumbers {1,4}
use shadcn_dioxus::{InputOTP, InputOTPGroup, InputOTPSlot, PinInputPattern};

InputOTP {
    max_length: 6,
    pattern: PinInputPattern::Digits,
    // ...
}
```

<ComponentPreview name="input-otp-pattern" />

## Separator

Use `InputOTPSeparator` to visually divide groups of OTP slots.

<ComponentPreview name="input-otp-separator" />

## Disabled

Use `disabled: true` to disable input and apply `disabled:cursor-not-allowed` to the underlying `<input>`.

<ComponentPreview name="input-otp-disabled" />

## Controlled

Use `value` and `on_value_change` to control the OTP input state.

<ComponentPreview name="input-otp-controlled" />

## Invalid

Pass `invalid: Some(true)` on `InputOTP` (or `"aria-invalid": "true"` on individual `InputOTPSlot` elements) to display validation error styling.

<ComponentPreview name="input-otp-invalid" />

## Four Digits

A 4-digit numeric PIN pattern using `PinInputPattern::Digits`.

<ComponentPreview name="input-otp-four-digits" />

## Alphanumeric

Use `PinInputPattern::Alphanumeric` to accept both letters and digits.

<ComponentPreview name="input-otp-alphanumeric" />

## Form

<ComponentPreview name="input-otp-form" previewClassName="h-[30rem]" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="input-otp-rtl" direction="rtl" />

## Accessibility

`InputOTP` manages a single native `<input>` for screen readers, keyboard selection, clipboard paste, and autofill (`PinInputAutoComplete::OneTimeCode`). Use `input_id` when pairing with a `FieldLabel` (`r#for`), and `invalid: Some(true)` so both `InputOTPGroup` and each `InputOTPSlot` reflect `aria-invalid="true"`.

## API Reference

| Component | Key Props |
| --- | --- |
| `InputOTP` | `max_length` (`6`), `value`, `default_value`, `on_value_change`, `on_complete`, `pattern` (`PinInputPattern`), `input_mode` (`PinInputMode`), `autocomplete` (`PinInputAutoComplete`), `mask`, `mask_char`, `disabled`, `read_only`, `required`, `invalid`, `input_id`, `class` (forwarded to `<input>`), `container_class` |
| `InputOTPGroup` | `id`, `class` |
| `InputOTPSlot` | `index` (`usize`), `id`, `class` |
| `InputOTPSeparator` | `id`, `class` |
