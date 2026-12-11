use dioxus::prelude::*;
use dioxus_icons::lucide::{AudioLines, Plus};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize, InputGroupInput, Tooltip,
    TooltipContent, TooltipTrigger,
};

#[component]
pub fn ButtonGroupInputGroup() -> Element {
    let mut voice_enabled = use_signal(|| false);
    let active = voice_enabled();
    let active_str = if active { "true" } else { "false" };

    rsx! {
        ButtonGroup {
            nested: true,
            class: "[--radius:9999rem]",
            ButtonGroup {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Add attachment",
                    Plus { "aria-hidden": "true" }
                }
            }
            ButtonGroup {
                InputGroup {
                    InputGroupInput {
                        placeholder: if active {
                            "Record and send audio..."
                        } else {
                            "Send a message..."
                        },
                        disabled: active,
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::InlineEnd,
                        has_button: true,
                        Tooltip {
                            TooltipTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroupButton {
                                            size: InputGroupButtonSize::IconXs,
                                            class: "data-[active=true]:bg-orange-100 data-[active=true]:text-orange-700 dark:data-[active=true]:bg-orange-800 dark:data-[active=true]:text-orange-100",
                                            on_click: move |_| voice_enabled.set(!voice_enabled()),
                                            "data-active": "{active_str}",
                                            "aria-pressed": "{active_str}",
                                            "aria-label": "Voice Mode",
                                            attributes: attrs,
                                            AudioLines { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            TooltipContent { "Voice Mode" }
                        }
                    }
                }
            }
        }
    }
}
