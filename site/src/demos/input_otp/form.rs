use dioxus::prelude::*;
use dioxus_icons::lucide::RefreshCw;
use shadcn_dioxus::{Button, ButtonSize, ButtonType, ButtonVariant, Card, Field, InputOTP};

#[component]
pub fn InputOtpForm() -> Element {
    rsx! {
        Card::Root {
            class: "mx-auto max-w-md",
            has_footer: true,
            Card::Header {
                has_description: true,
                Card::Title { "Verify your login" }
                Card::Description {
                    "Enter the verification code we sent to your email address: "
                    span { class: "font-medium", "m@example.com" }
                    "."
                }
            }
            Card::Content {
                Field::Root {
                    div {
                        class: "flex items-center justify-between",
                        Field::Label {
                            r#for: "otp-verification",
                            "Verification code"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Xs,
                            RefreshCw { class: "size-3.5", "aria-hidden": "true" }
                            "Resend Code"
                        }
                    }
                    InputOTP::Root {
                        max_length: 6,
                        input_id: "otp-verification",
                        required: true,
                        InputOTP::Group {
                            class: "*:data-[slot=input-otp-slot]:h-12 *:data-[slot=input-otp-slot]:w-11 *:data-[slot=input-otp-slot]:text-xl",
                            InputOTP::Slot { index: 0 }
                            InputOTP::Slot { index: 1 }
                            InputOTP::Slot { index: 2 }
                        }
                        InputOTP::Separator { class: "mx-2" }
                        InputOTP::Group {
                            class: "*:data-[slot=input-otp-slot]:h-12 *:data-[slot=input-otp-slot]:w-11 *:data-[slot=input-otp-slot]:text-xl",
                            InputOTP::Slot { index: 3 }
                            InputOTP::Slot { index: 4 }
                            InputOTP::Slot { index: 5 }
                        }
                    }
                    Field::Description {
                        a { href: "#", "I no longer have access to this email address." }
                    }
                }
            }
            Card::Footer {
                Field::Root {
                    Button {
                        r#type: ButtonType::Submit,
                        class: "w-full",
                        "Verify"
                    }
                    div {
                        class: "text-sm text-muted-foreground",
                        "Having trouble signing in? "
                        a {
                            href: "#",
                            class: "underline underline-offset-4 transition-colors hover:text-primary",
                            "Contact support"
                        }
                    }
                }
            }
        }
    }
}
