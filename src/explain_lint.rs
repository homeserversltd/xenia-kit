//! Copy rules shared by the runtime and literal proc macros.

use serde_json::Value;
use std::fmt;
use std::sync::OnceLock;

const WORDS_JSON: &str = include_str!("../style/explain-words.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dot,
    Card,
    Line,
    Tile,
    Refusal,
    Empty,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Dot => "dot",
            Self::Card => "card",
            Self::Line => "line",
            Self::Tile => "tile",
            Self::Refusal => "refusal",
            Self::Empty => "empty",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    What,
    Does,
    Put,
    Limit,
    Why,
    Next,
    How,
    Title,
    Body,
    About,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Self::What => "what",
            Self::Does => "does",
            Self::Put => "put",
            Self::Limit => "limit",
            Self::Why => "why",
            Self::Next => "next",
            Self::How => "how",
            Self::Title => "title",
            Self::Body => "body",
            Self::About => "about",
        }
    }
}

/// A bounded lint finding. `entry` is a rule entry, never the full supplied copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub kind: Kind,
    pub part: Part,
    pub rule: String,
    pub entry: String,
}

impl Violation {
    pub(super) fn new(kind: Kind, part: Part, rule: impl Into<String>, entry: impl Into<String>) -> Self {
        Self {
            kind,
            part,
            rule: rule.into(),
            entry: entry.into(),
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "explain {}/{}: {} ({})",
            self.kind.name(),
            self.part.name(),
            self.rule,
            self.entry
        )
    }
}

/// Shared lint entry point for the runtime builders and the proc-macro gate.
#[doc(hidden)]
pub fn lint_parts(
    kind: Kind,
    label: Option<&str>,
    parts: &[(Part, &str)],
) -> Result<(), Violation> {
    let config = words();

    lint_words(kind, parts, true)?;

    if let Some((part, _)) = parts.iter().find(|(_, text)| text.trim().is_empty()) {
        return Err(Violation::new(kind, *part, "unterminated", "empty"));
    }
    if label.is_some_and(|label| label.trim().is_empty()) {
        return Err(Violation::new(kind, Part::What, "empty", "label"));
    }

    // About and tile titles are labels, not explanatory sentences.
    let content = content_parts(kind, parts);
    for (part, text) in &content {
        if !is_terminated(text) {
            return Err(Violation::new(kind, *part, "unterminated", "terminal-punctuation"));
        }
    }

    if kind == Kind::Tile {
        for (part, text) in parts {
            let maximum = if *part == Part::Title {
                Some(config.limits.tile_title_characters)
            } else if *part == Part::Body {
                Some(config.limits.tile_body_characters)
            } else if *part == Part::About {
                Some(config.limits.about_characters)
            } else {
                None
            };
            if let Some(maximum) = maximum {
                if text.chars().count() > maximum {
                    return Err(Violation::new(
                        kind,
                        *part,
                        "too-long",
                        maximum.to_string(),
                    ));
                }
            }
        }
    } else {
        let limit = config.limits.for_kind(kind);
        let total = joined_character_count(&content);
        if total > limit.characters {
            let part = first_part_over_character_limit(&content, limit.characters);
            return Err(Violation::new(
                kind,
                part,
                "too-long",
                limit.characters.to_string(),
            ));
        }
        for (part, text) in parts.iter().filter(|(part, _)| *part == Part::About) {
            if text.chars().count() > config.limits.about_characters {
                return Err(Violation::new(
                    kind,
                    *part,
                    "too-long",
                    config.limits.about_characters.to_string(),
                ));
            }
        }
    }

    let sentences = sentence_count(&join_parts(&content));
    let maximum_sentences = if kind == Kind::Tile {
        config.limits.tile_body_sentences
    } else {
        config.limits.for_kind(kind).sentences
    };
    if sentences > maximum_sentences {
        let part = part_at_sentence_limit(&content, maximum_sentences);
        return Err(Violation::new(
            kind,
            part,
            "too-many-sentences",
            maximum_sentences.to_string(),
        ));
    }

    if let (Some(label), Some((_, what))) = (
        label,
        parts.iter().find(|(part, _)| *part == Part::What),
    ) {
        if echoes_label(what, label, &config.stopwords) {
            return Err(Violation::new(
                kind,
                Part::What,
                "echo",
                "label-overlap",
            ));
        }
    }

    Ok(())
}

#[derive(Clone, Debug)]
struct TextLimit {
    characters: usize,
    sentences: usize,
}

#[derive(Clone, Debug)]
struct Limits {
    dot: TextLimit,
    card: TextLimit,
    line: TextLimit,
    refusal: TextLimit,
    empty: TextLimit,
    tile_title_characters: usize,
    tile_body_characters: usize,
    tile_body_sentences: usize,
    about_characters: usize,
}

