use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldOrientation, Select,
    SelectContent, SelectGroup, SelectItem, SelectItemData, SelectPosition, SelectTrigger,
    SelectValue, Switch,
};

#[component]
pub fn SelectAlignItem() -> Element {
    let mut align_item_with_trigger = use_signal(|| true);

    let items = vec![
        SelectItemData::new("apple", "Apple", false),
        SelectItemData::new("banana", "Banana", false),
        SelectItemData::new("blueberry", "Blueberry", false),
        SelectItemData::new("grapes", "Grapes", false),
        SelectItemData::new("pineapple", "Pineapple", false),
    ];

    let position = if align_item_with_trigger() {
        SelectPosition::ItemAligned
    } else {
        SelectPosition::Popper
    };

    rsx! {
        FieldGroup { class: "w-full max-w-xs",
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                FieldContent {
                    FieldLabel { r#for: "align-item", "Align Item" }
                    FieldDescription {
                        "Toggle to align the item with the trigger."
                    }
                }
                Switch {
                    id: "align-item",
                    checked: Some(align_item_with_trigger()),
                    on_checked_change: move |next| align_item_with_trigger.set(next),
                }
            }
            Field {
                Select {
                    default_value: "banana",
                    items: Some(items),
                    SelectTrigger {
                        SelectValue {}
                    }
                    SelectContent { position: position,
                        SelectGroup {
                            SelectItem { value: "apple", "Apple" }
                            SelectItem { value: "banana", "Banana" }
                            SelectItem { value: "blueberry", "Blueberry" }
                            SelectItem { value: "grapes", "Grapes" }
                            SelectItem { value: "pineapple", "Pineapple" }
                        }
                    }
                }
            }
        }
    }
}
