use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Select, SelectItemData, SelectPosition, Switch};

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
        Field::Group { class: "w-full max-w-xs",
            Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                Field::Content {
                    Field::Label { r#for: "align-item", "Align Item" }
                    Field::Description {
                        "Toggle to align the item with the trigger."
                    }
                }
                Switch {
                    id: "align-item",
                    checked: Some(align_item_with_trigger()),
                    on_checked_change: move |next| align_item_with_trigger.set(next),
                }
            }
            Field::Root {
                Select::Root {
                    default_value: "banana",
                    items: Some(items),
                    Select::Trigger {
                        Select::Value {}
                    }
                    Select::Content { position: position,
                        Select::Group {
                            Select::Item { value: "apple", "Apple" }
                            Select::Item { value: "banana", "Banana" }
                            Select::Item { value: "blueberry", "Blueberry" }
                            Select::Item { value: "grapes", "Grapes" }
                            Select::Item { value: "pineapple", "Pineapple" }
                        }
                    }
                }
            }
        }
    }
}
