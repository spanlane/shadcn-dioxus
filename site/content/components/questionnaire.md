---
title: Questionnaire
description: A multi-step questionnaire with single or multi-select choices, free-text input, validation, and keyboard shortcuts.
section: Components
order: 355
---

<ComponentPreview name="questionnaire-demo" description="Multi-step questionnaire with progress indicator, choice cards, keyboard shortcuts, and navigation controls." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="questionnaire" title="src/components/ui/questionnaire.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice,
    QuestionnaireChoiceDescription, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireError, QuestionnaireItem, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireShortcutMode,
    QuestionnaireSubmit, QuestionnaireTitle,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Questionnaire {
            default_item: "role",
            shortcuts: QuestionnaireShortcutMode::Letters,
            QuestionnaireProgress {}
            QuestionnaireItem { name: "role", required: true,
                QuestionnaireTitle { "What is your primary role?" }
                QuestionnaireDescription { "Select the option that best describes your work." }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "engineer",
                        "Software Engineer"
                        QuestionnaireChoiceDescription { "Build and maintain applications." }
                    }
                    QuestionnaireChoice { value: "designer",
                        "Product Designer"
                        QuestionnaireChoiceDescription { "Design interfaces and systems." }
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireActions {
                QuestionnairePrevious { "Back" }
                QuestionnaireNext { "Next" }
                QuestionnaireSubmit { "Submit" }
            }
        }
    }
}
```

## Accessibility

`Questionnaire` wraps `shadcn-dioxus-primitives` (`shadcn_dioxus_primitives::questionnaire`), rendering each `QuestionnaireItem` as a `<fieldset>` linked to `QuestionnaireTitle`, `QuestionnaireDescription`, and `QuestionnaireError` via deterministic ARIA IDs. `QuestionnaireChoices` and `QuestionnaireChoice` manage radio (single-select) and checkbox (multi-select) semantics, letter/number keyboard shortcuts, arrow navigation, and step validation across both Web and Blitz Native.