impl Limits {
    fn for_kind(&self, kind: Kind) -> &TextLimit {
        match kind {
            Kind::Dot => &self.dot,
            Kind::Card => &self.card,
            Kind::Line => &self.line,
            Kind::Refusal => &self.refusal,
            Kind::Empty => &self.empty,
            Kind::Tile => &self.empty,
        }
    }
}

#[derive(Clone, Debug)]
struct Rule {
    name: String,
    reads: String,
    entries: Vec<String>,
    file_suffixes: Vec<String>,
    directory_prefixes: Vec<String>,
    minimum_segments: Option<usize>,
    signal_endings: Vec<String>,
}

#[derive(Clone, Debug)]
struct ExplainWords {
    limits: Limits,
    stopwords: Vec<String>,
    rules: Vec<Rule>,
}

static WORDS: OnceLock<ExplainWords> = OnceLock::new();

fn words() -> &'static ExplainWords {
    WORDS.get_or_init(|| {
        let data: Value = serde_json::from_str(WORDS_JSON)
            .expect("xenia-kit explain words must be valid JSON");
        assert_eq!(string_at(&data, &["schema"]), "xenia-kit.explain-words.v1");
        let limits = &data["limits"];
        let tile = &limits["tile"];
        let about = &limits["about"];
        let rules = data["rules"]
            .as_array()
            .expect("explain rules must be an array")
            .iter()
            .map(|rule| Rule {
                name: string_at(rule, &["rule"]),
                reads: string_at(rule, &["reads"]),
                entries: strings_at(rule, "entries"),
                file_suffixes: strings_at(rule, "file_suffixes"),
                directory_prefixes: strings_at(rule, "directory_prefixes"),
                minimum_segments: rule
                    .get("minimum_segments")
                    .and_then(Value::as_u64)
                    .map(|n| n as usize),
                signal_endings: strings_at(rule, "signal_endings"),
            })
            .collect();
        ExplainWords {
            limits: Limits {
                dot: text_limit(&limits["dot"]),
                card: text_limit(&limits["card"]),
                line: text_limit(&limits["line"]),
                refusal: text_limit(&limits["refusal"]),
                empty: text_limit(&limits["empty"]),
                tile_title_characters: usize_at(tile, "title_characters"),
                tile_body_characters: usize_at(tile, "body_characters"),
                tile_body_sentences: usize_at(tile, "body_sentences"),
                about_characters: usize_at(about, "characters"),
            },
            stopwords: strings_at(&data, "stopwords"),
            rules,
        }
    })
}

fn string_at(value: &Value, path: &[&str]) -> String {
    let mut current = value;
    for key in path {
        current = current
            .get(*key)
            .unwrap_or_else(|| panic!("missing explain-word field: {key}"));
    }
    current
        .as_str()
        .expect("explain-word field must be a string")
        .to_owned()
}

fn usize_at(value: &Value, key: &str) -> usize {
    value
        .get(key)
        .and_then(Value::as_u64)
        .expect("explain-word limit must be a non-negative integer") as usize
}

fn strings_at(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    item.as_str()
                        .expect("explain-word list item must be a string")
                        .to_owned()
                })
                .collect()
        })
        .unwrap_or_default()
}

fn text_limit(value: &Value) -> TextLimit {
    TextLimit {
        sentences: usize_at(value, "sentences"),
        characters: usize_at(value, "characters"),
    }
}

fn rule_match(rule: &Rule, text: &str) -> Option<String> {
    match rule.name.as_str() {
        "path" => {
            for token in text.split_whitespace() {
                let token = token.trim_matches(|ch: char| matches!(ch, ',' | ';' | ':' | '!' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'' | '.'));
                for suffix in &rule.file_suffixes {
                    if token.ends_with(suffix) { return Some(suffix.clone()); }
                }
                for prefix in &rule.directory_prefixes {
                    if token.starts_with(prefix) { return Some(prefix.clone()); }
                }
            }
            None
        }
        "slug" => slug_match(rule, text),
        _ if rule.reads == "normalized" => {
            let normalized = normalize(text);
            let surrounded = format!(" {normalized} ");
            rule.entries.iter().find_map(|entry| {
                let entry = normalize(entry);
                (!entry.is_empty() && surrounded.contains(&format!(" {entry} ")))
                    .then_some(entry)
            })
        }
        _ => rule
            .entries
            .iter()
            .find(|entry| text.contains(entry.as_str()))
            .cloned(),
    }
}

fn slug_match(rule: &Rule, text: &str) -> Option<String> {
    let minimum = rule.minimum_segments.unwrap_or(usize::MAX);
    for token in text.split(|ch: char| {
        !(ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    }) {
        if token.is_empty()
            || !token
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            continue;
        }
        let segments = token.split('-').collect::<Vec<_>>();
        if segments.len() < minimum || segments.iter().any(|segment| segment.is_empty()) {
            continue;
        }
        for ending in &rule.signal_endings {
            if token.ends_with(&format!("-{ending}")) {
                return Some(ending.clone());
            }
        }
    }
    None
}

