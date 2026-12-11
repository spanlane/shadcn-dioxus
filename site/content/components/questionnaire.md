---
title: Questionnaire
description: A multi-step questionnaire with single-choice, multiple-choice, freeform, and skippable questions.
section: Components
order: 355
---

<ComponentPreview
  align="end"
  name="questionnaire-demo"
  previewClassName="min-h-[560px] p-4 sm:p-8"
  description="Multi-step questionnaire with progress indicator, choice cards, freeform input, keyboard shortcuts, and navigation controls."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add questionnaire
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add shadcn-dioxus-primitives
```

<Step>Ensure the peer UI component `button` is installed:</Step>

```bash
shadcn-dioxus add button
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="questionnaire" title="src/components/ui/questionnaire.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireShortcutMode, QuestionnaireSkip, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle,
};

#[component]
pub fn Example() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("direction")
            .with_required(true)
            .with_has_input(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("delegation"),
                QuestionnaireChoiceDefinition::new("questions"),
                QuestionnaireChoiceDefinition::new("both"),
            ]),
        QuestionnaireItemDefinition::new("detail").with_choices(vec![
            QuestionnaireChoiceDefinition::new("focused"),
            QuestionnaireChoiceDefinition::new("complete"),
        ]),
    ];

    rsx! {
        Questionnaire {
            items: Some(items),
            default_item: "direction",
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            on_submit: move |data: QuestionnaireSubmitData| {
                let _ = data.values.get("direction");
            },
            QuestionnaireProgress {}
            QuestionnaireItem { name: "direction", required: true,
                QuestionnaireTitle { "What should we prototype next?" }
                QuestionnaireDescription { "Choose a direction or write your own." }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "delegation",
                        span { class: "font-medium", "Delegation" }
                        span { class: "text-muted-foreground",
                            "Show how work moves to a specialist."
                        }
                    }
                    QuestionnaireChoice { value: "questions",
                        span { class: "font-medium", "Question prompts" }
                        span { class: "text-muted-foreground",
                            "Show choices while the interface waits."
                        }
                    }
                    QuestionnaireChoice { value: "both", "Both together" }
                    QuestionnaireInput {
                        "aria-label": "Another answer",
                        placeholder: "Type another answer...",
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireItem { name: "detail",
                QuestionnaireTitle { "How much detail should it include?" }
                QuestionnaireDescription { "Skip this if you are not sure yet." }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "focused", "Focused" }
                    QuestionnaireChoice { value: "complete", "Complete flow" }
                }
                QuestionnaireError {}
            }
            QuestionnaireActions {
                QuestionnairePrevious {}
                QuestionnaireSkip {}
                QuestionnaireNext {}
                QuestionnaireSubmit {}
            }
        }
    }
}
```

## Composition

```text
Questionnaire
├── QuestionnaireProgress
├── QuestionnaireItem
│   ├── QuestionnaireTitle
│   ├── QuestionnaireDescription
│   ├── QuestionnaireChoices
│   │   ├── QuestionnaireChoice
│   │   │   └── QuestionnaireChoiceDescription
│   │   └── QuestionnaireInput
│   └── QuestionnaireError
└── QuestionnaireActions
    ├── QuestionnairePrevious
    ├── QuestionnaireSkip
    ├── QuestionnaireNext
    └── QuestionnaireSubmit
