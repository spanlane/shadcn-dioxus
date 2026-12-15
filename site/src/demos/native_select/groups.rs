use dioxus::prelude::*;
use shadcn_dioxus::NativeSelect;

#[component]
pub fn NativeSelectGroups() -> Element {
    rsx! {
        NativeSelect::Root { "aria-label": "Select department",
            NativeSelect::Option { value: "", "Select department" }
            NativeSelect::OptGroup { label: "Engineering",
                NativeSelect::Option { value: "frontend", "Frontend" }
                NativeSelect::Option { value: "backend", "Backend" }
                NativeSelect::Option { value: "devops", "DevOps" }
            }
            NativeSelect::OptGroup { label: "Sales",
                NativeSelect::Option { value: "sales-rep", "Sales Rep" }
                NativeSelect::Option { value: "account-manager", "Account Manager" }
                NativeSelect::Option { value: "sales-director", "Sales Director" }
            }
            NativeSelect::OptGroup { label: "Operations",
                NativeSelect::Option { value: "support", "Customer Support" }
                NativeSelect::Option { value: "product-manager", "Product Manager" }
                NativeSelect::Option { value: "ops-manager", "Operations Manager" }
            }
        }
    }
}
