use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter,
    SheetHeader, SheetSide, SheetTitle, SheetTrigger,
};

const SHEET_SIDES: &[(&str, SheetSide)] = &[
    ("top", SheetSide::Top),
    ("right", SheetSide::Right),
    ("bottom", SheetSide::Bottom),
    ("left", SheetSide::Left),
];

#[component]
pub fn SheetSideDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-2",
            for (label, side) in SHEET_SIDES {
                {
                    let label_text = *label;
                    let target_side = *side;
                    rsx! {
                        Sheet {
                            key: "{label_text}",
                            SheetTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            class: "capitalize",
                                            attributes: attrs,
                                            "{label_text}"
                                        }
                                    }
                                }),
                            }
                            SheetContent {
                                side: target_side,
                                class: "data-[side=bottom]:max-h-[50vh] data-[side=top]:max-h-[50vh]",
                                SheetHeader {
                                    SheetTitle { "Edit profile" }
                                    SheetDescription {
                                        "Make changes to your profile here. Click save when you're done."
                                    }
                                }
                                div {
                                    class: "no-scrollbar overflow-y-auto px-4",
                                    for index in 0..10 {
                                        p {
                                            key: "{index}",
                                            class: "mb-2 leading-relaxed",
                                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat."
                                        }
                                    }
                                }
                                SheetFooter {
                                    SheetClose {
                                        child: Callback::new(move |attrs: Vec<Attribute>| {
                                            rsx! {
                                                Button {
                                                    attributes: attrs,
                                                    "Save changes"
                                                }
                                            }
                                        }),
                                    }
                                    SheetClose {
                                        child: Callback::new(move |attrs: Vec<Attribute>| {
                                            rsx! {
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    attributes: attrs,
                                                    "Cancel"
                                                }
                                            }
                                        }),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
