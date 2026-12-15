use dioxus::prelude::*;
use shadcn_dioxus::Menubar;

#[component]
pub fn MenubarRadio() -> Element {
    let mut user = use_signal(|| "benoit".to_string());
    let mut theme = use_signal(|| "system".to_string());

    rsx! {
        Menubar::Root { class: "w-72",
            Menubar::Menu { value: "profiles",
                Menubar::Trigger { "Profiles" }
                Menubar::Content {
                    Menubar::RadioGroup {
                        value: Some(user()),
                        on_value_change: move |next| user.set(next),
                        Menubar::RadioItem { value: "andy", "Andy" }
                        Menubar::RadioItem { value: "benoit", "Benoit" }
                        Menubar::RadioItem { value: "luis", "Luis" }
                    }
                    Menubar::Separator {}
                    Menubar::Item { inset: true, "Edit..." }
                    Menubar::Item { inset: true, "Add Profile..." }
                }
            }
            Menubar::Menu { value: "theme",
                Menubar::Trigger { "Theme" }
                Menubar::Content {
                    Menubar::RadioGroup {
                        value: Some(theme()),
                        on_value_change: move |next| theme.set(next),
                        Menubar::RadioItem { value: "light", "Light" }
                        Menubar::RadioItem { value: "dark", "Dark" }
                        Menubar::RadioItem { value: "system", "System" }
                    }
                }
            }
        }
    }
}
