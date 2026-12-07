#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use crate::json::JsonValue;

pub mod json {
    use std::collections::BTreeMap;

    #[derive(Debug, Clone, PartialEq)]
    pub enum JsonValue {
        Null,
        Bool(bool),
        Int(i64),
        Float(f64),
        Str(String),
        Array(Vec<JsonValue>),
        Object(BTreeMap<String, JsonValue>),
    }

    impl JsonValue {
        pub fn as_str(&self) -> Option<&str> {
            match self {
                JsonValue::Str(s) => Some(s.as_str()),
                _ => None,
            }
        }

        pub fn as_bool(&self) -> Option<bool> {
            match self {
                JsonValue::Bool(b) => Some(*b),
                _ => None,
            }
        }

        pub fn as_f64(&self) -> Option<f64> {
            match self {
                JsonValue::Float(f) => Some(*f),
                JsonValue::Int(i) => Some(*i as f64),
                _ => None,
            }
        }

        pub fn as_i64(&self) -> Option<i64> {
            match self {
                JsonValue::Int(i) => Some(*i),
                JsonValue::Float(f) if f.is_finite() && f.fract() == 0.0 => Some(*f as i64),
                _ => None,
            }
        }

        pub fn as_array(&self) -> Option<&[JsonValue]> {
            match self {
                JsonValue::Array(a) => Some(a.as_slice()),
                _ => None,
            }
        }

        pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
            match self {
                JsonValue::Object(m) => Some(m),
                _ => None,
            }
        }

        pub fn to_json_string(&self) -> String {
            let mut out = String::new();
            self.write_json(&mut out);
            out
        }

