//! Minimal Bedrock batch/text-packet rewriting for the `packets` grant.
//!
//! A relayed batch body is a sequence of `[var_u32 length][var_u32 header]
//! [body]` entries. The header packs a ten-bit packet id plus two-bit sender
//! and target subclient ids. Only `Text` packets (id 9) are decoded; every
//! other entry is copied through byte-for-byte.

use crate::shaping;

/// Bedrock `Text` packet id.
const TEXT_PACKET_ID: u32 = 9;

/// `TextData::AuthorAndMessage` — the chat layout servers actually send.
const TEXT_DATA_AUTHOR_AND_MESSAGE: u32 = 1;

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

/// A `var_u32`-length-prefixed string field: `(prefix_start, payload_start,
/// payload_end)` as absolute positions in the packet entry.
struct StrSpan {
    prefix: usize,
    start: usize,
    end: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    fn u8(&mut self) -> Option<u8> {
        let b = *self.buf.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }

    fn var_u32(&mut self) -> Option<u32> {
        let mut value = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.u8()?;
            value |= u32::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }

    /// Reads a `var_u32`-length-prefixed byte string.
    fn string_span(&mut self) -> Option<StrSpan> {
        let prefix = self.pos;
        let len = self.var_u32()? as usize;
        let start = self.pos;
        if len > self.remaining() {
            return None;
        }
        self.pos += len;
        Some(StrSpan {
            prefix,
            start,
            end: self.pos,
        })
    }
}

fn put_var_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut b = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            b |= 0x80;
        }
        out.push(b);
        if value == 0 {
            break;
        }
    }
}

/// Rewrites the message strings of one encoded `Text` packet entry (header
/// varint included). `from_client` marks client-to-server traffic, where
/// leading `/` commands keep their logical order for the server. Returns the
/// rewritten entry, or `None` when nothing changed or the layout is unknown.
fn rewrite_text_entry(entry: &[u8], from_client: bool) -> Option<Vec<u8>> {
    let mut head = Reader::new(entry);
    let header_raw = head.var_u32()?;
    if header_raw & 0x3ff != TEXT_PACKET_ID {
        return None;
    }
    let body_start = head.pos;

    let mut r = Reader::new(&entry[body_start..]);
    r.u8()?; // localize
    let discriminant = r.var_u32()?;
    if discriminant > 2 {
        return None;
    }
    r.u8()?; // message_type

    // Locate the `message` string span inside the entry bytes.
    let message = match discriminant {
        0 => r.string_span()?,
        TEXT_DATA_AUTHOR_AND_MESSAGE => {
            r.string_span()?; // player_name — never reshaped
            r.string_span()?
        }
        _ => {
            let message = r.string_span()?;
            let params = r.var_u32()? as usize;
            if params > 8 {
                return None;
            }
            for _ in 0..params {
                r.string_span()?;
            }
            r.u8()?; // queue
            message
        }
    };

    // Skip sender_xuid and platform_id, then the optional filtered_message.
    r.string_span()?;
    r.string_span()?;
    let filtered_span = if r.u8()? == 1 {
        Some(r.string_span()?)
    } else {
        None
    };
    if r.pos != r.buf.len() {
        return None; // trailing bytes we do not understand — leave untouched
    }

    let abs = |s: &StrSpan| StrSpan {
        prefix: body_start + s.prefix,
        start: body_start + s.start,
        end: body_start + s.end,
    };
    let message = abs(&message);
    let filtered = filtered_span.as_ref().map(abs);

    let original = std::str::from_utf8(&entry[message.start..message.end]).ok()?;
    // Outgoing commands stay logical-order so the server parses them.
    if from_client && original.starts_with('/') {
        return None;
    }

    let mut edits: Vec<(StrSpan, String)> = Vec::new();
    if let Some(shaped) = shaping::reshape(original) {
        edits.push((
            StrSpan {
                prefix: message.prefix,
                start: message.start,
                end: message.end,
            },
            shaped,
        ));
    }
    if let Some(f) = &filtered {
        if let Ok(text) = std::str::from_utf8(&entry[f.start..f.end]) {
            if !text.is_empty() {
                if let Some(shaped) = shaping::reshape(text) {
                    edits.push((
                        StrSpan {
                            prefix: f.prefix,
                            start: f.start,
                            end: f.end,
                        },
                        shaped,
                    ));
                }
            }
        }
    }
    if edits.is_empty() {
        return None;
    }

    // Splice each `[length varint][bytes]` field back-to-front. Presentation
    // forms are same-width or shorter (ligatures), so lengths never grow.
    edits.sort_by_key(|e| e.0.prefix);
    let mut out = entry.to_vec();
    for (span, text) in edits.into_iter().rev() {
        let mut len_buf = Vec::new();
        put_var_u32(&mut len_buf, text.len() as u32);
        out.splice(span.prefix..span.end, len_buf.into_iter().chain(text.bytes()));
    }
    Some(out)
}

