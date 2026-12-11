use dioxus::prelude::*;
use dioxus_icons::lucide::{Building2, CreditCard, Wallet};
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuRadioIcons() -> Element {
    let mut payment_method = use_signal(|| "card".to_string());

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Payment Method"
                        }
                    }
                }),
            }
            DropdownMenuContent {
                class: "min-w-56",
                DropdownMenuGroup {
                    DropdownMenuLabel { "Select Payment Method" }
                    DropdownMenuRadioGroup {
                        value: payment_method(),
                        on_value_change: move |next: String| payment_method.set(next),
                        DropdownMenuRadioItem {
                            value: "card",
                            CreditCard { class: "size-4", "aria-hidden": "true" }
                            "Credit Card"
                        }
                        DropdownMenuRadioItem {
                            value: "paypal",
                            Wallet { class: "size-4", "aria-hidden": "true" }
                            "PayPal"
                        }
                        DropdownMenuRadioItem {
                            value: "bank",
                            Building2 { class: "size-4", "aria-hidden": "true" }
                            "Bank Transfer"
                        }
                    }
                }
            }
        }
    }
}
