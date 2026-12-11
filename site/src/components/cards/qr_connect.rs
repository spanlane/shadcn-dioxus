use std::fmt::Write;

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

fn build_qr_path(cells: &[&str]) -> String {
    let mut path = String::new();
    for (y, row) in cells.iter().enumerate() {
        let bytes = row.as_bytes();
        let mut x = 0;
        while x < bytes.len() {
            if bytes[x] == b'1' {
                let start = x;
                while x < bytes.len() && bytes[x] == b'1' {
                    x += 1;
                }
                let run = x - start;
                let _ = write!(path, "M{start} {y}h{run}v1h-{run}z");
            } else {
                x += 1;
            }
        }
    }
    path
}

#[component]
pub fn QrConnect() -> Element {
    let qr_path = build_qr_path(&QR_CELLS);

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
                        path { d: "{qr_path}", fill: "black" }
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

#[cfg(test)]
mod tests {
    use super::{build_qr_path, QR_CELLS};

    #[test]
    fn qr_path_covers_exact_cells() {
        let d = build_qr_path(&QR_CELLS);
        assert!(!d.is_empty());

        let mut covered = [[false; 21]; 21];
        let mut rest = d.as_str();
        while !rest.is_empty() {
            rest = rest
                .strip_prefix('M')
                .expect("every subpath must start with M");
            let (coords, after_h) = rest.split_once('h').expect("expected h command");
            let (x_str, y_str) = coords
                .split_once(' ')
                .expect("expected space between x and y");
            let x: usize = x_str.parse().expect("valid x coordinate");
            let y: usize = y_str.parse().expect("valid y coordinate");

            let (run_str, after_v) = after_h.split_once("v1h-").expect("expected v1h- segment");
            let run: usize = run_str.parse().expect("valid run length");
            assert!(run > 0, "run length must be positive");

            let (close_run_str, next) = after_v.split_once('z').expect("expected closing z");
            let close_run: usize = close_run_str.parse().expect("valid closing run length");
            assert_eq!(run, close_run, "horizontal return must match run length");
            assert!(y < 21, "y coordinate out of range: {y}");
            assert!(x + run <= 21, "span out of range: {x} + {run}");

            for col in x..(x + run) {
                assert!(!covered[y][col], "duplicate coverage at ({col}, {y})");
                covered[y][col] = true;
            }
            rest = next;
        }

        for (y, row) in QR_CELLS.iter().enumerate() {
            assert_eq!(row.len(), 21);
            for (x, cell) in row.bytes().enumerate() {
                let expected = cell == b'1';
                assert_eq!(
                    covered[y][x], expected,
                    "coverage mismatch at ({x}, {y}): expected {expected}"
                );
            }
        }
    }
}
