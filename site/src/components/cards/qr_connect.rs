use dioxus::prelude::*;
use shadcn_dioxus::{Card, CardContent, CardDescription, CardHeader, CardTitle};

const QR_CELLS: [&str; 21] = [
    "111111100101101111111",
    "100000101001001000001",
    "101110101111101011101",
    "101110100100001011101",
    "101110101010101011101",
    "100000100111001000001",
    "111111101010101111111",
    "000000001101000000000",
    "101011111001111010110",
    "010100001110010101001",
    "111010111011101111010",
    "001101000101000010101",
    "110111101111010111011",
    "000000001001010001010",
    "111111101101111101001",
    "100000100010001001111",
    "101110101011101110100",
    "101110100110100010011",
    "101110101000111101110",
    "100000101101000011001",
    "111111101011101101111",
];

#[component]
pub fn QrConnect() -> Element {
    rsx! {
        Card {
            CardContent { class: "flex justify-center pt-6",
                div { class: "rounded-xl border bg-white p-4",
                    svg {
                        view_box: "0 0 21 21",
                        class: "size-40 text-black",
                        role: "img",
                        "aria-label": "Connect device QR code",
                        shape_rendering: "crispEdges",
                        rect { width: "21", height: "21", fill: "white" }
                        for (y , row) in QR_CELLS.iter().enumerate() {
                            for (x , cell) in row.bytes().enumerate() {
                                if cell == b'1' {
                                    rect {
                                        key: "{x}-{y}",
                                        x: "{x}",
                                        y: "{y}",
                                        width: "1",
                                        height: "1",
                                    }
                                }
                            }
                        }
                    }
                }
            }
            CardHeader { has_description: true, class: "text-center",
                CardTitle { "Scan to connect your mobile device" }
                CardDescription { class: "text-balance",
                    "Open the Ledger mobile app and scan this code to link your device."
                }
            }
        }
    }
}
