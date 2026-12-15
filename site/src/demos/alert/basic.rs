use dioxus::prelude::*;
use shadcn_dioxus::Alert;
use shadcn_dioxus::icons::CircleCheck;

#[component]
pub fn AlertBasic() -> Element {
    rsx! {
        Alert::Root { has_icon: true, class: "max-w-md",
            CircleCheck {}
            Alert::Title { "Account updated successfully" }
            Alert::Description {
                "Your profile information has been saved. Changes will be reflected immediately."
            }
        }
    }
}
