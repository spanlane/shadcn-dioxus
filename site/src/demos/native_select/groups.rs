use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOptGroup, NativeSelectOption};

#[component]
pub fn NativeSelectGroups() -> Element {
    rsx! {
        NativeSelect { "aria-label": "Select department",
            NativeSelectOption { value: "", "Select department" }
            NativeSelectOptGroup { label: "Engineering",
                NativeSelectOption { value: "frontend", "Frontend" }
                NativeSelectOption { value: "backend", "Backend" }
                NativeSelectOption { value: "devops", "DevOps" }
            }
            NativeSelectOptGroup { label: "Sales",
                NativeSelectOption { value: "sales-rep", "Sales Rep" }
                NativeSelectOption { value: "account-manager", "Account Manager" }
                NativeSelectOption { value: "sales-director", "Sales Director" }
            }
            NativeSelectOptGroup { label: "Operations",
                NativeSelectOption { value: "support", "Customer Support" }
                NativeSelectOption { value: "product-manager", "Product Manager" }
                NativeSelectOption { value: "ops-manager", "Operations Manager" }
            }
        }
    }
}
