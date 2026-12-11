use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuBasic() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open"
                        }
                    }
                }),
            }
            DropdownMenuContent {
                DropdownMenuGroup {
                    DropdownMenuLabel { "My Account" }
                    DropdownMenuItem { "Profile" }
                    DropdownMenuItem { "Billing" }
                    DropdownMenuItem { "Settings" }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { "GitHub" }
                DropdownMenuItem { "Support" }
                DropdownMenuItem { disabled: true, "API" }
            }
        }
    }
}
