use dioxus::prelude::*;
use shadcn_dioxus::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator, MenubarTrigger,
};

#[component]
pub fn MenubarRadio() -> Element {
    let mut user = use_signal(|| "benoit".to_string());
    let mut theme = use_signal(|| "system".to_string());

    rsx! {
        Menubar { class: "w-72",
            MenubarMenu { value: "profiles",
                MenubarTrigger { "Profiles" }
                MenubarContent {
                    MenubarRadioGroup {
                        value: Some(user()),
                        on_value_change: move |next| user.set(next),
                        MenubarRadioItem { value: "andy", "Andy" }
                        MenubarRadioItem { value: "benoit", "Benoit" }
                        MenubarRadioItem { value: "luis", "Luis" }
                    }
                    MenubarSeparator {}
                    MenubarItem { inset: true, "Edit..." }
                    MenubarItem { inset: true, "Add Profile..." }
                }
            }
            MenubarMenu { value: "theme",
                MenubarTrigger { "Theme" }
                MenubarContent {
                    MenubarRadioGroup {
                        value: Some(theme()),
                        on_value_change: move |next| theme.set(next),
                        MenubarRadioItem { value: "light", "Light" }
                        MenubarRadioItem { value: "dark", "Dark" }
                        MenubarRadioItem { value: "system", "System" }
                    }
                }
            }
        }
    }
}