        fn write_json(&self, out: &mut String) {
            match self {
                JsonValue::Null => out.push_str("null"),
                JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
                JsonValue::Int(i) => out.push_str(&format!("{i}")),
                JsonValue::Float(n) => {
                    if !n.is_finite() {
                        out.push_str("null");
                    } else if *n == 0.0 {
                        out.push_str("0.0");
                    } else {
                        let s = format!("{n}");
                        out.push_str(&s);
                        if !s.contains('.') && !s.contains('e') && !s.contains('E') {
                            out.push_str(".0");
                        }
                    }
                }
                JsonValue::Str(s) => write_escaped_str(s, out),
                JsonValue::Array(arr) => {
                    out.push('[');
                    for (i, item) in arr.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        item.write_json(out);
                    }
                    out.push(']');
                }
                JsonValue::Object(map) => {
                    out.push('{');
                    for (i, (k, v)) in map.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        write_escaped_str(k, out);
                        out.push(':');
                        v.write_json(out);
                    }
                    out.push('}');
                }
            }
        }
    }

    fn write_escaped_str(s: &str, out: &mut String) {
        out.push('"');
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\x08' => out.push_str("\\b"),
                '\x0c' => out.push_str("\\f"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }

    pub fn parse_json(input: &str) -> Result<JsonValue, String> {
        let mut parser = Parser {
            bytes: input.as_bytes(),
            pos: 0,
        };
        let val = parser.parse_value()?;
        parser.skip_ws();
        if parser.pos != parser.bytes.len() {
            return Err("Trailing characters after JSON value".to_string());
        }
        Ok(val)
    }

    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }

        fn peek(&self) -> Option<u8> {
            self.bytes.get(self.pos).copied()
        }

        fn parse_value(&mut self) -> Result<JsonValue, String> {
            self.skip_ws();
            match self.peek() {
                Some(b'n') => self.parse_null(),
                Some(b't') | Some(b'f') => self.parse_bool(),
                Some(b'"') => self.parse_string().map(JsonValue::Str),
                Some(b'[') => self.parse_array(),
                Some(b'{') => self.parse_object(),
                Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
                _ => Err("Unexpected token in JSON".to_string()),
            }
        }

        fn parse_null(&mut self) -> Result<JsonValue, String> {
            if self.bytes[self.pos..].starts_with(b"null") {
                self.pos += 4;
                Ok(JsonValue::Null)
            } else {
                Err("Invalid null".to_string())
            }
        }

        fn parse_bool(&mut self) -> Result<JsonValue, String> {
            if self.bytes[self.pos..].starts_with(b"true") {
                self.pos += 4;
                Ok(JsonValue::Bool(true))
            } else if self.bytes[self.pos..].starts_with(b"false") {
                self.pos += 5;
                Ok(JsonValue::Bool(false))
            } else {
                Err("Invalid bool".to_string())
            }
        }

        fn parse_number(&mut self) -> Result<JsonValue, String> {
            let start = self.pos;
            if self.peek() == Some(b'-') {
                self.pos += 1;
            }
            let mut is_float = false;
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else if matches!(b, b'.' | b'e' | b'E') {
                    is_float = true;
                    self.pos += 1;
                } else if matches!(b, b'+' | b'-') && self.pos > start {
                    let prev = self.bytes[self.pos - 1];
                    if matches!(prev, b'e' | b'E') {
                        self.pos += 1;
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            }
            let s = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|e| e.to_string())?;
            if !is_float {
                if let Ok(i) = s.parse::<i64>() {
                    return Ok(JsonValue::Int(i));
                }
            }
            let n: f64 = s.parse().map_err(|_| format!("Invalid number: {s}"))?;
            if !n.is_finite() {
                return Err(format!("Non-finite number: {s}"));
            }
            Ok(JsonValue::Float(n))
        }

        fn read_hex4(&mut self) -> Result<u16, String> {
            if self.pos + 4 > self.bytes.len() {
                return Err("Invalid \\u escape".to_string());
            }
            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                .map_err(|e| e.to_string())?;
            let code = u16::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
            self.pos += 4;
            Ok(code)
        }

        fn parse_string(&mut self) -> Result<String, String> {
            if self.peek() != Some(b'"') {
                return Err("Expected '\"'".to_string());
            }
            self.pos += 1;
            let mut out = String::new();
            while self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                self.pos += 1;
                if b == b'"' {
                    return Ok(out);
                }
                if b == b'\\' {
                    if self.pos >= self.bytes.len() {
                        return Err("Unterminated escape".to_string());
                    }
                    let esc = self.bytes[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\x08'),
                        b'f' => out.push('\x0c'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.read_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                if self.bytes[self.pos..].starts_with(b"\\u") {
                                    self.pos += 2;
                                    let low = self.read_hex4()?;
                                    if !(0xDC00..=0xDFFF).contains(&low) {
                                        return Err("Invalid UTF-16 surrogate pair".to_string());
                                    }
                                    let combined = 0x10000
                                        + (((code as u32 - 0xD800) << 10)
                                            | (low as u32 - 0xDC00));
                                    let ch = char::from_u32(combined)
                                        .ok_or_else(|| "Invalid Unicode scalar".to_string())?;
                                    out.push(ch);
                                } else {
                                    return Err("Unpaired high surrogate".to_string());
                                }
                            } else {
                                let ch = char::from_u32(code as u32)
                                    .ok_or_else(|| "Invalid Unicode scalar".to_string())?;
                                out.push(ch);
                            }
                        }
                        _ => return Err("Unsupported escape".to_string()),
                    }
                } else {
                    let start = self.pos - 1;
                    while self.pos < self.bytes.len() && self.bytes[self.pos] >= 0x80 {
                        self.pos += 1;
                    }
                    let slice = std::str::from_utf8(&self.bytes[start..self.pos])
                        .map_err(|e| e.to_string())?;
                    out.push_str(slice);
                }
            }
            Err("Unterminated string".to_string())
        }

        fn parse_array(&mut self) -> Result<JsonValue, String> {
            self.pos += 1;
            let mut items = Vec::new();
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(JsonValue::Array(items));
            }
            loop {
                items.push(self.parse_value()?);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        return Ok(JsonValue::Array(items));
                    }
                    _ => return Err("Expected ',' or ']'".to_string()),
                }
            }
        }

        fn parse_object(&mut self) -> Result<JsonValue, String> {
            self.pos += 1;
            let mut map = BTreeMap::new();
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(JsonValue::Object(map));
            }
            loop {
                self.skip_ws();
                let key = self.parse_string()?;
                self.skip_ws();
                if self.peek() != Some(b':') {
                    return Err("Expected ':'".to_string());
                }
                self.pos += 1;
                let val = self.parse_value()?;
                map.insert(key, val);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        return Ok(JsonValue::Object(map));
                    }
                    _ => return Err("Expected ',' or '}'".to_string()),
                }
            }
        }
    }
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub mod stack_unwinder {
    use std::collections::{BTreeMap, BTreeSet};

    use super::round4;
    use crate::json::JsonValue;

    struct Frame {
        frame_id: String,
        decision: String,
        assumptions: Vec<String>,
        depends_on: Vec<String>,
        outcome: String,
    }

    pub fn handle_unwind_decision_trace(payload: &BTreeMap<String, JsonValue>) -> Result<JsonValue, String> {
        let raw_frames = payload
            .get("frames")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "Missing 'frames' array".to_string())?;

        let failed_outcome = payload
            .get("failed_outcome")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let mut invalidated_set: BTreeSet<String> = BTreeSet::new();
        if let Some(arr) = payload.get("invalidated_assumptions").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let norm = s.trim().to_lowercase();
                    if !norm.is_empty() {
                        invalidated_set.insert(norm);
                    }
                }
            }
        }

        let mut frames: Vec<Frame> = Vec::with_capacity(raw_frames.len());
        for (idx, item) in raw_frames.iter().enumerate() {
            let obj = item
                .as_object()
                .ok_or_else(|| format!("Frame at index {idx} must be an object"))?;
            let frame_id = obj
                .get("frame_id")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("frame-{idx}"));
            let decision = obj
                .get("decision")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let outcome = obj
                .get("outcome")
                .and_then(|v| v.as_str())
                .unwrap_or("ok")
                .trim()
                .to_lowercase();
            let assumptions = obj
                .get("assumptions")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let depends_on = obj
                .get("depends_on")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            frames.push(Frame {
                frame_id,
                decision,
                assumptions,
                depends_on,
                outcome,
            });
        }

        let mut unwound_flags = vec![false; frames.len()];
        let failed_lower = failed_outcome.as_ref().map(|s| s.to_lowercase());

        for (i, f) in frames.iter().enumerate() {
            let mut hit = f.outcome == "failed";
            if !hit {
                if let Some(ref fl) = failed_lower {
                    if f.frame_id.to_lowercase() == *fl || f.decision.to_lowercase() == *fl {
                        hit = true;
                    }
                }
            }
            if !hit {
                for a in &f.assumptions {
                    if invalidated_set.contains(&a.to_lowercase()) {
                        hit = true;
                        break;
                    }
                }
            }
            unwound_flags[i] = hit;
        }

        // Propagate invalidation transitively across depends_on edges.
        let mut id_to_idx: BTreeMap<String, usize> = BTreeMap::new();
        for (i, f) in frames.iter().enumerate() {
            id_to_idx.entry(f.frame_id.clone()).or_insert(i);
        }

        loop {
            let mut changed = false;
            for (i, f) in frames.iter().enumerate() {
                if unwound_flags[i] {
                    continue;
                }
                for dep in &f.depends_on {
                    if let Some(&dep_idx) = id_to_idx.get(dep) {
                        if unwound_flags[dep_idx] {
                            unwound_flags[i] = true;
                            changed = true;
                            break;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let mut unwound_frames: Vec<JsonValue> = Vec::new();
        for i in (0..frames.len()).rev() {
            if unwound_flags[i] {
                unwound_frames.push(JsonValue::Str(frames[i].frame_id.clone()));
            }
        }

        let mut surviving_frames: Vec<JsonValue> = Vec::new();
        for (i, f) in frames.iter().enumerate() {
            if !unwound_flags[i] {
                surviving_frames.push(JsonValue::Str(f.frame_id.clone()));
            }
        }

        // Pinpoint root-cause frame: earliest unwound frame with no unwound dependency.
        let mut root_idx: Option<usize> = None;
        for (i, f) in frames.iter().enumerate() {
            if !unwound_flags[i] {
                continue;
            }
            let has_unwound_dep = f.depends_on.iter().any(|dep| {
                id_to_idx
                    .get(dep)
                    .map(|&d_idx| unwound_flags[d_idx])
                    .unwrap_or(false)
            });
            if !has_unwound_dep {
                root_idx = Some(i);
                break;
            }
        }
        if root_idx.is_none() {
            root_idx = unwound_flags.iter().position(|&b| b);
        }

        let root_cause_frame_id = root_idx
            .map(|i| JsonValue::Str(frames[i].frame_id.clone()))
            .unwrap_or(JsonValue::Null);

        let root_cause_premise = root_idx
            .and_then(|i| {
                let f = &frames[i];
                for a in &f.assumptions {
                    if invalidated_set.contains(&a.to_lowercase()) {
                        return Some(a.clone());
                    }
                }
                if let Some(first_a) = f.assumptions.first() {
                    return Some(first_a.clone());
                }
                if !f.decision.is_empty() {
                    return Some(f.decision.clone());
                }
                None
            })
            .map(JsonValue::Str)
            .unwrap_or(JsonValue::Null);

        let total = frames.len();
        let unwound_count = unwound_frames.len();
        let blast_radius = if total == 0 {
            0.0
        } else {
            round4(unwound_count as f64 / total as f64)
        };
        let status = if unwound_count > 0 {
            "unwound"
        } else {
            "intact"
        };

        let mut res = BTreeMap::new();
        res.insert("total_frames".to_string(), JsonValue::Int(total as i64));
        res.insert("unwound_count".to_string(), JsonValue::Int(unwound_count as i64));
        res.insert("unwound_frames".to_string(), JsonValue::Array(unwound_frames));
        res.insert("surviving_frames".to_string(), JsonValue::Array(surviving_frames));
        res.insert("root_cause_frame_id".to_string(), root_cause_frame_id);
        res.insert("root_cause_premise".to_string(), root_cause_premise);
        res.insert("blast_radius".to_string(), JsonValue::Float(blast_radius));
        res.insert("status".to_string(), JsonValue::Str(status.to_string()));
        Ok(JsonValue::Object(res))
    }
}

pub mod popper_gate {
    use std::collections::BTreeMap;

    use super::round4;
    use crate::json::JsonValue;

    fn is_vague(s: &str) -> bool {
        let lower = s.trim().to_lowercase();
        matches!(
            lower.as_str(),
            "" | "tbd" | "todo" | "none" | "n/a" | "na" | "unknown" | "later"
        )
    }

    pub fn handle_verify_popper_falsifiers(payload: &BTreeMap<String, JsonValue>) -> Result<JsonValue, String> {
        let decision_id = payload
            .get("decision_id")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unnamed-decision".to_string());

        let claim = payload
            .get("claim")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        let min_falsifiers = payload
            .get("min_falsifiers")
            .and_then(|v| v.as_i64())
            .unwrap_or(3)
            .max(1) as usize;

        let falsifiers = payload
            .get("falsifiers")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "Missing 'falsifiers' array".to_string())?;

        let mut valid_count: usize = 0;
        let mut invalid_reasons: Vec<JsonValue> = Vec::new();

        for (idx, item) in falsifiers.iter().enumerate() {
            if let Some(obj) = item.as_object() {
                let cond = obj
                    .get("condition")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                let mit = obj
                    .get("mitigation")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if is_vague(cond) || cond.len() < 8 {
                    invalid_reasons.push(JsonValue::Str(format!(
                        "falsifier[{idx}]: condition must be concrete (>=8 chars)"
                    )));
                    continue;
                }
                if is_vague(mit) || mit.len() < 8 {
                    invalid_reasons.push(JsonValue::Str(format!(
                        "falsifier[{idx}]: mitigation must be concrete (>=8 chars)"
                    )));
                    continue;
                }
                valid_count += 1;
            } else {
                invalid_reasons.push(JsonValue::Str(format!(
                    "falsifier[{idx}]: must be an object with 'condition' and 'mitigation'"
                )));
            }
        }

        if claim.is_empty() {
            invalid_reasons.push(JsonValue::Str("claim must be non-empty".to_string()));
        }

        let commit_allowed = valid_count >= min_falsifiers && !claim.is_empty();
        let status = if commit_allowed { "approved" } else { "blocked" };
        let missing_count = min_falsifiers.saturating_sub(valid_count);
        let score = round4((valid_count as f64 / min_falsifiers as f64).min(1.0));

        let mut res = BTreeMap::new();
        res.insert("decision_id".to_string(), JsonValue::Str(decision_id));
        res.insert("commit_allowed".to_string(), JsonValue::Bool(commit_allowed));
        res.insert("status".to_string(), JsonValue::Str(status.to_string()));
        res.insert("valid_falsifier_count".to_string(), JsonValue::Int(valid_count as i64));
        res.insert("required_count".to_string(), JsonValue::Int(min_falsifiers as i64));
        res.insert("missing_count".to_string(), JsonValue::Int(missing_count as i64));
        res.insert("invalid_reasons".to_string(), JsonValue::Array(invalid_reasons));
        res.insert("falsifiability_score".to_string(), JsonValue::Float(score));
        Ok(JsonValue::Object(res))
    }
}

pub mod kahneman_scanner {
    use std::collections::BTreeMap;

    use super::round4;
    use crate::json::JsonValue;

    const SUNK_COST_CUES: &[&str] = &[
        "already invested",
        "already spent",
        "too far to stop",
        "waste what we",
        "sunk cost",
        "come this far",
        "cannot abandon",
        "spent so much",
    ];

    const ANCHORING_CUES: &[&str] = &[
        "initial estimate",
        "first number",
        "originally quoted",
        "baseline of",
        "anchored on",
        "sticking with the original",
        "previous price",
    ];

    const PLANNING_FALLACY_CUES: &[&str] = &[
        "best case",
        "best-case",
        "assuming no delays",
        "everything goes smoothly",
        "zero blockers",
        "optimistic timeline",
        "easy two days",
        "should only take",
    ];

    const CONFIRMATION_BIAS_CUES: &[&str] = &[
        "proves we were right",
        "ignore the naysayers",
        "cherry-picked",
        "only supports",
        "dismissed the counter",
        "disregard contrary",
        "confirms our view",
        "no need to check alternatives",
    ];

    fn collect_cues(lower_text: &str, cues: &[&str]) -> Vec<String> {
        let mut found = Vec::new();
        for &cue in cues {
            if lower_text.contains(cue) {
                found.push(cue.to_string());
            }
        }
        found
    }

    pub fn handle_scan_kahneman_biases(payload: &BTreeMap<String, JsonValue>) -> Result<JsonValue, String> {
        let text = payload
            .get("text")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing 'text' string".to_string())?;
        let lower = text.to_lowercase();

        let estimates = payload.get("estimates").and_then(|v| v.as_object());

        let mut sunk_cues = collect_cues(&lower, SUNK_COST_CUES);
        let mut anchor_cues = collect_cues(&lower, ANCHORING_CUES);
        let mut planning_cues = collect_cues(&lower, PLANNING_FALLACY_CUES);
        let confirm_cues = collect_cues(&lower, CONFIRMATION_BIAS_CUES);

        if let Some(est) = estimates {
            if let Some(inv) = est.get("invested_so_far").and_then(|v| v.as_f64()) {
                if inv > 0.0 && (lower.contains("continue") || lower.contains("keep going") || lower.contains("not stop")) {
                    sunk_cues.push("numeric:invested_so_far>0".to_string());
                }
            }
            if let (Some(prior), Some(prop)) = (
                est.get("prior_anchor").and_then(|v| v.as_f64()),
                est.get("proposed_value").and_then(|v| v.as_f64()),
            ) {
                if prior > 0.0 && ((prop - prior).abs() / prior) <= 0.05 {
                    anchor_cues.push("numeric:proposed_within_5pct_of_anchor".to_string());
                }
            }
            if let (Some(est_h), Some(hist_h)) = (
                est.get("estimated_hours").and_then(|v| v.as_f64()),
                est.get("historical_avg_hours").and_then(|v| v.as_f64()),
            ) {
                if est_h > 0.0 && hist_h > 0.0 && est_h < 0.7 * hist_h {
                    planning_cues.push("numeric:estimated_below_70pct_historical".to_string());
                }
            }
        }

        let mut signals_map: BTreeMap<String, JsonValue> = BTreeMap::new();
        let mut detected: Vec<JsonValue> = Vec::new();

        let categories: [(&str, Vec<String>); 4] = [
            ("anchoring", anchor_cues),
            ("confirmation_bias", confirm_cues),
            ("planning_fallacy", planning_cues),
            ("sunk_cost", sunk_cues),
        ];

        for (name, cues) in categories {
            if !cues.is_empty() {
                detected.push(JsonValue::Str(name.to_string()));
            }
            let arr = cues.into_iter().map(JsonValue::Str).collect();
            signals_map.insert(name.to_string(), JsonValue::Array(arr));
        }

        let bias_count = detected.len();
        let risk_score = round4(bias_count as f64 / 4.0);
        let risk_level = match bias_count {
            0 => "low",
            1 => "moderate",
            2 => "high",
            _ => "critical",
        };

        let mut res = BTreeMap::new();
        res.insert("bias_count".to_string(), JsonValue::Int(bias_count as i64));
        res.insert("detected_biases".to_string(), JsonValue::Array(detected));
        res.insert("signals".to_string(), JsonValue::Object(signals_map));
        res.insert("risk_score".to_string(), JsonValue::Float(risk_score));
        res.insert("risk_level".to_string(), JsonValue::Str(risk_level.to_string()));
        Ok(JsonValue::Object(res))
    }
}

pub mod solomon_reframer {
    use std::collections::BTreeMap;

    use crate::json::JsonValue;

    fn is_word_char(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b == b'_' || b == b'\''
    }

    fn replace_word_tokens(text: &str, actor: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = String::with_capacity(text.len() + 32);
        let mut i = 0;

        while i < bytes.len() {
            if is_word_char(bytes[i]) {
                let start = i;
                while i < bytes.len() && is_word_char(bytes[i]) {
                    i += 1;
                }
                let word = &text[start..i];
                let replacement = match word {
                    "I'm" | "i'm" => Some(format!("{actor} is")),
                    "I've" | "i've" => Some(format!("{actor} has")),
                    "I'll" | "i'll" => Some(format!("{actor} will")),
                    "I'd" | "i'd" => Some(format!("{actor} would")),
                    "I" | "me" | "myself" => Some(actor.to_string()),
                    "my" | "My" | "mine" | "Mine" => Some(format!("{actor}'s")),
                    "we're" | "We're" => Some("the team is".to_string()),
                    "we've" | "We've" => Some("the team has".to_string()),
                    "we" | "We" | "us" => Some("the team".to_string()),
                    "our" | "Our" | "ours" | "Ours" => Some("the team's".to_string()),
                    _ => None,
                };
                match replacement {
                    Some(rep) => out.push_str(&rep),
                    None => out.push_str(word),
                }
            } else {
                let start = i;
                i += 1;
                while i < bytes.len() && !bytes[i].is_ascii() {
                    i += 1;
                }
                if let Ok(s) = std::str::from_utf8(&bytes[start..i]) {
                    out.push_str(s);
                }
            }
        }
        out
    }

    pub fn handle_reframe_solomon_distance(payload: &BTreeMap<String, JsonValue>) -> Result<JsonValue, String> {
        let statement = payload
            .get("statement")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing 'statement' string".to_string())?
            .trim()
            .to_string();

        let actor = payload
            .get("actor_name")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "the decision-maker".to_string());

        let decision_id = payload
            .get("decision_id")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "dec-001".to_string());

        let horizon = payload
            .get("outcome_horizon")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "6 months".to_string());

        let reframed = replace_word_tokens(&statement, &actor);
        let advisor_prompt = format!(
            "Viewing {actor}'s situation from an external advisor's perspective over a {horizon} horizon: {reframed} What would an impartial advisor recommend to {actor}?"
        );

        let mut journal_entry = BTreeMap::new();
        journal_entry.insert("decision_id".to_string(), JsonValue::Str(decision_id.clone()));
        journal_entry.insert("actor".to_string(), JsonValue::Str(actor.clone()));
        journal_entry.insert("original_statement".to_string(), JsonValue::Str(statement.clone()));
        journal_entry.insert("reframed_statement".to_string(), JsonValue::Str(reframed.clone()));
        journal_entry.insert("advisor_prompt".to_string(), JsonValue::Str(advisor_prompt.clone()));
        journal_entry.insert("outcome_horizon".to_string(), JsonValue::Str(horizon.clone()));

        let jsonl_line = JsonValue::Object(journal_entry.clone()).to_json_string();

        let mut res = BTreeMap::new();
        res.insert("decision_id".to_string(), JsonValue::Str(decision_id));
        res.insert("actor".to_string(), JsonValue::Str(actor));
        res.insert("original_statement".to_string(), JsonValue::Str(statement));
        res.insert("reframed_statement".to_string(), JsonValue::Str(reframed));
        res.insert("advisor_prompt".to_string(), JsonValue::Str(advisor_prompt));
        res.insert("outcome_horizon".to_string(), JsonValue::Str(horizon));
        res.insert("journal_entry".to_string(), JsonValue::Object(journal_entry));
        res.insert("jsonl_line".to_string(), JsonValue::Str(jsonl_line));
        Ok(JsonValue::Object(res))
    }
}

