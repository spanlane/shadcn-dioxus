use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardContent, Collapsible, CollapsibleContent,
    CollapsibleTrigger,
};

#[component]
pub fn CollapsibleBasic() -> Element {
    rsx! {
        Card { class: "mx-auto w-full max-w-sm",
            CardContent {
                Collapsible { class: "rounded-md data-[state=open]:bg-muted",
                    CollapsibleTrigger {
                        child: Callback::new(|attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    class: "group w-full",
                                    attributes: attrs,
                                    "Product details"
                                    ChevronDown {
                                        class: "ms-auto transition-transform group-data-[state=open]:rotate-180",
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                        }),
                    }
                    CollapsibleContent { class: "flex flex-col items-start gap-2 p-2.5 pt-0 text-sm",
                        div {
                            "This panel can be expanded or collapsed to reveal additional content."
                        }
                        Button { size: ButtonSize::Xs, "Learn More" }
                    }
                }
            }
        }
    }
}
