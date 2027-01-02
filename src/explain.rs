//! Typed explanation copy, its shared copy lint, and optional Maud renderers.

use std::sync::OnceLock;

#[path = "explain_lint.rs"]
mod explain_lint;
#[cfg(feature = "markup")]
use explain_lint::join_parts;
pub use explain_lint::{lint_parts, Kind, Part, Violation};

#[derive(Clone, Copy, Debug)]
pub enum Second<'a> {
    Does(&'a str),
    Put(&'a str),
    Limit(&'a str),
}

#[cfg(feature = "markup")]
impl<'a> Second<'a> {
    fn part(self) -> Part {
        match self {
            Self::Does(_) => Part::Does,
            Self::Put(_) => Part::Put,
            Self::Limit(_) => Part::Limit,
        }
    }

    fn text(self) -> &'a str {
        match self {
            Self::Does(text) | Self::Put(text) | Self::Limit(text) => text,
        }
    }
}

/// A checked id used for the explanation disclosure panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplainId(String);

impl ExplainId {
    pub fn new(id: impl Into<String>) -> Result<Self, String> {
        let id = id.into();
        let valid = !id.is_empty()
            && id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        if !valid {
            return Err("explain id must use lowercase letters, digits, and hyphens".into());
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug)]
pub struct Pointer<'a> {
    pub id: ExplainId,
    pub page: &'a str,
    pub about: &'a str,
    pub url: Option<&'a str>,
}

/// A disclosure panel is interactive and must never be placed inside a label.
#[cfg(feature = "markup")]
#[derive(Clone, Debug)]
pub struct Dot {
    label: String,
    parts: Vec<(Part, String)>,
    pointer: Option<OwnedPointer>,
    align_end: bool,
}

#[cfg(feature = "markup")]
#[derive(Clone, Debug)]
struct OwnedPointer {
    id: ExplainId,
    page: String,
    about: String,
    url: Option<String>,
}

#[cfg(feature = "markup")]
impl Dot {
    /// Builds a dot from runtime copy. On rendering, invalid copy emits empty
    /// `html! {}` and reports a bounded finding to stderr or [`set_sink`].
    /// Prefer [`crate::explain_dot!`] for literal copy.
    pub fn new(label: impl Into<String>, what: impl Into<String>, second: Second<'_>) -> Self {
        Self {
            label: label.into(),
            parts: vec![
                (Part::What, what.into()),
                (second.part(), second.text().to_owned()),
            ],
            pointer: None,
            align_end: false,
        }
    }

    /// Align the hint or disclosure panel to the end of its trigger.
    pub fn align_end(mut self) -> Self {
        self.align_end = true;
        self
    }

    pub fn and(mut self, second: Second<'_>) -> Self {
        self.parts
            .push((second.part(), second.text().to_owned()));
        self
    }

    pub fn pointer(mut self, pointer: Pointer<'_>) -> Self {
        self.pointer = Some(OwnedPointer {
            id: pointer.id,
            page: pointer.page.to_owned(),
            about: pointer.about.to_owned(),
            url: pointer.url.map(str::to_owned),
        });
        self
    }

    fn lint(&self) -> Result<(), Violation> {
        let mut parts = self
            .parts
            .iter()
            .map(|(part, text)| (*part, text.as_str()))
            .collect::<Vec<_>>();
        if let Some(pointer) = &self.pointer {
            parts.push((Part::About, pointer.about.as_str()));
        }
        lint_parts(Kind::Dot, Some(&self.label), &parts)
    }

    fn hint(&self) -> String {
        join_parts(
            &self
                .parts
                .iter()
                .map(|(part, text)| (*part, text.as_str()))
                .collect::<Vec<_>>(),
        )
    }
}

/// Checked explanation for one named part of a view.
#[cfg(feature = "markup")]
#[derive(Clone, Debug)]
pub struct Card {
    pub(crate) part: String,
    pub(crate) title: String,
    parts: Vec<(Part, String)>,
    pointer: Option<OwnedPointer>,
    hidden: bool,
}

#[cfg(feature = "markup")]
impl Card {
    /// Builds a card from runtime copy. On rendering, invalid copy emits empty
    /// `html! {}` and reports a bounded finding to stderr or [`set_sink`].
    /// Prefer [`crate::explain_card!`] for literal copy.
    pub fn new(part: impl Into<String>, title: impl Into<String>, what: impl Into<String>, second: Second<'_>) -> Self {
        Self { part: part.into(), title: title.into(), parts: vec![(Part::What, what.into()), (second.part(), second.text().to_owned())], pointer: None, hidden: false }
    }

    /// Sets whether the card starts hidden. Cards are visible by default.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn and(mut self, second: Second<'_>) -> Self {
        self.parts.push((second.part(), second.text().to_owned()));
        self
    }

    pub fn pointer(mut self, pointer: Pointer<'_>) -> Self {
        self.pointer = Some(OwnedPointer { id: pointer.id, page: pointer.page.to_owned(), about: pointer.about.to_owned(), url: pointer.url.map(str::to_owned) });
        self
    }

    pub(crate) fn has_pointer(&self) -> bool { self.pointer.is_some() }

    pub(crate) fn render_numbered(&self, number: usize) -> Markup {
        let mut parts = self.parts.iter().map(|(part, text)| (*part, text.as_str())).collect::<Vec<_>>();
        if let Some(pointer) = &self.pointer { parts.push((Part::About, pointer.about.as_str())); }
        if let Err(violation) = lint_parts(Kind::Card, Some(&self.title), &parts) {
            report(&violation);
            return html! {};
        }
        if self.part.trim().is_empty() {
            report(&Violation::new(Kind::Card, Part::What, "empty", "part"));
            return html! {};
        }
        let content = self.parts.iter().map(|(part, text)| (*part, text.as_str())).collect::<Vec<_>>();
        let words = join_parts(&content);
        let link = self.pointer.as_ref().and_then(|pointer| {
            if !valid_page(&pointer.page) {
                report(&Violation::new(Kind::Card, Part::About, "page", "relative-markdown-path"));
                return None;
            }
            let Some(url) = pointer.url.as_deref() else {
                report(&Violation::new(Kind::Card, Part::About, "pointer-unplaced", pointer.page.clone()));
                return None;
            };
            let label = format!("See more here: {} (opens in a new tab)", pointer.about);
            Some(html! { a data-explain-pointer href=(url) target="_blank" rel="noopener noreferrer" aria-label=(label) { "See more here" } })
        });
        html! {
            li data-explain-card=(self.part) hidden?[self.hidden] {
                span class="explain-card__number" aria-hidden="true" { (number) }
                strong { (&self.title) }
                p { (words) }
                @if let Some(link) = link { (link) }
            }
        }
    }
}

