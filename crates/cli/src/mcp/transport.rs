use std::io::{self, BufRead, Write};

use serde_json::Value;

/// Maximum permitted `Content-Length` payload size (16 MiB) to prevent OOM allocations.
pub const MAX_CONTENT_LENGTH: usize = 16 * 1024 * 1024;

/// Wire framing mode detected from incoming MCP stdio traffic.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    #[default]
    NewlineDelimited,
    ContentLength,
}

/// Generic JSON-RPC 2.0 stdio transport supporting both NDJSON and `Content-Length:` framing.
///
/// Reply framing automatically matches the framing of the most recently read message.
pub struct Transport<R: BufRead, W: Write> {
    reader: R,
    writer: W,
    framing: Framing,
}

impl<R: BufRead, W: Write> Transport<R, W> {
    /// Creates a new `Transport` defaulting to newline-delimited JSON framing.
    pub fn new(reader: R, writer: W) -> Self {
        Self {
            reader,
            writer,
            framing: Framing::NewlineDelimited,
        }
    }

    /// Returns the currently active wire framing mode.
    pub fn framing(&self) -> Framing {
        self.framing
    }

    /// Reads the next JSON-RPC message payload, returning `Ok(None)` on clean EOF.
    pub fn read_message(&mut self) -> io::Result<Option<String>> {
        let mut line = String::new();
        loop {
            line.clear();
            let bytes_read = self.reader.read_line(&mut line)?;
            if bytes_read == 0 {
                return Ok(None);
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            if is_framing_header(trimmed) {
                let mut content_length = parse_content_length_header(trimmed)?;
                // Consume remaining headers until the blank separator line.
                let mut header_line = String::new();
                loop {
                    header_line.clear();
                    let header_bytes = self.reader.read_line(&mut header_line)?;
                    if header_bytes == 0 {
                        return Err(io::Error::new(
                            io::ErrorKind::UnexpectedEof,
                            "unexpected EOF while reading Content-Length headers",
                        ));
                    }
                    let header_trimmed = header_line.trim();
                    if header_trimmed.is_empty() {
                        break;
                    }
                    if let Some(len) = parse_content_length_header(header_trimmed)? {
                        content_length = Some(len);
                    }
                }

                let Some(len) = content_length else {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "missing Content-Length header in framed message",
                    ));
                };
                if len > MAX_CONTENT_LENGTH {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!(
                            "Content-Length {len} exceeds maximum allowed size of {MAX_CONTENT_LENGTH} bytes"
                        ),
                    ));
                }

                let mut body = vec![0u8; len];
                self.reader.read_exact(&mut body)?;
                let text = String::from_utf8(body)
                    .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
                self.framing = Framing::ContentLength;
                return Ok(Some(text));
            }

            self.framing = Framing::NewlineDelimited;
            return Ok(Some(trimmed.to_string()));
        }
    }

    /// Writes a JSON-RPC 2.0 message using the currently active wire framing and flushes.
    pub fn write_message(&mut self, msg: &Value) -> io::Result<()> {
        let payload = serde_json::to_string(msg)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        match self.framing {
            Framing::NewlineDelimited => {
                self.writer.write_all(payload.as_bytes())?;
                self.writer.write_all(b"\n")?;
            }
            Framing::ContentLength => {
                let header = format!("Content-Length: {}\r\n\r\n", payload.len());
                self.writer.write_all(header.as_bytes())?;
                self.writer.write_all(payload.as_bytes())?;
            }
        }

        self.writer.flush()
    }
}

fn is_framing_header(line: &str) -> bool {
    let Some((key, _)) = line.split_once(':') else {
        return false;
    };
    let key = key.trim();
    key.eq_ignore_ascii_case("content-length") || key.eq_ignore_ascii_case("content-type")
}

fn parse_content_length_header(line: &str) -> io::Result<Option<usize>> {
    let Some((key, value)) = line.split_once(':') else {
        return Ok(None);
    };
    if !key.trim().eq_ignore_ascii_case("content-length") {
        return Ok(None);
    }

    let len = value.trim().parse::<usize>().map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid Content-Length header value `{}`: {err}", value.trim()),
        )
    })?;
    if len > MAX_CONTENT_LENGTH {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Content-Length {len} exceeds maximum allowed size of {MAX_CONTENT_LENGTH} bytes"
            ),
        ));
    }
    Ok(Some(len))
}
