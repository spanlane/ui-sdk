//! Pure `#![no_std]` persistence codec for resizable panel group layouts.
//!
//! Stores one JSON object per `auto_save_id`, keyed by comma-joined panel IDs
//! (e.g. `{"sidebar,main":[30,70],"sidebar,main,inspector":[20,60,20]}`) so
//! dynamic panel configurations each preserve their own saved proportions.

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};

use crate::{foundation::shared::format_compact_f64, math::round_f64};

const MAX_JSON_DEPTH: usize = 64;

/// Builds a brand-neutral storage key for a resizable group's `auto_save_id`.
pub fn resizable_storage_key(auto_save_id: &str) -> String {
    format!("resizable-layout:{auto_save_id}")
}

/// Rounds each percentage in `layout` to 3 decimal places (`round(x * 1000) / 1000`),
/// normalizing `-0.0` and non-finite inputs to `0.0`.
pub fn round_layout_3dp(layout: &[f64]) -> Vec<f64> {
    layout
        .iter()
        .map(|&size| {
            if !size.is_finite() {
                return 0.0;
            }
            let rounded = round_f64(size * 1000.0) / 1000.0;
            if rounded == 0.0 { 0.0 } else { rounded }
        })
        .collect()
}

/// Loads the saved layout for `panel_ids` from a raw JSON object string.
///
/// Returns `None` when `panel_ids` is empty, `raw` is not a valid JSON object,
/// the entry for `panel_ids.join(",")` is absent, or the value is not a JSON
/// array of finite numbers matching `panel_ids.len()`.
pub fn load_saved_layout(raw: &str, panel_ids: &[String]) -> Option<Vec<f64>> {
    if panel_ids.is_empty() {
        return None;
    }
    let map = parse_json_object_raw(raw)?;
    let key = panel_ids.join(",");
    let value_raw = map.get(&key)?;
    let layout = parse_json_number_array(value_raw)?;
    if layout.len() == panel_ids.len() && layout.iter().all(|v| v.is_finite()) {
        Some(layout)
    } else {
        None
    }
}

/// Inserts or updates the rounded layout for `panel_ids` inside an existing
/// JSON object map (preserving other panel-set entries) and returns the
/// serialized JSON string.
///
/// If `existing_raw` is `None` or corrupt JSON, starts from an empty map.
pub fn save_layout_into(
    existing_raw: Option<&str>,
    panel_ids: &[String],
    layout: &[f64],
) -> String {
    let mut map = existing_raw
        .and_then(parse_json_object_raw)
        .unwrap_or_default();
    let key = panel_ids.join(",");
    let rounded = round_layout_3dp(layout);
    map.insert(key, format_number_array(&rounded));
    serialize_json_object_raw(&map)
}

fn format_number_array(values: &[f64]) -> String {
    let mut out = String::from("[");
    for (index, &value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&format_compact_f64(value));
    }
    out.push(']');
    out
}

fn serialize_json_object_raw(map: &BTreeMap<String, String>) -> String {
    let mut out = String::from("{");
    for (index, (key, raw_value)) in map.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_escaped_json_string(&mut out, key);
        out.push(':');
        out.push_str(raw_value);
    }
    out.push('}');
    out
}