#[cfg(feature = "markup")]
pub(crate) fn report_card_set(rule: &str) {
    report(&Violation::new(Kind::Card, Part::About, rule, "set"));
}

#[cfg(feature = "markup")]
#[derive(Clone, Debug)]
pub struct Line {
    label: String,
    parts: Vec<(Part, String)>,
}

#[cfg(feature = "markup")]
impl Line {
    /// Builds a line from runtime copy. On rendering, invalid copy emits empty
    /// `html! {}` and reports a bounded finding to stderr or [`set_sink`].
    /// Prefer [`crate::explain_line!`] for literal copy.
    pub fn new(label: impl Into<String>, what: impl Into<String>, second: Second<'_>) -> Self {
        Self {
            label: label.into(),
            parts: vec![
                (Part::What, what.into()),
                (second.part(), second.text().to_owned()),
            ],
        }
    }

    fn lint(&self) -> Result<(), Violation> {
        let parts = self
            .parts
            .iter()
            .map(|(part, text)| (*part, text.as_str()))
            .collect::<Vec<_>>();
        lint_parts(Kind::Line, Some(&self.label), &parts)
    }

    fn text(&self) -> String {
        join_parts(
            &self
                .parts
                .iter()
                .map(|(part, text)| (*part, text.as_str()))
                .collect::<Vec<_>>(),
        )
    }
}

#[cfg(feature = "markup")]
#[derive(Clone, Debug)]
pub struct Refusal {
    parts: Vec<(Part, String)>,
}

#[cfg(feature = "markup")]
impl Refusal {
    /// Builds a refusal from runtime copy. On rendering, invalid copy emits empty
    /// `html! {}` and reports a bounded finding to stderr or [`set_sink`].
    /// Prefer [`crate::explain_refusal!`] for literal copy.
    pub fn new(what: impl Into<String>, next: impl Into<String>) -> Self {
        Self {
            parts: vec![(Part::What, what.into()), (Part::Next, next.into())],
        }
    }

    pub fn because(mut self, why: impl Into<String>) -> Self {
        let next_at = self
            .parts
            .iter()
            .position(|(part, _)| *part == Part::Next)
            .unwrap_or(self.parts.len());
        self.parts.insert(next_at, (Part::Why, why.into()));
        self
    }

    fn lint(&self) -> Result<(), Violation> {
        let parts = self
            .parts
            .iter()
            .map(|(part, text)| (*part, text.as_str()))
            .collect::<Vec<_>>();
        lint_parts(Kind::Refusal, None, &parts)
    }

    fn text(&self) -> String {
        join_parts(
            &self
                .parts
                .iter()
                .map(|(part, text)| (*part, text.as_str()))
                .collect::<Vec<_>>(),
        )
    }
}

#[cfg(feature = "markup")]
#[derive(Clone, Debug)]
pub struct Empty {
    parts: Vec<(Part, String)>,
}

#[cfg(feature = "markup")]
impl Empty {
    /// Builds an empty-state explanation from runtime copy. On rendering, invalid
    /// copy emits empty `html! {}` and reports a bounded finding to stderr or
    /// [`set_sink`]. Prefer [`crate::explain_empty!`] for literal copy.
    pub fn new(what: impl Into<String>, how: impl Into<String>) -> Self {
        Self {
            parts: vec![(Part::What, what.into()), (Part::How, how.into())],
        }
    }