fn normalize(text: &str) -> String {
    let mut normalized = String::new();
    for ch in text.chars() {
        let apostrophe = ch == '’';
        for lower in if apostrophe { '\''.to_lowercase() } else { ch.to_lowercase() } {
            if lower.is_alphanumeric() || lower == '\'' {
                normalized.push(lower);
            } else if !normalized.is_empty() && !normalized.ends_with(' ') {
                normalized.push(' ');
            }
        }
    }
    normalized.trim().to_owned()
}

fn content_parts<'a>(kind: Kind, parts: &'a [(Part, &'a str)]) -> Vec<(Part, &'a str)> {
    parts
        .iter()
        .filter_map(|(part, text)| {
            let excluded = *part == Part::About || (kind == Kind::Tile && *part == Part::Title);
            (!excluded).then_some((*part, *text))
        })
        .collect()
}

pub(super) fn join_parts(parts: &[(Part, &str)]) -> String {
    parts
        .iter()
        .map(|(_, text)| *text)
        .collect::<Vec<_>>()
        .join(" ")
}

fn joined_character_count(parts: &[(Part, &str)]) -> usize {
    parts.iter().map(|(_, text)| text.chars().count()).sum::<usize>()
        + parts.len().saturating_sub(1)
}

fn first_part_over_character_limit(parts: &[(Part, &str)], maximum: usize) -> Part {
    let mut count = 0usize;
    for (index, (part, text)) in parts.iter().enumerate() {
        if index > 0 {
            count += 1;
        }
        count += text.chars().count();
        if count > maximum {
            return *part;
        }
    }
    parts.last().map(|(part, _)| *part).unwrap_or(Part::Body)
}

fn part_at_sentence_limit(parts: &[(Part, &str)], maximum: usize) -> Part {
    let mut prefix = Vec::new();
    for (part, text) in parts {
        prefix.push((*part, *text));
        if sentence_count(&join_parts(&prefix)) > maximum {
            return *part;
        }
    }
    parts.last().map(|(part, _)| *part).unwrap_or(Part::Body)
}

fn is_terminated(text: &str) -> bool {
    let Some((_, terminal)) = text
        .char_indices()
        .rev()
        .find(|(_, ch)| !ch.is_whitespace())
    else {
        return false;
    };
    match terminal {
        '?' | '…' => true,
        '.' => true,
        _ => false,
    }
}

fn sentence_count(text: &str) -> usize {
    let chars = text.char_indices().collect::<Vec<_>>();
    let mut count = 0;
    for (position, (byte_index, ch)) in chars.iter().enumerate() {
        if !matches!(ch, '.' | '?' | '…') {
            continue;
        }
        if chars
            .get(position + 1)
            .is_some_and(|(_, next)| *next != ' ')
        {
            continue;
        }
        if *ch == '.' && (is_decimal_period(&chars, position) || is_abbreviation_period(text, *byte_index)) {
            continue;
        }
        count += 1;
    }
    count
}

fn is_decimal_period(chars: &[(usize, char)], position: usize) -> bool {
    matches!(
        (position.checked_sub(1).and_then(|i| chars.get(i)), chars.get(position + 1)),
        (Some((_, before)), Some((_, after))) if before.is_numeric() && after.is_numeric()
    )
}

fn is_abbreviation_period(text: &str, byte_index: usize) -> bool {
    let before = text[..byte_index].to_ascii_lowercase();
    ["e.g", "i.e"].iter().any(|abbreviation| {
        before.strip_suffix(abbreviation).is_some_and(|prefix| {
            prefix
                .chars()
                .next_back()
                .is_none_or(|ch| !ch.is_alphanumeric())
        })
    })
}

fn echoes_label(what: &str, label: &str, stopwords: &[String]) -> bool {
    let stopwords = stopwords
        .iter()
        .map(|word| normalize(word))
        .collect::<Vec<_>>();
    let substantive = |text: &str| {
        normalize(text)
            .split_whitespace()
            .filter(|word| !stopwords.iter().any(|stopword| stopword == word))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let what_words = substantive(what);
    let label_words = substantive(label);
    !what_words.is_empty()
        && what_words
            .iter()
            .all(|word| label_words.iter().any(|label_word| label_word == word))
}

pub(super) fn lint_words(kind: Kind, parts: &[(Part, &str)], explainer: bool) -> Result<(), Violation> {
    // Rule-file order is global across all parts.
    for rule in &words().rules {
        for (part, text) in parts {
            if explainer && *part == Part::About
                && !matches!(rule.name.as_str(), "house" | "filler" | "cheer" | "careful" | "exclamation")
            {
                continue;
            }
            if let Some(entry) = rule_match(rule, text) {
                return Err(Violation::new(kind, *part, rule.name.clone(), entry));
            }
        }
    }
    Ok(())
}
