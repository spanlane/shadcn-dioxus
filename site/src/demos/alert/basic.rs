use dioxus::prelude::*;
use shadcn_dioxus::icons::CircleCheck;
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle};

#[component]
pub fn AlertBasic() -> Element {
    rsx! {
        Alert { has_icon: true, class: "max-w-md",
            CircleCheck {}
            AlertTitle { "Account updated successfully" }
            AlertDescription {
                "Your profile information has been saved. Changes will be reflected immediately."
            }
        }
    }
}