    fn lint(&self) -> Result<(), Violation> {
        let parts = self
            .parts
            .iter()
            .map(|(part, text)| (*part, text.as_str()))
            .collect::<Vec<_>>();
        lint_parts(Kind::Empty, None, &parts)
    }

    fn text(&self) -> String {
        join_parts(
            &self
                .parts
                .iter()
                .map(|(part, text)| (*part, text.as_str()))
                .collect::<Vec<_>>(),
        )
    }
}

/// Check one copy part with the same rules used by the builders.
pub fn lint_text(kind: Kind, part: Part, text: &str) -> Result<(), Violation> {
    lint_parts(kind, None, &[(part, text)])
}

/// Check authored prose against the word rules without explainer length or punctuation limits.
pub fn lint_prose(part: Part, text: &str) -> Result<(), Violation> {
    explain_lint::lint_words(Kind::Line, &[(part, text)], false)
}

#[cfg(feature = "markup")]
pub(crate) fn check_prose(part: Part, text: &str) -> bool {
    if let Err(violation) = lint_prose(part, text) {
        report(&violation);
        return false;
    }
    true
}

/// Check a title and body using the configured tile limits.
pub fn lint_tile(title: &str, body: &str) -> Result<(), Violation> {
    lint_parts(
        Kind::Tile,
        None,
        &[(Part::Title, title), (Part::Body, body)],
    )
}

#[cfg(feature = "markup")]
fn valid_page(page: &str) -> bool {
    page.ends_with(".md")
        && page.split('/').all(|segment| {
            !segment.is_empty() && segment != "." && segment != ".."
                && segment.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        })
}

pub type ViolationSink = fn(&Violation);

static SINK: OnceLock<ViolationSink> = OnceLock::new();

/// Install the process-wide violation sink. It can be installed only once.
pub fn set_sink(sink: ViolationSink) -> Result<(), ViolationSink> {
    SINK.set(sink)
}

#[cfg(feature = "markup")]
fn report(violation: &Violation) {
    let sink = SINK.get().copied().unwrap_or(default_sink);
    sink(violation);
}

#[cfg(feature = "markup")]
fn default_sink(violation: &Violation) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "{violation}");
}

#[cfg(feature = "markup")]
use maud::{html, Markup, Render};

#[cfg(feature = "markup")]
fn plain_dot(label: &str, hint: &str, align_end: bool) -> Markup {
    let aria_label = format!("About {label}");
    html! {
        button type="button" data-explain-dot data-explain-hint-align=[align_end.then_some("end")] data-explain-hint=(hint)
            aria-label=(aria_label) aria-expanded="false" { "ⓘ" }
    }
}

#[cfg(feature = "markup")]
impl Render for Dot {
    fn render(&self) -> Markup {
        if let Err(violation) = self.lint() {
            report(&violation);
            return html! {};
        }
        let hint = self.hint();
        let Some(pointer) = &self.pointer else {
            return plain_dot(&self.label, &hint, self.align_end);
        };
        if !valid_page(&pointer.page) {
            report(&Violation::new(
                Kind::Dot,
                Part::About,
                "page",
                "relative-markdown-path",
            ));
            return html! {};
        }
        let Some(url) = pointer.url.as_deref() else {
            report(&Violation::new(
                Kind::Dot,
                Part::About,
                "pointer-unplaced",
                pointer.page.clone(),
            ));
            return plain_dot(&self.label, &hint, self.align_end);
        };

        let panel_id = format!("explain-{}", pointer.id.as_str());
        let opener_label = format!("About {}", self.label);
        let link_label = format!("See more here: {} (opens in a new tab)", pointer.about);
        html! {
            span data-explain-disclosure data-explain-align=[self.align_end.then_some("end")] {
                button type="button" data-explain-dot data-explain-trigger
                    aria-label=(opener_label) aria-expanded="false" aria-controls=(panel_id) {
                    "ⓘ"
                }
                span id=(panel_id) data-explain-panel hidden {
                    span data-explain-words { (hint) }
                    a data-explain-pointer href=(url) target="_blank"
                        rel="noopener noreferrer" aria-label=(link_label) {
                        "See more here"
                    }
                }
            }
        }
    }
}

#[cfg(feature = "markup")]
impl Render for Line {
    fn render(&self) -> Markup {
        if let Err(violation) = self.lint() {
            report(&violation);
            return html! {};
        }
        let text = self.text();
        html! { p data-explain-line { (text) } }
    }
}

#[cfg(feature = "markup")]
impl Render for Refusal {
    fn render(&self) -> Markup {
        if let Err(violation) = self.lint() {
            report(&violation);
            return html! {};
        }
        let text = self.text();
        html! { p data-explain-refusal { (text) } }
    }
}

#[cfg(feature = "markup")]
impl Render for Empty {
    fn render(&self) -> Markup {
        if let Err(violation) = self.lint() {
            report(&violation);
            return html! {};
        }
        let text = self.text();
        html! { p data-explain-empty { (text) } }
    }
}