/// Processes one relayed batch body, rewriting `Text` packets in place.
/// Returns `None` when nothing changed so the host forwards the original.
pub(crate) fn process_batch(from_client: bool, batch: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(batch.len());
    let mut r = Reader::new(batch);
    let mut changed = false;
    while r.pos < batch.len() {
        let entry_start = r.pos;
        let len = r.var_u32()? as usize;
        if len > r.remaining() {
            return None;
        }
        let entry_end = r.pos + len;
        let entry = &batch[r.pos..entry_end];
        r.pos = entry_end;

        match rewrite_text_entry(entry, from_client) {
            Some(new_entry) => {
                changed = true;
                put_var_u32(&mut out, new_entry.len() as u32);
                out.extend_from_slice(&new_entry);
            }
            None => out.extend_from_slice(&batch[entry_start..entry_end]),
        }
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var_u32(v: u32) -> Vec<u8> {
        let mut out = Vec::new();
        put_var_u32(&mut out, v);
        out
    }

    fn string_field(text: &str) -> Vec<u8> {
        let mut out = var_u32(text.len() as u32);
        out.extend_from_slice(text.as_bytes());
        out
    }

    /// Builds one `[len][header][body]` batch entry holding a chat `Text`
    /// packet with the given author and message.
    fn chat_entry(author: &str, message: &str) -> Vec<u8> {
        let mut body = vec![0u8]; // localize = false
        body.extend_from_slice(&var_u32(1)); // AuthorAndMessage
        body.push(1); // message_type = Chat
        body.extend_from_slice(&string_field(author));
        body.extend_from_slice(&string_field(message));
        body.extend_from_slice(&string_field("xuid"));
        body.extend_from_slice(&string_field(""));
        body.push(0); // no filtered_message

        let header = 9u32; // Text id, subclients 0
        let mut entry = var_u32(header);
        entry.extend_from_slice(&body);

        let mut batch_entry = var_u32(entry.len() as u32);
        batch_entry.extend_from_slice(&entry);
        batch_entry
    }

    /// Extracts the message payload span from a rewritten batch (single entry).
    fn message_of(batch: &[u8]) -> String {
        let mut outer = Reader::new(batch);
        let entry_len = outer.var_u32().unwrap() as usize;
        let entry = &batch[outer.pos..outer.pos + entry_len];
        let mut head = Reader::new(entry);
        head.var_u32();
        let body_start = head.pos;
        let mut r = Reader::new(&entry[body_start..]);
        r.u8();
        assert_eq!(r.var_u32(), Some(1));
        assert_eq!(r.u8(), Some(1));
        r.string_span(); // author
        let m = r.string_span().unwrap();
        String::from_utf8(entry[body_start + m.start..body_start + m.end].to_vec()).unwrap()
    }

    #[test]
    fn reshapes_incoming_chat() {
        let batch = chat_entry("Player", "مرحبا بالعالم");
        let out = process_batch(false, &batch).expect("batch changed");
        let msg = message_of(&out);
        let expected = shaping::reshape("مرحبا بالعالم").unwrap();
        assert_eq!(msg, expected);
        // Author and framing survive.
        assert!(out.windows(6).any(|w| w == b"Player"));
    }

    #[test]
    fn reshapes_outgoing_chat() {
        let batch = chat_entry("", "تجربة");
        let out = process_batch(true, &batch).expect("batch changed");
        assert_eq!(message_of(&out), shaping::reshape("تجربة").unwrap());
    }

    #[test]
    fn leaves_commands_and_latin_alone() {
        let batch = chat_entry("", "/give @s diamond");
        assert!(process_batch(true, &batch).is_none());
        let batch = chat_entry("", "hello world");
        assert!(process_batch(false, &batch).is_none());
    }

    #[test]
    fn passes_non_text_packets_through() {
        // MovePlayerAbsolute-ish: id 144 with arbitrary body.
        let mut entry = var_u32(144);
        entry.extend_from_slice(&[0xAA; 20]);
        let mut batch = var_u32(entry.len() as u32);
        batch.extend_from_slice(&entry);
        assert!(process_batch(false, &batch).is_none());
    }
}
