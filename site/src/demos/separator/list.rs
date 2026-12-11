use dioxus::prelude::*;
use shadcn_dioxus::Separator;

#[component]
pub fn SeparatorList() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2 text-sm",
            dl { class: "flex items-center justify-between",
                dt { "Item 1" }
                dd { class: "text-muted-foreground", "Value 1" }
            }
            Separator {}
            dl { class: "flex items-center justify-between",
                dt { "Item 2" }
                dd { class: "text-muted-foreground", "Value 2" }
            }
            Separator {}
            dl { class: "flex items-center justify-between",
                dt { "Item 3" }
                dd { class: "text-muted-foreground", "Value 3" }
            }
        }
    }
}
