use dioxus::prelude::*;
use dioxus_icons::lucide::{Maximize, Minimize};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardSize,
    CardTitle, Collapsible, CollapsibleContent, CollapsibleTrigger, Field, FieldGroup, FieldLabel,
    Input,
};

#[component]
pub fn CollapsibleSettings() -> Element {
    let mut open = use_signal(|| false);
    let is_open = open();

    rsx! {
        Card { size: CardSize::Sm, class: "mx-auto w-full max-w-xs",
            CardHeader { has_description: true,
                CardTitle { "Radius" }
                CardDescription { "Set the corner radius of the element." }
            }
            CardContent {
                Collapsible {
                    open: Some(is_open),
                    on_open_change: move |next| open.set(next),
                    class: "flex items-start gap-2",
                    FieldGroup { class: "grid w-full grid-cols-2 gap-2",
                        Field {
                            FieldLabel { r#for: "radius-top-left", class: "sr-only", "Top left" }
                            Input { id: "radius-top-left", placeholder: "0", value: "0" }
                        }
                        Field {
                            FieldLabel { r#for: "radius-top-right", class: "sr-only", "Top right" }
                            Input { id: "radius-top-right", placeholder: "0", value: "0" }
                        }
                        CollapsibleContent { class: "col-span-full grid grid-cols-2 gap-2",
                            Field {
                                FieldLabel { r#for: "radius-bottom-left", class: "sr-only", "Bottom left" }
                                Input { id: "radius-bottom-left", placeholder: "0", value: "0" }
                            }
                            Field {
                                FieldLabel { r#for: "radius-bottom-right", class: "sr-only", "Bottom right" }
                                Input { id: "radius-bottom-right", placeholder: "0", value: "0" }
                            }
                        }
                    }
                    CollapsibleTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Icon,
                                    "aria-label": if is_open { "Collapse individual corners" } else { "Expand individual corners" },
                                    attributes: attrs,
                                    if is_open {
                                        Minimize { "aria-hidden": "true" }
                                    } else {
                                        Maximize { "aria-hidden": "true" }
                                    }
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
