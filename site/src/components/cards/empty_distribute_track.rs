use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{
    Button, Card, CardContent, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia,
    EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn EmptyDistributeTrack() -> Element {
    rsx! {
        Card {
            CardContent {
                Empty { class: "p-4",
                    EmptyMedia { variant: EmptyMediaVariant::Icon, Plus {} }
                    EmptyHeader {
                        EmptyTitle { "Distribute Track" }
                        EmptyDescription {
                            "Upload your first master to start reaching listeners on Spotify, Apple Music, and more."
                        }
                    }
                    EmptyContent {
                        Button { "Create Release" }
                    }
                }
            }
        }
    }
}
