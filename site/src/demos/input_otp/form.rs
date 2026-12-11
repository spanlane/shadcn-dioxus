use dioxus::prelude::*;
use dioxus_icons::lucide::RefreshCw;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonType, ButtonVariant, Card, CardContent, CardDescription, CardFooter,
    CardHeader, CardTitle, Field, FieldDescription, FieldLabel, InputOTP, InputOTPGroup,
    InputOTPSeparator, InputOTPSlot,
};

#[component]
pub fn InputOtpForm() -> Element {
    rsx! {
        Card {
            class: "mx-auto max-w-md",
            has_footer: true,
            CardHeader {
                has_description: true,
                CardTitle { "Verify your login" }
                CardDescription {
                    "Enter the verification code we sent to your email address: "
                    span { class: "font-medium", "m@example.com" }
                    "."
                }
            }
            CardContent {
                Field {
                    div {
                        class: "flex items-center justify-between",
                        FieldLabel {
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
                    InputOTP {
                        max_length: 6,
                        input_id: "otp-verification",
                        required: true,
                        InputOTPGroup {
                            class: "*:data-[slot=input-otp-slot]:h-12 *:data-[slot=input-otp-slot]:w-11 *:data-[slot=input-otp-slot]:text-xl",
                            InputOTPSlot { index: 0 }
                            InputOTPSlot { index: 1 }
                            InputOTPSlot { index: 2 }
                        }
                        InputOTPSeparator { class: "mx-2" }
                        InputOTPGroup {
                            class: "*:data-[slot=input-otp-slot]:h-12 *:data-[slot=input-otp-slot]:w-11 *:data-[slot=input-otp-slot]:text-xl",
                            InputOTPSlot { index: 3 }
                            InputOTPSlot { index: 4 }
                            InputOTPSlot { index: 5 }
                        }
                    }
                    FieldDescription {
                        a { href: "#", "I no longer have access to this email address." }
                    }
                }
            }
            CardFooter {
                Field {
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
