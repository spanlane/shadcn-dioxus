use dioxus::prelude::*;
use dioxus_icons::lucide::{Building2, CreditCard, Wallet};
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu};

#[component]
pub fn DropdownMenuRadioIcons() -> Element {
    let mut payment_method = use_signal(|| "card".to_string());

    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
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
            DropdownMenu::Content {
                class: "min-w-56",
                DropdownMenu::Group {
                    DropdownMenu::Label { "Select Payment Method" }
                    DropdownMenu::RadioGroup {
                        value: payment_method(),
                        on_value_change: move |next: String| payment_method.set(next),
                        DropdownMenu::RadioItem {
                            value: "card",
                            CreditCard { class: "size-4", "aria-hidden": "true" }
                            "Credit Card"
                        }
                        DropdownMenu::RadioItem {
                            value: "paypal",
                            Wallet { class: "size-4", "aria-hidden": "true" }
                            "PayPal"
                        }
                        DropdownMenu::RadioItem {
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