pub fn ok_response(result: JsonValue) -> JsonValue {
    let mut map = BTreeMap::new();
    map.insert("ok".to_string(), JsonValue::Bool(true));
    map.insert("result".to_string(), result);
    JsonValue::Object(map)
}

pub fn err_response(msg: &str) -> JsonValue {
    let mut map = BTreeMap::new();
    map.insert("ok".to_string(), JsonValue::Bool(false));
    map.insert("error".to_string(), JsonValue::Str(msg.to_string()));
    JsonValue::Object(map)
}

pub fn dispatch_request(req: &JsonValue) -> JsonValue {
    let Some(obj) = req.as_object() else {
        return err_response("Request must be a JSON object");
    };
    let Some(op) = obj.get("op").and_then(|v| v.as_str()) else {
        return err_response("Missing string field 'op'");
    };
    let empty = BTreeMap::new();
    let payload = obj
        .get("payload")
        .and_then(|v| v.as_object())
        .unwrap_or(&empty);

    match op {
        "ping" => {
            let mut res = BTreeMap::new();
            res.insert(
                "worker".to_string(),
                JsonValue::Str("decision-stack-worker".to_string()),
            );
            res.insert(
                "version".to_string(),
                JsonValue::Str(env!("CARGO_PKG_VERSION").to_string()),
            );
            res.insert("forbid_unsafe".to_string(), JsonValue::Bool(true));
            ok_response(JsonValue::Object(res))
        }
        "unwind_decision_trace" => match stack_unwinder::handle_unwind_decision_trace(payload) {
            Ok(val) => ok_response(val),
            Err(e) => err_response(&e),
        },
        "verify_popper_falsifiers" => match popper_gate::handle_verify_popper_falsifiers(payload) {
            Ok(val) => ok_response(val),
            Err(e) => err_response(&e),
        },
        "scan_kahneman_biases" => match kahneman_scanner::handle_scan_kahneman_biases(payload) {
            Ok(val) => ok_response(val),
            Err(e) => err_response(&e),
        },
        "reframe_solomon_distance" => {
            match solomon_reframer::handle_reframe_solomon_distance(payload) {
                Ok(val) => ok_response(val),
                Err(e) => err_response(&e),
            }
        }
        _ => err_response(&format!("Unknown op '{op}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unwind_decision_trace() {
        let req = json::parse_json(
            r#"{"op":"unwind_decision_trace","payload":{"frames":[{"frame_id":"f1","decision":"Adopt cache","assumptions":["Redis latency < 2ms"],"depends_on":[]},{"frame_id":"f2","decision":"Remove DB replica","assumptions":["Cache handles 90% reads"],"depends_on":["f1"]}],"invalidated_assumptions":["Redis latency < 2ms"]}}"#,
        )
        .unwrap();
        let resp = dispatch_request(&req);
        let res = resp.as_object().unwrap().get("result").unwrap().as_object().unwrap();
        assert_eq!(res.get("unwound_count").and_then(|v| v.as_i64()), Some(2));
        assert_eq!(res.get("root_cause_frame_id").and_then(|v| v.as_str()), Some("f1"));
    }

    #[test]
    fn test_verify_popper_falsifiers() {
        let req = json::parse_json(
            r#"{"op":"verify_popper_falsifiers","payload":{"decision_id":"d1","claim":"Migrate queue to NATS","falsifiers":[{"condition":"P99 latency exceeds 50ms","mitigation":"Rollback to RabbitMQ within 5m"},{"condition":"Message loss > 0.01%","mitigation":"Enable dual-write shadow mode"}]}}"#,
        )
        .unwrap();
        let resp = dispatch_request(&req);
        let res = resp.as_object().unwrap().get("result").unwrap().as_object().unwrap();
        assert_eq!(res.get("commit_allowed").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(res.get("missing_count").and_then(|v| v.as_i64()), Some(1));
    }

    #[test]
    fn test_scan_kahneman_biases() {
        let req = json::parse_json(
            r#"{"op":"scan_kahneman_biases","payload":{"text":"We already invested 6 months and should stick with the initial estimate assuming no delays."}}"#,
        )
        .unwrap();
        let resp = dispatch_request(&req);
        let res = resp.as_object().unwrap().get("result").unwrap().as_object().unwrap();
        assert_eq!(res.get("bias_count").and_then(|v| v.as_i64()), Some(3));
        assert_eq!(res.get("risk_level").and_then(|v| v.as_str()), Some("critical"));
    }

    #[test]
    fn test_reframe_solomon_distance() {
        let req = json::parse_json(
            r#"{"op":"reframe_solomon_distance","payload":{"statement":"I think my plan will work if we move fast.","actor_name":"Alice"}}"#,
        )
        .unwrap();
        let resp = dispatch_request(&req);
        let res = resp.as_object().unwrap().get("result").unwrap().as_object().unwrap();
        let reframed = res.get("reframed_statement").and_then(|v| v.as_str()).unwrap();
        assert!(reframed.contains("Alice"));
        assert!(reframed.contains("the team"));
    }
}