fn push_escaped_json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                out.push_str(&format!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct JsonScanner<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonScanner<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.bump()? != b'"' {
            return None;
        }
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self.bump()?;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{08}'),
                    b'f' => out.push('\u{0C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let first = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&first) {
                            if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                return None;
                            }
                            self.pos += 2;
                            let second = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&second) {
                                return None;
                            }
                            let combined =
                                0x10000 + (((first - 0xD800) as u32) << 10) + ((second - 0xDC00) as u32);
                            out.push(char::from_u32(combined)?);
                        } else if (0xDC00..=0xDFFF).contains(&first) {
                            return None;
                        } else {
                            out.push(char::from_u32(first as u32)?);
                        }
                    }
                    _ => return None,
                }
            } else if b < 0x20 {
                return None;
            } else {
                let ch = self.src[self.pos..].chars().next()?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        None
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let slice = self.bytes.get(self.pos..self.pos + 4)?;
        let mut val: u16 = 0;
        for &b in slice {
            let digit = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => return None,
            };
            val = (val << 4) | digit;
        }
        self.pos += 4;
        Some(val)
    }

    fn scan_number(&mut self) -> Option<&'a str> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek()? {
            b'0' => {
                self.pos += 1;
            }
            b'1'..=b'9' => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return None,
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return None;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return None;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        self.src.get(start..self.pos)
    }

    fn scan_value(&mut self, depth: usize) -> Option<&'a str> {
        if depth > MAX_JSON_DEPTH {
            return None;
        }
        self.skip_ws();
        let start = self.pos;
        match self.peek()? {
            b'"' => {
                let _ = self.parse_string()?;
            }
            b'{' => {
                self.pos += 1;
                self.skip_ws();
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                } else {
                    loop {
                        self.skip_ws();
                        let _ = self.parse_string()?;
                        self.skip_ws();
                        if self.bump()? != b':' {
                            return None;
                        }
                        let _ = self.scan_value(depth + 1)?;
                        self.skip_ws();
                        match self.bump()? {
                            b',' => continue,
                            b'}' => break,
                            _ => return None,
                        }
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                self.skip_ws();
                if self.peek() == Some(b']') {
                    self.pos += 1;
                } else {
                    loop {
                        let _ = self.scan_value(depth + 1)?;
                        self.skip_ws();
                        match self.bump()? {
                            b',' => continue,
                            b']' => break,
                            _ => return None,
                        }
                    }
                }
            }
            b't' => {
                if self.bytes.get(self.pos..self.pos + 4) != Some(b"true") {
                    return None;
                }
                self.pos += 4;
            }
            b'f' => {
                if self.bytes.get(self.pos..self.pos + 5) != Some(b"false") {
                    return None;
                }
                self.pos += 5;
            }
            b'n' => {
                if self.bytes.get(self.pos..self.pos + 4) != Some(b"null") {
                    return None;
                }
                self.pos += 4;
            }
            b'-' | b'0'..=b'9' => {
                let _ = self.scan_number()?;
            }
            _ => return None,
        }
        self.src.get(start..self.pos)
    }
}

fn parse_json_object_raw(raw: &str) -> Option<BTreeMap<String, String>> {
    let mut scanner = JsonScanner::new(raw);
    scanner.skip_ws();
    if scanner.bump()? != b'{' {
        return None;
    }
    let mut map = BTreeMap::new();
    scanner.skip_ws();
    if scanner.peek() == Some(b'}') {
        scanner.pos += 1;
        scanner.skip_ws();
        return scanner.is_eof().then_some(map);
    }
    loop {
        scanner.skip_ws();
        let key = scanner.parse_string()?;
        scanner.skip_ws();
        if scanner.bump()? != b':' {
            return None;
        }
        let value_raw = scanner.scan_value(1)?;
        map.insert(key, String::from(value_raw));
        scanner.skip_ws();
        match scanner.bump()? {
            b',' => continue,
            b'}' => break,
            _ => return None,
        }
    }
    scanner.skip_ws();
    scanner.is_eof().then_some(map)
}

fn parse_json_number_array(raw: &str) -> Option<Vec<f64>> {
    let mut scanner = JsonScanner::new(raw);
    scanner.skip_ws();
    if scanner.bump()? != b'[' {
        return None;
    }
    let mut out = Vec::new();
    scanner.skip_ws();
    if scanner.peek() == Some(b']') {
        scanner.pos += 1;
        scanner.skip_ws();
        return scanner.is_eof().then_some(out);
    }
    loop {
        scanner.skip_ws();
        let num_str = scanner.scan_number()?;
        let value = num_str.parse::<f64>().ok()?;
        if !value.is_finite() {
            return None;
        }
        out.push(value);
        scanner.skip_ws();
        match scanner.bump()? {
            b',' => continue,
            b']' => break,
            _ => return None,
        }
    }
    scanner.skip_ws();
    scanner.is_eof().then_some(out)
}