```

`Questionnaire` owns the ordered items, active item, answer state, validation, progress, and navigation. The containing page, card, dialog, or drawer owns close and cancellation behavior, persistence, transport, and branching.

## Server Rendering

Pass `items: Some(Vec<QuestionnaireItemDefinition>)` on `Questionnaire` so server-rendered HTML immediately reflects the active item, step totals in `QuestionnaireProgress`, visible navigation actions, and shortcut badges before client hydration.

## Multiple Selection

Set `multiple: true` on `QuestionnaireItem` when a question accepts more than one fixed answer.

<ComponentPreview
  align="end"
  name="questionnaire-multiple"
  previewClassName="min-h-[420px] p-4 sm:p-8"
/>

## Freeform Answer

Compose `QuestionnaireInput` alongside `QuestionnaireChoice` options when the user can provide a custom response.

<ComponentPreview
  align="end"
  name="questionnaire-freeform"
  previewClassName="min-h-[420px] p-4 sm:p-8"
/>

## Explicit Skip

Add `QuestionnaireSkip` when an optional item may be intentionally left unanswered and tracked via `on_status_change`.

<ComponentPreview
  align="end"
  name="questionnaire-skip"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Shortcuts

Assign a letter or number shortcut key to each enabled option with `shortcuts: Some(QuestionnaireShortcutMode::Letters | Numbers)`.

<ComponentPreview
  align="end"
  name="questionnaire-shortcuts"
  previewClassName="min-h-[480px] p-4 sm:p-8"
/>

## Custom Validation

Combine controlled navigation (`item` + `on_item_change`) with custom cross-step validation to return to an invalid step and present its error message.

<ComponentPreview
  align="end"
  name="questionnaire-validation"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Controlled

Control the active step from host state to display external status or coordinate with surrounding UI.

<ComponentPreview
  align="end"
  name="questionnaire-controlled"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Resume

Restore a saved `default_item` and default answers (`default_checked`, `default_value`), and include a reset button (`ButtonType::Reset`) to revert edits back to the saved draft.

<ComponentPreview
  align="end"
  name="questionnaire-resume"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Conditional Items

Disable steps dynamically (`disabled: true`) when they do not apply to the user's earlier answers.

<ComponentPreview
  align="end"
  name="questionnaire-conditional"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Navigation State

Read `QuestionnaireItemStatus` via `on_status_change` to disable `QuestionnaireNext` and `QuestionnaireSubmit` until the current step is answered.

<ComponentPreview
  align="end"
  name="questionnaire-navigation-state"
  previewClassName="min-h-[480px] p-4 sm:p-8"
/>

## Custom Progress

Read `use_questionnaire().root_state()` inside `QuestionnaireProgress` children to build custom segmented progress indicators.

<ComponentPreview
  align="end"
  name="questionnaire-progress"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Animated Items

Animate the active `QuestionnaireItem` with `data-active:*` utilities while keeping progress and action buttons stationary.

<ComponentPreview
  align="end"
  name="questionnaire-animated"
  previewClassName="min-h-[520px] p-4 sm:p-8"
/>

## Card

Compose `Questionnaire` with `Card` slots using `child` renderers on `QuestionnaireTitle` and `QuestionnaireDescription` to keep heading semantics intact.

<ComponentPreview
  align="end"
  name="questionnaire-card"
  previewClassName="min-h-[560px] p-4 sm:p-8"
/>

## Dialog

Compose `Questionnaire` inside a `Dialog` while keeping dismissal and cancellation host-owned.

<ComponentPreview
  align="end"
  name="questionnaire-dialog"
  previewClassName="min-h-[320px] p-4 sm:p-8"
/>

## API Reference

### Questionnaire

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `items` | `Option<Vec<QuestionnaireItemDefinition>>` | `None` | Declarative item definitions for SSR progress, actions, and shortcuts. |
| `item` / `default_item` | `Option<String>` | `None` | Controlled or initial active step name. |
| `shortcuts` | `Option<QuestionnaireShortcutMode>` | `None` | Enables `Letters` (`A`, `B`, ...) or `Numbers` (`1`, `2`, ...) shortcuts. |
| `no_validate` | `bool` | `true` | Disables native browser validation popups in favor of managed error slots. |
| `on_item_change` | `Option<EventHandler<String>>` | `None` | Fired when the active step changes. |
| `on_value_change` | `Option<EventHandler<QuestionnaireValueChange>>` | `None` | Fired whenever a step's choices or freeform input changes. |
| `on_submit` | `Option<EventHandler<QuestionnaireSubmitData>>` | `None` | Fired on submission once all enabled steps pass validation. |
| `on_skip` / `on_reset` | `Option<EventHandler<...>>` | `None` | Fired when a step is skipped or the form resets. |

### QuestionnaireItem

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `name` | `String` | Required | Unique step identifier used in navigation and submission payloads. |
| `required` | `bool` | `false` | Requires at least one choice or non-empty input before advancing or submitting. |
| `multiple` | `bool` | `false` | Switches choice semantics from single-select radio buttons to multi-select checkboxes. |
| `disabled` | `bool` | `false` | Excludes the step from navigation, progress counts, and validation. |
| `invalid` | `bool` | `false` | Forces invalid state (`aria-invalid`) for external or cross-step validation errors. |
| `default_choices` / `default_input` | `Option<Vec<String>>` / `Option<String>` | `None` | Initial answers for resuming drafts. |
| `on_status_change` | `Option<EventHandler<QuestionnaireItemStatus>>` | `None` | Emits `Unanswered`, `Answered`, or `Skipped` transitions. |

### Subcomponents

| Component | Key Props | Description |
| --- | --- | --- |
| `QuestionnaireProgress` | `class`, `child`, `children` | Named progressbar (`role="progressbar"`) displaying step progress. |
| `QuestionnaireTitle` | `id`, `class`, `child` | Semantic `<legend>` heading for a `QuestionnaireItem`. |
| `QuestionnaireDescription` | `id`, `class`, `child` | Helper description linked via `aria-describedby`. |
| `QuestionnaireChoices` | `class`, `child` | Grid container for `QuestionnaireChoice` and `QuestionnaireInput`. |
| `QuestionnaireChoice` | `value`, `checked`, `default_checked`, `disabled`, `on_change` | Radio or checkbox choice card with indicator and shortcut badge. |
| `QuestionnaireChoiceDescription` | `class` | Secondary description text inside a `QuestionnaireChoice`. |
| `QuestionnaireInput` | `r#type`, `value`, `default_value`, `placeholder`, `disabled` | Freeform answer `<input>`; always provide `aria-label` or `aria-labelledby`. |
| `QuestionnaireError` | `class`, `child`, `children` | Validation error slot linked to the step via `aria-describedby`. |
| `QuestionnaireActions` | `class` | Footer layout grid positioning previous, skip, next, and submit buttons. |
| `QuestionnairePrevious` / `QuestionnaireSkip` / `QuestionnaireNext` / `QuestionnaireSubmit` | `variant`, `size`, `disabled`, `on_click`, `child` | Navigation and submission buttons accepting standard `ButtonVariant` and `ButtonSize` props. |

## Accessibility

- Each `QuestionnaireItem` renders a `<fieldset>` with `QuestionnaireTitle` as its `<legend>`, associating `QuestionnaireDescription` and active `QuestionnaireError` messages via deterministic ARIA IDs and exposing `aria-invalid` on invalid steps and controls.
- Fixed choices preserve native radio (`multiple: false`) and checkbox (`multiple: true`) behavior with arrow-key navigation and optional letter or number shortcuts.
- `QuestionnaireProgress` exposes `role="progressbar"` with live step updates; inactive items and actions are hidden and non-interactive.
- Always provide an accessible name on `QuestionnaireInput` using a visible label, `aria-label`, or `aria-labelledby`—a placeholder alone is not an accessible label.
