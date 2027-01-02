//! Base composites: stat and status tiles, switch rows, empty states and sub-tabs.
//!
//! Each composite is proven in the Test tab before any face wears it. The crown
//! library paints them (`_stat-tile.css`, `_status-tile.css`, `_switch.css`,
//! `_empty-state.css`, `_sub-tabs.css`); this module emits markup only, with no
//! inline style, so it also renders under a `style-src 'self'` policy. Data seats
//! let a face bind live values without writing the markup by hand.
use maud::{html, Markup, Render};
use std::borrow::Cow;

use crate::fragment::{seat, DataSeat};
use crate::ux::{
    renderer, Badge, Button, ButtonTone, DialogId, Icon, IconButton, Shape, Size, Tone as BadgeTone,
};

/// One radio option with a decorative icon and explanatory line.
#[derive(Clone, Default)]
pub struct ChoiceOption {
    pub value: String,
    pub icon: String,
    pub title: String,
    pub line: String,
    pub checked: bool,
    pub disabled: bool,
    pub trailing: Option<Markup>,
    /// Delegated attributes on this option's label.
    pub seats: Vec<DataSeat>,
    /// Delegated attributes on this option's radio input.
    pub input_seats: Vec<DataSeat>,
}

/// An in-flow explained choice list backed by native radio controls.
#[derive(Clone, Default)]
pub struct Choice {
    pub name: String,
    pub label: String,
    pub options: Vec<ChoiceOption>,
    pub inline: bool,
    pub seats: Vec<DataSeat>,
}

impl Render for Choice {
    fn render(&self) -> Markup {
        let selected = self.options.iter().position(|option| option.checked);
        let current = selected.and_then(|i| self.options.get(i)).or_else(|| self.options.first());
        let list = html! {
            div class="ui-choice__list" role="radiogroup" aria-label=(&self.label) {
                @for (index, option) in self.options.iter().enumerate() {
                    @let label = html! {
                        label class="ui-choice__option" {
                            (seat(html! {
                                input class="ui-choice__input" type="radio" name=(&self.name)
                                    value=(&option.value) checked[selected == Some(index)] disabled[option.disabled];
                            }, &option.input_seats))
                            @if !self.inline || !option.icon.is_empty() {
                                i class=(format!("ui-choice__icon fas {}", option.icon)) aria-hidden="true" {}
                            }
                            span class="ui-choice__title" { (&option.title) }
                            span class="ui-choice__line" { (&option.line) }
                        }
                    };
                    @if let Some(trailing) = &option.trailing {
                        (seat(html! { div class="ui-choice__row" {
                            (label)
                            div class="ui-choice__trailing" { (trailing) }
                        } }, &option.seats))
                    } @else {
                        (seat(label, &option.seats))
                    }
                }
            }
        };
        let root = if self.inline {
            html! { div class="ui-choice ui-choice--inline" { (list) } }
        } else {
            html! { details class="ui-choice" data-ui-choice {
                summary class="ui-choice__current" data-ui-choice-current {
                    @if let Some(option) = current {
                        i class=(format!("ui-choice__icon fas {}", option.icon)) aria-hidden="true" {}
                        span class="ui-choice__title" { (&option.title) }
                    }
                }
                (list)
            } }
        };
        seat(root, &self.seats)
    }
}

/// One native radio in a segmented choice.
#[derive(Clone, Default)]
pub struct SegmentedOption {
    pub value: String,
    pub word: String,
    pub checked: bool,
}

impl SegmentedOption {
    pub fn new(value: impl Into<String>, word: impl Into<String>) -> Self {
        Self { value: value.into(), word: word.into(), ..Self::default() }
    }
}

/// A single row of native radio choices.
#[derive(Clone, Default)]
pub struct Segmented {
    pub name: String,
    pub label: String,
    pub options: Vec<SegmentedOption>,
    pub busy: bool,
    pub seats: Vec<DataSeat>,
}

impl Segmented {
    pub fn new(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self { name: name.into(), label: label.into(), ..Self::default() }
    }
}

impl Render for Segmented {
    fn render(&self) -> Markup {
        let selected = self.options.iter().position(|option| option.checked);
        seat(html! {
            fieldset class="ui-segmented" aria-busy=[self.busy.then_some("true")] data-busy[self.busy] {
                legend class="ui-segmented__legend" { (&self.label) }
                @for (index, option) in self.options.iter().enumerate() {
                    label class="ui-segmented__option" {
                        input class="ui-segmented__input" type="radio" name=(&self.name) value=(&option.value) checked[selected == Some(index)];
                        span class="ui-segmented__word" { (&option.word) }
                    }
                }
            }
        }, &self.seats)
    }
}

/// A collapsible bubble whose body stays in the document flow.
#[derive(Clone, Default)]
pub struct CollapsibleBubble {
    pub title: String,
    pub line: String,
    pub open: bool,
    pub seats: Vec<DataSeat>,
    /// Delegated attributes on the native disclosure control, not the outer details.
    pub header_seats: Vec<DataSeat>,
    pub body: Markup,
}

impl Render for CollapsibleBubble {
    fn render(&self) -> Markup {
        seat(html! {
            details class="ui-collapsible ui-collapsible--bubble" open[self.open] {
                (seat(html! {
                    summary class="ui-collapsible__header" {
                        span class="ui-collapsible__title" { (&self.title) }
                        span class="ui-collapsible__line" { (&self.line) }
                        i class="ui-collapsible__icon fas fa-chevron-down" aria-hidden="true" {}
                    }
                }, &self.header_seats))
                div class="ui-collapsible__content" { (&self.body) }
            }
        }, &self.seats)
    }
}

/// Role tint for a top-level pane frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PaneTone {
    #[default]
    Accent,
    Success,
    Info,
    Warning,
    Error,
}

impl PaneTone {
    fn name(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// A role-tinted pane section with independent seats on its frame and body.
#[derive(Clone, Default)]
pub struct PaneFrame {
    pub tone: PaneTone,
    pub title: Option<String>,
    pub head_actions: Option<Markup>,
    pub body: Markup,
    pub seats: Vec<DataSeat>,
    pub body_seats: Vec<DataSeat>,
}

impl Render for PaneFrame {
    fn render(&self) -> Markup {
        let title = self.title.as_deref().filter(|title| !title.trim().is_empty());
        seat(html! {
            div class="ui-pane-frame" data-pane-tone=(self.tone.name()) {
                @if title.is_some() || self.head_actions.is_some() {
                    div class="ui-pane-frame__head" {
                        @if let Some(title) = title {
                            h5 class="ui-pane-frame__title" { (title) }
                        }
                        @if let Some(actions) = &self.head_actions {
                            (actions)
                        }
                    }
                }
                (seat(html! { div class="ui-pane-frame__body" { (&self.body) } }, &self.body_seats))
            }
        }, &self.seats)
    }
}

/// A holographic card for arbitrary content, with an optional outlined pill.
#[derive(Clone, Default)]
pub struct BubbleCard {
    pub title: String,
    pub title_id: Option<String>,
    pub badge: Option<String>,
    pub badge_tone: Option<BadgeTone>,
    pub badge_seats: Vec<DataSeat>,
    pub body: Markup,
    pub seats: Vec<DataSeat>,
}

renderer!(BubbleCard, s, {
    let title = (!s.title.trim().is_empty()).then_some(s.title.as_str());
    seat(html! {
        section class="ui-bubble-card" aria-labelledby=[title.and(s.title_id.as_deref())] {
            @if title.is_some() || s.badge.is_some() {
                header class="ui-bubble-card__head" {
                    @if let Some(title) = title {
                        strong class="ui-bubble-card__title" id=[s.title_id.as_deref()] { (title) }
                    }
                    @if let Some(text) = &s.badge {
                        (Badge {
                            text: text.clone(),
                            tone: s.badge_tone,
                            pill: true,
                            size: Some(Size::Small),
                            outline: true,
                            seats: s.badge_seats.clone(),
                            ..Badge::default()
                        })
                    }
                }
            }
            div class="ui-bubble-card__body" { (&s.body) }
        }
    }, &s.seats)
}, plain);

/// A compact row of controls with optional delegated attributes.
#[derive(Clone, Default)]
pub struct InlineControlRow {
    pub items: Markup,
    pub seats: Vec<DataSeat>,
}

renderer!(InlineControlRow, s, {
    seat(html! { div class="ui-inline-control-row" { (&s.items) } }, &s.seats)
}, plain);

/// The reading at or above which a tile takes the warning state, unless set.
pub const DEFAULT_THRESHOLD: u8 = 90;

/// Colour band for a raised stat tile's meter or, without a meter, its reading.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Band {
    Calm,
    Busy,
    Hot,
}

impl Band {
    /// Calm below 70%, busy from 70%, and hot from 90%.
    pub fn of_percent(p: f64) -> Band {
        if p >= 90.0 {
            Band::Hot
        } else if p >= 70.0 {
            Band::Busy
        } else {
            Band::Calm
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Busy => "busy",
            Self::Hot => "hot",
        }
    }
}

/// One reading: a label, a large tabular value, an optional 4px meter and detail.
///
/// A tile with a `percent` draws a native `meter` whose `high` mark is the
/// threshold. At or above it the `flag` word shows and a flat tile takes
/// the warning colour. Raised tiles colour the meter (or the reading when
/// there is no meter) by band instead. A tile without a `percent` draws no bar
/// unless its meter is seated, in which case it renders a valueless meter for
/// later binding.
#[derive(Clone, Default)]
pub struct StatTile {
    pub label: String,
    pub reading: String,
    pub percent: Option<u8>,
    pub threshold: Option<u8>,
    pub detail: Option<String>,
    /// The word shown beside the label in the warning state; "High" when empty.
    pub flag: Option<String>,
    pub seats: StatTileSeats,
    /// Opt in to the raised face and band colours.
    pub raised: bool,
    /// A decorative mark before the label, hidden from assistive technology.
    pub glyph: Option<String>,
    /// A unit beside the reading, outside its delegated data seat.
    pub unit: Option<String>,
    /// An explicit band for a raised tile, otherwise derived from its percent.
    pub band: Option<Band>,
    /// Hide the whole tile until its data is available.
    pub hidden: bool,
    /// Optional switch in the tile header; omit for read-only views.
    pub toggle: Option<StatTileToggle>,
    /// Optional semantic surface tone.
    pub tone: Option<ScaleTone>,
    /// Optional state word and dot in the header.
    pub status_mark: Option<StatusMark>,
}

/// A switch embedded in a stat tile's header.
#[derive(Clone, Default)]
pub struct StatTileToggle {
    pub aria_label: String,
    pub name: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub hidden: bool,
    pub seats: Vec<DataSeat>,
    pub wrapper_seats: Vec<DataSeat>,
}

/// Delegated data seats for a face that binds a tile's parts to live values.
#[derive(Clone, Default)]
pub struct StatTileSeats {
    pub tile: Vec<DataSeat>,
    pub reading: Vec<DataSeat>,
    pub unit: Vec<DataSeat>,
    pub meter: Vec<DataSeat>,
    pub detail: Vec<DataSeat>,
    pub status_mark: Vec<DataSeat>,
}

impl StatTile {
    pub fn new(label: impl Into<String>, reading: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            reading: reading.into(),
            ..Self::default()
        }
    }

    fn threshold(&self) -> u8 {
        self.threshold.unwrap_or(DEFAULT_THRESHOLD).min(100)
    }

    fn warning(&self) -> bool {
        self.percent.is_some_and(|v| v.min(100) >= self.threshold())
    }
}

impl Render for StatTile {
    fn render(&self) -> Markup {
        let threshold = self.threshold();
        let state = if self.warning() { "warning" } else { "normal" };
        let flag = self.flag.as_deref().unwrap_or("High");
        let (class, band) = if self.raised {
            let band = self
                .band
                .or_else(|| self.percent.map(|p| Band::of_percent(f64::from(p))));
            ("ui-stat-tile ui-stat-tile--raised", band.map(Band::as_str))
        } else {
            ("ui-stat-tile", None)
        };
        let class = if self.toggle.is_some() {
            format!("{class} ui-stat-tile--toggleable")
        } else {
            class.to_owned()
        };
        let reading = (!self.reading.trim().is_empty() || !self.seats.reading.is_empty()).then(|| seat(
            html! {span class="ui-stat-tile__reading" { (&self.reading) }},
            &self.seats.reading,
        ));
        let meter = if self.percent.is_some() || !self.seats.meter.is_empty() {
            Some(seat(
                html! {meter class="ui-stat-tile__meter" min="0" max="100" low=(threshold) high=(threshold) optimum="0" value=[self.percent.map(|v| v.min(100))] aria-label=[(!self.label.trim().is_empty()).then_some(self.label.as_str())] {}},
                &self.seats.meter,
            ))
        } else { None };
        let tile = html! {
            article class=(class) data-stat-tile data-state=(state) data-band=[band] data-tone=[self.tone.map(ScaleTone::as_str)] hidden[self.hidden] {
                @if !self.label.trim().is_empty() || self.glyph.is_some() || self.toggle.is_some() || self.status_mark.is_some() || self.warning() {
                  div class="ui-stat-tile__head" {
                    @if !self.label.trim().is_empty() || self.glyph.is_some() {
                        span class="ui-stat-tile__label" {
                            @if let Some(glyph) = &self.glyph {
                                span class="ui-stat-tile__glyph" aria-hidden="true" { (glyph) }
                                " "
                            }
                            (&self.label)
                        }
                    }
                    @if let Some(mark) = &self.status_mark {
                        (seat(mark.render(), &self.seats.status_mark))
                    }
                    span class="ui-stat-tile__flag" { (flag) }
                    @if let Some(toggle) = &self.toggle {
                        (seat(html! {
                            label class=(if toggle.disabled { "ui-stat-tile__toggle ui-stat-tile__toggle--disabled" } else { "ui-stat-tile__toggle" }) hidden[toggle.hidden] {
                                (seat(html! {
                                    input class="ui-switch__input" type="checkbox" role="switch" name=[toggle.name.as_deref()] aria-label=(&toggle.aria_label) checked[toggle.checked] disabled[toggle.disabled];
                                }, &toggle.seats))
                                span class="ui-switch__track" aria-hidden="true" {}
                            }
                        }, &toggle.wrapper_seats))
                    }
                  }
                }
                @if self.unit.is_some() || !self.seats.unit.is_empty() {
                    span class="ui-stat-tile__value" {
                        @if let Some(reading) = &reading { (reading) " " }
                        (seat(html! {span class="ui-stat-tile__unit" { (self.unit.as_deref().unwrap_or("")) }}, &self.seats.unit))
                    }
                } @else {
                    @if let Some(reading) = &reading { (reading) }
                }
                @if let Some(meter) = meter { (meter) }
                @if self.detail.is_some() || !self.seats.detail.is_empty() {
                    (seat(html! {span class="ui-stat-tile__detail" { (self.detail.as_deref().unwrap_or("")) }}, &self.seats.detail))
                }
            }
        };
        seat(tile, &self.seats.tile)
    }
}

/// A grid of stat tiles that fills the row and wraps at narrow widths.
#[derive(Clone, Default)]
pub struct StatTiles {
    pub label: String,
    pub tiles: Vec<StatTile>,
    /// Opt in to compact equal-width columns.
    pub row: bool,
}

impl Render for StatTiles {
    fn render(&self) -> Markup {
        html! {
            div class=(if self.row { "ui-stat-tiles ui-stat-tiles--row" } else { "ui-stat-tiles" }) role="group" aria-label=(&self.label) {
                @for tile in &self.tiles { (tile) }
            }
        }
    }
}

/// The state signalled by a status mark's decorative dot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkTone {
    Good,
    Moving,
    Stopped,
    Idle,
}

impl MarkTone {
    fn as_str(self) -> &'static str {
        match self {
            Self::Good => "good",
            Self::Moving => "moving",
            Self::Stopped => "stopped",
            Self::Idle => "idle",
        }
    }
}

/// A state word with a decorative dot that agrees with it.
#[derive(Clone)]
pub struct StatusMark {
    pub tone: MarkTone,
    /// The visible word that names the state. A blank word omits the mark.
    pub word: String,
}

impl StatusMark {
    pub fn new(tone: MarkTone, word: impl Into<String>) -> Self {
        Self {
            tone,
            word: word.into(),
        }
    }
}

impl Render for StatusMark {
    fn render(&self) -> Markup {
        if self.word.trim().is_empty() {
            return html! {};
        }
        html! {
            span class="ui-status-mark" data-tone=(self.tone.as_str()) {
                span class="ui-status-mark__dot" aria-hidden="true" {}
                span class="ui-status-mark__word" { (&self.word) }
            }
        }
    }
}

/// The live presentation state of one step.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StepState { Done, Active, #[default] Pending, Error }

impl StepState {
    pub fn as_str(self) -> &'static str {
        match self { Self::Done => "done", Self::Active => "active", Self::Pending => "pending", Self::Error => "error" }
    }
}

/// A stable step identity and its visible number and label.
#[derive(Clone, Debug)]
pub struct StepItem {
    pub id: &'static str,
    pub number: u8,
    pub label: String,
    pub state: StepState,
}

/// Optional delegated attribute on the ordered list (for example `data-steps`).
#[derive(Clone, Default)]
pub struct StepStripSeats { pub root: Option<DataSeat> }

/// Compact, live-updatable ordered progress.
#[derive(Clone, Default)]
pub struct StepStrip { pub items: Vec<StepItem>, pub seats: StepStripSeats }

impl Render for StepStrip {
    fn render(&self) -> Markup {
        seat(html! {
            ol class="ui-step-strip" role="list" {
                @for item in &self.items {
                    li class="ui-step-strip__item" data-step-id=(item.id) data-step-state=(item.state.as_str()) {
                        span class="ui-step-strip__num" { (item.number) }
                        span class="ui-step-strip__label" { (&item.label) }
                    }
                }
            }
        }, self.seats.root.as_slice())
    }
}

/// Delegated attributes on each independently hydratable part of a drive card.
#[derive(Clone, Default)]
pub struct DriveChipletSeats {
    pub root: Vec<DataSeat>, pub header: Vec<DataSeat>, pub title: Vec<DataSeat>,
    pub subtitle: Vec<DataSeat>, pub status: Vec<DataSeat>, pub meter: Vec<DataSeat>,
    pub usage_text: Vec<DataSeat>, pub meta: Vec<DataSeat>, pub actions: Vec<DataSeat>,
}

/// A native usage reading. Values are clamped to the finite, positive maximum.
#[derive(Clone, Default)]
pub struct DriveChipletUsage { pub value: f64, pub max: f64, pub text: String }

/// A bubbly drive card. The native face button and footer actions are siblings.
#[derive(Clone, Default)]
pub struct DriveChiplet {
    pub title: String,
    pub subtitle: Option<String>,
    pub status: Option<StatusMark>,
    pub usage: Option<DriveChipletUsage>,
    pub meta: Option<String>,
    pub actions: Option<Markup>,
    pub clickable: bool,
    pub seats: DriveChipletSeats,
}

impl DriveChiplet {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), ..Self::default() } }
}

impl Render for DriveChiplet {
    fn render(&self) -> Markup {
        let parts = html! {
            (seat(html! { span class="ui-drive-chiplet__head" {
                span class="ui-drive-chiplet__glyph" aria-hidden="true" { "▣" }
                span class="ui-drive-chiplet__identity" {
                    (seat(html! { span class="ui-drive-chiplet__title" { (&self.title) } }, &self.seats.title))
                    @if self.subtitle.is_some() || !self.seats.subtitle.is_empty() {
                        (seat(html! { span class="ui-drive-chiplet__subtitle" { (self.subtitle.as_deref().unwrap_or("")) } }, &self.seats.subtitle))
                    }
                }
                (seat(html! { span class="ui-drive-chiplet__status" { @if let Some(status) = &self.status { (status) } } }, &self.seats.status))
            } }, &self.seats.header))
            @if self.usage.is_some() || !self.seats.meter.is_empty() || !self.seats.usage_text.is_empty() {
                @let usage = self.usage.clone().unwrap_or_default();
                @let max = if usage.max.is_finite() && usage.max > 0.0 { usage.max } else { 1.0 };
                @let value = if usage.value.is_finite() { usage.value.clamp(0.0, max) } else { 0.0 };
                span class="ui-drive-chiplet__usage" {
                    @if self.usage.is_some() || !self.seats.meter.is_empty() {
                        (seat(html! { meter class="ui-drive-chiplet__meter" min="0" max=(max) value=(value) aria-label=(&self.title) {} }, &self.seats.meter))
                    }
                    @if self.usage.is_some() || !self.seats.usage_text.is_empty() {
                        (seat(html! { span class="ui-drive-chiplet__usage-text" { (&usage.text) } }, &self.seats.usage_text))
                    }
                }
            }
            @if self.meta.is_some() || !self.seats.meta.is_empty() {
                (seat(html! { span class="ui-drive-chiplet__meta" { (self.meta.as_deref().unwrap_or("")) } }, &self.seats.meta))
            }
        };
        seat(html! {
            article class="ui-drive-chiplet" data-clickable=(self.clickable.to_string()) {
                @if self.clickable {
                    button class="ui-drive-chiplet__face" type="button" { (parts) }
                } @else {
                    div class="ui-drive-chiplet__face" { (parts) }
                }
                @if self.actions.is_some() || !self.seats.actions.is_empty() {
                    (seat(html! { div class="ui-drive-chiplet__actions" { @if let Some(actions) = &self.actions { (actions) } } }, &self.seats.actions))
                }
            }
        }, &self.seats.root)
    }
}

/// Delegated attributes on the independently hydratable drive status parts.
#[derive(Clone, Default)]
pub struct DriveStatusSummarySeats {
    pub root: Vec<DataSeat>,
    pub identity: Vec<DataSeat>,
    pub status: Vec<DataSeat>,
    pub connection: Vec<DataSeat>,
    pub last_sync: Vec<DataSeat>,
    pub health: Vec<DataSeat>,
    pub space: Vec<DataSeat>,
    pub meter: Vec<DataSeat>,
    pub technical_details: Vec<DataSeat>,
}

/// A drive's customer-facing status and optional troubleshooting details.
#[derive(Clone, Default)]
pub struct DriveStatusSummary {
    pub identity: String,
    pub status: Option<StatusMark>,
    pub connection: String,
    pub last_sync: String,
    pub health: String,
    pub space: String,
    /// When usage is unknown a seated meter starts hidden until a face hydrates it.
    pub usage: Option<DriveChipletUsage>,
    pub technical_details: Option<Markup>,
    pub seats: DriveStatusSummarySeats,
}

impl Render for DriveStatusSummary {
    fn render(&self) -> Markup {
        let meter = if self.usage.is_some() || !self.seats.meter.is_empty() {
            let valid_usage = self.usage.as_ref().filter(|usage| {
                usage.max.is_finite() && usage.max > 0.0 && usage.value.is_finite()
            });
            let max = valid_usage.map(|usage| usage.max).unwrap_or(1.0);
            let value = valid_usage.map(|usage| usage.value.clamp(0.0, max));
            Some(seat(html! {
                meter class="ui-drive-status__meter" min="0" max=(max) value=[value] hidden[value.is_none()] aria-label="Space used" {}
            }, &self.seats.meter))
        } else { None };
        seat(html! {
            section class="ui-drive-status" {
                (seat(html! { p class="ui-drive-status__identity" { (&self.identity) } }, &self.seats.identity))
                (seat(html! { div class="ui-drive-status__status" { @if let Some(status) = &self.status { (status) } } }, &self.seats.status))
                dl class="ui-drive-status__facts" {
                    div class="ui-drive-status__fact" { dt { "Status" } (seat(html! { dd { (&self.connection) } }, &self.seats.connection)) }
                    div class="ui-drive-status__fact" { dt { "Last synced" } (seat(html! { dd { (&self.last_sync) } }, &self.seats.last_sync)) }
                    div class="ui-drive-status__fact" { dt { "Condition" } (seat(html! { dd { (&self.health) } }, &self.seats.health)) }
                    div class="ui-drive-status__fact" { dt { "Space" } (seat(html! { dd { (&self.space) } }, &self.seats.space)) }
                }
                @if let Some(meter) = meter { (meter) }
                @if self.technical_details.is_some() || !self.seats.technical_details.is_empty() {
                    (CollapsibleBubble {
                        title: "Technical details".into(),
                        open: false,
                        body: self.technical_details.clone().unwrap_or_else(|| html! {}),
                        seats: self.seats.technical_details.clone(),
                        ..CollapsibleBubble::default()
                    })
                }
            }
        }, &self.seats.root)
    }
}

/// The colour and accompanying word of a notification.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NoticeTone { Red, Amber, Blue, #[default] None }

impl NoticeTone {
    pub fn from_color(color: &str) -> Self {
        match color { "red" => Self::Red, "amber" => Self::Amber, "blue" => Self::Blue, _ => Self::None }
    }
    pub fn as_str(self) -> &'static str {
        match self { Self::Red => "red", Self::Amber => "amber", Self::Blue => "blue", Self::None => "none" }
    }
    pub fn word(self) -> Option<&'static str> {
        match self { Self::Red => Some("Alert"), Self::Amber => Some("Warning"), Self::Blue => Some("Info"), Self::None => None }
    }
}

/// Delegated seats on a notification tile and its parts.
#[derive(Clone, Default)]
pub struct NotificationTileSeats {
    pub tile: Vec<DataSeat>, pub tag: Vec<DataSeat>, pub mark: Vec<DataSeat>, pub word: Vec<DataSeat>,
    pub title: Vec<DataSeat>, pub body: Vec<DataSeat>, pub fields: Vec<DataSeat>, pub foot: Vec<DataSeat>,
    pub act: Vec<DataSeat>, pub hide: Vec<DataSeat>, pub feedback: Vec<DataSeat>,
}

/// One notification with an optional action and inputs.
#[derive(Clone, Default)]
pub struct NotificationTile {
    pub tag: String,
    pub tone: NoticeTone,
    pub title: String,
    pub body: Option<String>,
    pub fields: Option<Markup>,
    pub act: Option<String>,
    pub hidden: bool,
    pub seats: NotificationTileSeats,
}

impl NotificationTile {
    pub fn button_name(word: &str, title: &str, tag: &str) -> Option<String> {
        let word = word.trim();
        let title = title.trim();
        let tag = tag.trim();
        if word.is_empty() || (title.is_empty() && tag.is_empty()) {
            return None;
        }
        let context = [title, tag].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ");
        Some(format!("{word}: {context}"))
    }

    /// Render a notification without its action, hide control, or feedback.
    pub fn render_display_only(&self) -> Markup {
        self.render_with_foot(false)
    }

    fn render_with_foot(&self, show_foot: bool) -> Markup {
        let tile = html! {
            article class="ui-notification-tile" data-tone=(self.tone.as_str()) data-state=(if self.hidden { "hidden" } else { "shown" }) {
                div class="ui-notification-tile__head" {
                    (seat(html! { span class="ui-notification-tile__tag" { (&self.tag) } }, &self.seats.tag))
                    @if self.tone.word().is_some() || !self.seats.mark.is_empty() || !self.seats.word.is_empty() {
                        (seat(html! { span class="ui-notification-tile__mark" {
                            @if self.tone.word().is_some() { span class="ui-notification-tile__dot" aria-hidden="true" {} }
                            @if self.tone.word().is_some() || !self.seats.word.is_empty() {
                                (seat(html! { span class="ui-notification-tile__word" { (self.tone.word().unwrap_or("")) } }, &self.seats.word))
                            }
                        } }, &self.seats.mark))
                    }
                }
                (seat(html! { h3 class="ui-notification-tile__title" { (&self.title) } }, &self.seats.title))
                @if self.body.is_some() || !self.seats.body.is_empty() {
                    (seat(html! { p class="ui-notification-tile__body" { (self.body.as_deref().unwrap_or("")) } }, &self.seats.body))
                }
                @if self.fields.is_some() || !self.seats.fields.is_empty() {
                    (seat(html! { div class="ui-notification-tile__fields" { @if let Some(fields) = &self.fields { (fields) } } }, &self.seats.fields))
                }
                @if show_foot {
                (seat(html! { div class="ui-notification-tile__foot" {
                    @if self.act.is_some() || !self.seats.act.is_empty() {
                        (seat(Button { text: self.act.clone().unwrap_or_default(), tone: Some(ButtonTone::Primary), size: Some(Size::Small), button_type: true, aria_label: Self::button_name(self.act.as_deref().unwrap_or(""), &self.title, &self.tag), ..Button::default() }.render(), &self.seats.act))
                    }
                    (seat(Button { text: if self.hidden { "Unhide" } else { "Hide" }.into(), tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, aria_label: Self::button_name(if self.hidden { "Unhide" } else { "Hide" }, &self.title, &self.tag), ..Button::default() }.render(), &self.seats.hide))
                } }, &self.seats.foot))
                (seat(html! { p class="ui-notification-tile__feedback" role="status" aria-live="polite" {} }, &self.seats.feedback))
                }
            }
        };
        seat(tile, &self.seats.tile)
    }
}

impl Render for NotificationTile {
    fn render(&self) -> Markup {
        self.render_with_foot(true)
    }
}

/// A labelled list of notification tiles.
#[derive(Clone, Default)]
pub struct NotificationTiles { pub label: String, pub tiles: Vec<NotificationTile> }

impl NotificationTiles {
    /// Render each notification without its action, hide control, or feedback.
    pub fn render_display_only(&self) -> Markup {
        self.render_with_foot(false)
    }

    fn render_with_foot(&self, show_foot: bool) -> Markup {
        html! { section class="ui-notification-tiles" aria-label=(&self.label) {
            ul class="ui-notification-tiles__list" {
                @for tile in &self.tiles { li class="ui-notification-tiles__item" { @if show_foot { (tile) } @else { (tile.render_display_only()) } } }
            }
        } }
    }
}

impl Render for NotificationTiles {
    fn render(&self) -> Markup {
        self.render_with_foot(true)
    }
}

/// Delegated attributes for the independently hydratable overview slots.
#[derive(Clone, Default)]
pub struct DriveOverviewCardSeats {
    pub root: Vec<DataSeat>, pub health: Vec<DataSeat>, pub meta: Vec<DataSeat>,
    pub meter: Vec<DataSeat>, pub space: Vec<DataSeat>,
}

/// A drive's health and capacity at a glance.
#[derive(Clone, Default)]
pub struct DriveOverviewCard {
    pub health: Option<StatusMark>,
    pub meta: Option<String>,
    pub usage: Option<DriveChipletUsage>,
    pub seats: DriveOverviewCardSeats,
}

impl Render for DriveOverviewCard {
    fn render(&self) -> Markup {
        let usage = self.usage.as_ref().filter(|usage| usage.max.is_finite() && usage.max > 0.0 && usage.value.is_finite());
        let max = usage.map(|usage| usage.max).unwrap_or(1.0);
        let value = usage.map(|usage| usage.value.clamp(0.0, max));
        seat(html! { section class="ui-drive-overview" {
            div class="ui-drive-overview__head" {
                (seat(html! { span class="ui-drive-overview__health" { @if let Some(health) = &self.health { (health) } } }, &self.seats.health))
                (seat(html! { span class="ui-drive-overview__meta" { (self.meta.as_deref().unwrap_or("")) } }, &self.seats.meta))
            }
            (seat(html! { meter class="ui-drive-overview__meter" min="0" max=(max) value=[value] hidden[value.is_none()] aria-label="Space used" {} }, &self.seats.meter))
            (seat(html! { p class="ui-drive-overview__space" { (self.usage.as_ref().map(|usage| usage.text.as_str()).unwrap_or("")) } }, &self.seats.space))
        } }, &self.seats.root)
    }
}

/// Delegated attributes on the parts of an educational action.
#[derive(Clone, Default)]
pub struct ExplainedActionRowSeats {
    pub row: Vec<DataSeat>, pub title: Vec<DataSeat>, pub description: Vec<DataSeat>,
    pub control: Vec<DataSeat>, pub confirm: Vec<DataSeat>,
}

/// An action accompanied by a plain-English explanation.
#[derive(Clone, Default)]
pub struct ExplainedActionRow {
    pub title: String,
    pub description: String,
    pub control: Option<Markup>,
    pub confirm: Option<Markup>,
    pub hidden: bool,
    pub seats: ExplainedActionRowSeats,
}

impl Render for ExplainedActionRow {
    fn render(&self) -> Markup {
        seat(html! { div class="ui-explained-action" hidden[self.hidden] {
            div class="ui-explained-action__main" {
                div class="ui-explained-action__copy" {
                    (seat(html! { strong class="ui-explained-action__title" { (&self.title) } }, &self.seats.title))
                    (seat(html! { p class="ui-explained-action__desc" { (&self.description) } }, &self.seats.description))
                }
                (seat(html! { div class="ui-explained-action__control" { @if let Some(control) = &self.control { (control) } } }, &self.seats.control))
            }
            @if self.confirm.is_some() || !self.seats.confirm.is_empty() {
                (seat(html! { div class="ui-explained-action__confirm" { @if let Some(confirm) = &self.confirm { (confirm) } } }, &self.seats.confirm))
            }
        } }, &self.seats.row)
    }
}

/// Delegated attributes on the action list and its heading.
#[derive(Clone, Default)]
pub struct ExplainedActionListSeats {
    pub root: Vec<DataSeat>, pub heading: Vec<DataSeat>, pub list: Vec<DataSeat>,
}

/// A stack of explained actions with an optional heading.
#[derive(Clone, Default)]
pub struct ExplainedActionList {
    pub heading: Option<String>,
    pub rows: Vec<ExplainedActionRow>,
    pub seats: ExplainedActionListSeats,
}

impl Render for ExplainedActionList {
    fn render(&self) -> Markup {
        seat(html! { section class="ui-explained-actions" {
            @if self.heading.is_some() || !self.seats.heading.is_empty() {
                (seat(html! { h3 class="ui-explained-actions__heading" { (self.heading.as_deref().unwrap_or("")) } }, &self.seats.heading))
            }
            (seat(html! { div class="ui-explained-actions__list" { @for row in &self.rows { (row) } } }, &self.seats.list))
        } }, &self.seats.root)
    }
}

/// One labelled fact; seats bind its value.
#[derive(Clone, Default)]
pub struct DetailFact { pub label: String, pub value: String, pub seats: Vec<DataSeat> }

/// A captioned group of facts.
#[derive(Clone, Default)]
pub struct DetailGroup { pub label: String, pub facts: Vec<DetailFact>, pub seats: Vec<DataSeat> }

/// A captioned state with an optional action.
#[derive(Clone)]
pub struct DetailStatus { pub label: String, pub mark: StatusMark, pub action: Option<Markup> }

/// Delegated attributes on the destructive warning and its copy.
#[derive(Clone, Default)]
pub struct DangerCalloutSeats {
    pub root: Vec<DataSeat>,
    pub title: Vec<DataSeat>,
    pub body: Vec<DataSeat>,
    pub meta: Vec<DataSeat>,
}

/// A prominent warning for destructive actions and their irreversible effects.
#[derive(Clone, Default)]
pub struct DangerCallout {
    pub title: String,
    pub body: String,
    pub meta: Vec<Markup>,
    pub hidden: bool,
    pub seats: DangerCalloutSeats,
}

impl Render for DangerCallout {
    fn render(&self) -> Markup {
        seat(html! { div class="ui-danger-callout" role="alert" hidden[self.hidden] {
            div class="ui-danger-callout__head" {
                span class="ui-danger-callout__icon" aria-hidden="true" { "⚠" }
                (seat(html! { strong class="ui-danger-callout__title" { (&self.title) } }, &self.seats.title))
            }
            (seat(html! { p class="ui-danger-callout__body" { (&self.body) } }, &self.seats.body))
            @if !self.meta.is_empty() || !self.seats.meta.is_empty() {
                (seat(html! { div class="ui-danger-callout__meta" { @for item in &self.meta { (item) } } }, &self.seats.meta))
            }
        } }, &self.seats.root)
    }
}

/// Delegated attributes for a danger disclosure and its optional contents.
#[derive(Clone, Default)]
pub struct DetailDangerSeats {
    pub details: Vec<DataSeat>,
    pub note: Vec<DataSeat>,
    pub actions: Vec<DataSeat>,
}

/// A collapsed disclosure for actions separate from a detail sheet's main actions.
#[derive(Clone, Default)]
pub struct DetailDanger {
    pub summary: String,
    pub facts: Vec<DetailGroup>,
    pub note: Option<String>,
    pub actions: Option<Markup>,
    pub seats: DetailDangerSeats,
}

/// Delegated seats on the sheet and its parts.
#[derive(Clone, Default)]
pub struct DetailSheetSeats {
    pub sheet: Vec<DataSeat>, pub glyph: Vec<DataSeat>, pub close: Vec<DataSeat>,
    pub name: Vec<DataSeat>, pub subtitle: Vec<DataSeat>, pub role: Vec<DataSeat>,
    pub reading: Vec<DataSeat>, pub meter: Vec<DataSeat>, pub detail: Vec<DataSeat>,
    pub status: Vec<DataSeat>, pub status_action: Vec<DataSeat>, pub actions: Vec<DataSeat>,
}

/// One thing's identity, usage, facts, state and available actions.
#[derive(Clone, Default)]
pub struct DetailSheet {
    pub glyph: Option<String>, pub name: String, pub name_id: Option<String>, pub subtitle: Option<String>,
    pub role: Option<StatusMark>, pub close_label: Option<String>, pub location: Option<Markup>,
    pub reading: Option<String>, pub value: f64, pub max: f64, pub detail: Option<String>, pub usage: bool,
    pub groups: Vec<DetailGroup>, pub status: Option<DetailStatus>, pub actions: Option<Markup>,
    pub overview: Option<DriveOverviewCard>, pub action_list: Option<ExplainedActionList>, pub danger: Option<DetailDanger>,
    pub seats: DetailSheetSeats,
}

impl Render for DetailSheet {
    fn render(&self) -> Markup {
        let max = if self.max.is_finite() { self.max.max(0.000001) } else { 0.000001 };
        let value = if self.value.is_finite() { self.value.clamp(0.0, max) } else { 0.0 };
        let name = !self.name.trim().is_empty() || !self.seats.name.is_empty();
        let identity = name || self.subtitle.is_some() || !self.seats.subtitle.is_empty() || self.location.is_some();
        let head = identity || self.glyph.is_some() || !self.seats.glyph.is_empty() || self.role.is_some() || self.close_label.is_some();
        let sheet = html! {
            article class="ui-detail-sheet" {
              @if head {
                div class="ui-detail-sheet__head" {
                    @if self.glyph.is_some() || !self.seats.glyph.is_empty() {
                        (seat(html! { span class="ui-detail-sheet__glyph" aria-hidden="true" { (self.glyph.as_deref().unwrap_or("")) } }, &self.seats.glyph))
                    }
                    @if identity {
                      div class="ui-detail-sheet__identity" {
                        @if name {
                            (seat(html! { h2 class="ui-detail-sheet__name" id=[self.name_id.as_deref()] { (&self.name) } }, &self.seats.name))
                        }
                        @if self.subtitle.is_some() || !self.seats.subtitle.is_empty() {
                            (seat(html! { p class="ui-detail-sheet__subtitle" { (self.subtitle.as_deref().unwrap_or("")) } }, &self.seats.subtitle))
                        }
                        @if let Some(location) = &self.location { div class="ui-detail-sheet__location" { (location) } }
                      }
                    }
                    @if let Some(role) = &self.role { (seat(role.render(), &self.seats.role)) }
                    @if let Some(label) = &self.close_label {
                        span class="ui-detail-sheet__close" {
                            (seat(IconButton { icon: Icon::Text("×"), size: Size::Small, shape: Shape::Square, label: label.clone(), disabled: false, ghost: true, danger: false, hx: Default::default(), seats: Vec::new() }.render(), &self.seats.close))
                        }
                    }
                }
              }
                @if let Some(overview) = &self.overview { (overview) }
                @if self.usage || !self.seats.reading.is_empty() || !self.seats.meter.is_empty() || !self.seats.detail.is_empty() {
                    div class="ui-detail-sheet__usage" {
                        (seat(html! { span class="ui-detail-sheet__reading" { (self.reading.as_deref().unwrap_or("")) } }, &self.seats.reading))
                        (seat(html! { meter class="ui-detail-sheet__meter" min="0" max=(max) value=(value) aria-label=(self.reading.as_deref().unwrap_or(&self.name)) {} }, &self.seats.meter))
                        @if self.detail.is_some() || !self.seats.detail.is_empty() {
                            (seat(html! { span class="ui-detail-sheet__detail" { (self.detail.as_deref().unwrap_or("")) } }, &self.seats.detail))
                        }
                    }
                }
                @for group in &self.groups {
                    (seat(html! { section class="ui-detail-sheet__group" {
                        @if !group.label.trim().is_empty() { p class="ui-detail-sheet__group-label" { (&group.label) } }
                        dl class="ui-detail-sheet__facts" {
                            @for fact in &group.facts { div class="ui-detail-sheet__fact" {
                                dt { (&fact.label) }
                                (seat(html! { dd { (&fact.value) } }, &fact.seats))
                            } }
                        }
                    } }, &group.seats))
                }
                @if let Some(status) = &self.status {
                    (seat(html! { section class="ui-detail-sheet__group ui-detail-sheet__group--status" {
                        @if !status.label.trim().is_empty() { p class="ui-detail-sheet__group-label" { (&status.label) } }
                        div class="ui-detail-sheet__status" {
                            (&status.mark)
                            @if status.action.is_some() || !self.seats.status_action.is_empty() {
                                (seat(html! { span class="ui-detail-sheet__status-action" { @if let Some(action) = &status.action { (action) } } }, &self.seats.status_action))
                            }
                        }
                    } }, &self.seats.status))
                }
                @if let Some(action_list) = &self.action_list { (action_list) }
                @if let Some(danger) = &self.danger {
                    (seat(html! { details class="ui-detail-sheet__danger" {
                        summary { (&danger.summary) }
                        div class="ui-detail-sheet__danger-body" {
                            @for group in &danger.facts {
                                (seat(html! { section class="ui-detail-sheet__group" {
                                    @if !group.label.trim().is_empty() { p class="ui-detail-sheet__group-label" { (&group.label) } }
                                    dl class="ui-detail-sheet__facts" {
                                        @for fact in &group.facts { div class="ui-detail-sheet__fact" {
                                            dt { (&fact.label) }
                                            (seat(html! { dd { (&fact.value) } }, &fact.seats))
                                        } }
                                    }
                                } }, &group.seats))
                            }
                            @if danger.note.is_some() || !danger.seats.note.is_empty() {
                                (seat(html! { p class="ui-detail-sheet__danger-note" { (danger.note.as_deref().unwrap_or("")) } }, &danger.seats.note))
                            }
                            @if danger.actions.is_some() || !danger.seats.actions.is_empty() {
                                (seat(html! { div class="ui-detail-sheet__danger-actions" {
                                    @if let Some(actions) = &danger.actions { (actions) }
                                } }, &danger.seats.actions))
                            }
                        }
                    } }, &danger.seats.details))
                }
                @if self.actions.is_some() || !self.seats.actions.is_empty() {
                    (seat(html! { div class="ui-detail-sheet__actions" { @if let Some(actions) = &self.actions { (actions) } } }, &self.seats.actions))
                }
            }
        };
        seat(sheet, &self.seats.sheet)
    }
}

/// A status summary, optionally opening a guest dialog in the same pane.
#[derive(Clone, Default)]
pub struct StatusTile {
    pub title: String,
    pub mark: Option<StatusMark>,
    pub reading: Option<String>,
    pub lines: Vec<String>,
    pub opens: Option<DialogId>,
}

impl StatusTile {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }
}

impl Render for StatusTile {
    fn render(&self) -> Markup {
        let parts = html! {
            span class="ui-status-tile__head" {
                span class="ui-status-tile__title" { (&self.title) }
                @if let Some(mark) = &self.mark { (mark) }
            }
            @if let Some(reading) = &self.reading {
                span class="ui-status-tile__reading" { (reading) }
            }
            @for line in &self.lines {
                span class="ui-status-tile__line" { (line) }
            }
        };
        match &self.opens {
            Some(id) => {
                let id = id.as_str();
                html! {
                    button class="ui-status-tile" type="button" data-status-tile
                        data-crown-dialog-open=(id) aria-haspopup="dialog" aria-controls=(id) { (parts) }
                }
            }
            None => html! { article class="ui-status-tile" data-status-tile { (parts) } },
        }
    }
}

/// A labelled, wrapping grid of status tiles with an optional wider column minimum.
#[derive(Clone, Default)]
pub struct StatusTiles {
    pub label: String,
    pub wide: bool,
    pub tiles: Vec<StatusTile>,
}

impl Render for StatusTiles {
    fn render(&self) -> Markup {
        let class = if self.wide {
            "ui-status-tiles ui-status-tiles--wide"
        } else {
            "ui-status-tiles"
        };
        html! {
            div class=(class) role="group" aria-label=(&self.label) {
                @for tile in &self.tiles { (tile) }
            }
        }
    }
}

/// Delegated seats on a device tile and its parts.
#[derive(Clone, Default)]
pub struct DeviceTileSeats {
    pub tile: Vec<DataSeat>, pub face: Vec<DataSeat>, pub dot: Vec<DataSeat>,
    pub name: Vec<DataSeat>, pub number: Vec<DataSeat>, pub line: Vec<DataSeat>,
    pub pin: Vec<DataSeat>, pub claim: Vec<DataSeat>,
    pub gauge: Vec<DataSeat>, pub gauge_label: Vec<DataSeat>,
}

/// A decorative eight-block reading; the tile's accessible label describes it.
#[derive(Clone, Default)]
pub struct DeviceTileGauge {
    pub label: String,
    pub level: u8,
    pub band: Option<Band>,
}

/// A device's name, number and state, with an optional claim control.
#[derive(Clone)]
pub struct DeviceTile {
    pub name: String,
    pub number: String,
    pub line: String,
    pub label: String,
    pub tone: MarkTone,
    pub pinned: bool,
    pub claim: Option<String>,
    pub gauge: Option<DeviceTileGauge>,
    pub seats: DeviceTileSeats,
}

impl DeviceTile {
    pub fn new(name: impl Into<String>, number: impl Into<String>) -> Self {
        Self { name: name.into(), number: number.into(), line: String::new(), label: String::new(),
            tone: MarkTone::Idle, pinned: true, claim: None, gauge: None, seats: DeviceTileSeats::default() }
    }
}

impl Render for DeviceTile {
    fn render(&self) -> Markup {
        seat(html! {
            li class="ui-device-tile" data-tone=(self.tone.as_str()) data-pinned=(self.pinned.to_string()) {
                (seat(html! { button class="ui-device-tile__face" type="button" aria-label=(&self.label) {
                    span class="ui-device-tile__head" {
                        (seat(html! { span class="ui-device-tile__dot" aria-hidden="true" {} }, &self.seats.dot))
                        (seat(html! { span class="ui-device-tile__name" { (&self.name) } }, &self.seats.name))
                    }
                    (seat(html! { span class="ui-device-tile__number" { (&self.number) } }, &self.seats.number))
                    @if self.gauge.is_some() || !self.seats.gauge.is_empty() || !self.seats.gauge_label.is_empty() {
                        @let gauge = self.gauge.clone().unwrap_or_default();
                        (seat(html! { span class="ui-device-tile__gauge" aria-hidden="true" data-level=(gauge.level.min(8)) data-band=[gauge.band.map(Band::as_str)] {
                            (seat(html! { span class="ui-device-tile__gauge-label" { (&gauge.label) } }, &self.seats.gauge_label))
                            span class="ui-device-tile__gauge-blocks" {
                                @for _ in 0..8 { span class="ui-device-tile__gauge-block" {} }
                            }
                        } }, &self.seats.gauge))
                    }
                    (seat(html! { span class="ui-device-tile__line" { (&self.line) } }, &self.seats.line))
                } }, &self.seats.face))
                @if self.pinned || !self.seats.pin.is_empty() {
                    (seat(html! { svg class="ui-device-tile__pin" viewBox="0 0 24 24" aria-hidden="true" {
                        path fill="currentColor" d="M15.5 3.5l5 5-1.8.9-3.1 3.1.6 4.3-1.6 1.6-3.7-3.7-4.9 4.9-1-1 4.9-4.9-3.7-3.7 1.6-1.6 4.3.6 3.1-3.1.8-1.4z" {}
                    } }, &self.seats.pin))
                }
                @if self.claim.is_some() || !self.seats.claim.is_empty() {
                    span class="ui-device-tile__claim" {
                        (seat(Button { text: self.claim.clone().unwrap_or_default(), tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::default() }.render(), &self.seats.claim))
                    }
                }
            }
        }, &self.seats.tile)
    }
}

/// A labelled, wrapping grid of devices.
#[derive(Clone, Default)]
pub struct DeviceTiles { pub label: String, pub tiles: Vec<DeviceTile>, pub seats: Vec<DataSeat> }

impl Render for DeviceTiles {
    fn render(&self) -> Markup {
        seat(html! { ul class="ui-device-tiles" aria-label=(&self.label) { @for tile in &self.tiles { (tile) } } }, &self.seats)
    }
}

/// Delegated seats on a utility row and its parts.
#[derive(Clone, Default)]
pub struct UtilityRowSeats {
    pub row: Vec<DataSeat>, pub label: Vec<DataSeat>, pub state: Vec<DataSeat>,
    pub sub: Vec<DataSeat>, pub note: Vec<DataSeat>, pub actions: Vec<DataSeat>,
    pub body: Vec<DataSeat>,
}

/// A utility's label, state and optional actions and body.
#[derive(Clone, Default)]
pub struct UtilityRow {
    pub label: String,
    pub state: String,
    pub state_markup: Option<Markup>,
    pub sub: Option<String>,
    pub note: Option<String>,
    pub note_hidden: bool,
    pub actions: Option<Markup>,
    pub body: Option<Markup>,
    pub seats: UtilityRowSeats,
}

impl Render for UtilityRow {
    fn render(&self) -> Markup {
        seat(html! {
            div class="ui-utility-row" {
                (seat(html! { span class="ui-utility-row__label" { (&self.label) } }, &self.seats.label))
                div class="ui-utility-row__state" {
                    (seat(html! { span class="ui-utility-row__text" { @if let Some(markup) = &self.state_markup { (markup) } @else { (&self.state) } } }, &self.seats.state))
                    @if self.sub.is_some() || !self.seats.sub.is_empty() {
                        (seat(html! { p class="ui-utility-row__sub" { (self.sub.as_deref().unwrap_or("")) } }, &self.seats.sub))
                    }
                    @if self.note.is_some() || !self.seats.note.is_empty() {
                        (seat(html! { p class="ui-utility-row__note" role="status" aria-live="polite" hidden[self.note_hidden] { (self.note.as_deref().unwrap_or("")) } }, &self.seats.note))
                    }
                }
                @if self.actions.is_some() || !self.seats.actions.is_empty() {
                    (seat(html! { div class="ui-utility-row__actions" { @if let Some(actions) = &self.actions { (actions) } } }, &self.seats.actions))
                }
                @if self.body.is_some() || !self.seats.body.is_empty() {
                    (seat(html! { div class="ui-utility-row__body" { @if let Some(body) = &self.body { (body) } } }, &self.seats.body))
                }
            }
        }, &self.seats.row)
    }
}

/// A labelled collection of utility rows.
#[derive(Clone, Default)]
pub struct UtilityRows { pub label: String, pub rows: Vec<UtilityRow> }

impl Render for UtilityRows {
    fn render(&self) -> Markup {
        html! { section class="ui-utility-rows" aria-label=(&self.label) { @for row in &self.rows { (row) } } }
    }
}

/// Delegated data seats for a managed item and its action button.
#[derive(Clone, Default)]
pub struct ManagedRowSeats {
    pub row: Vec<DataSeat>,
    pub name: Vec<DataSeat>,
    pub source: Vec<DataSeat>,
    pub action: Vec<DataSeat>,
}

/// An inline provenance or companion link rendered inside a managed row's source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedRowLink {
    pub label: String,
    pub href: String,
    pub new_tab: bool,
}

/// A list item with a name, an optional source, and one action.
/// Render it on its own inside a template to bind its parts after cloning.
#[derive(Clone)]
pub struct ManagedRow {
    pub name: String,
    /// A source seat keeps the source element present even with no initial text.
    pub source: Option<String>,
    pub source_links: Vec<ManagedRowLink>,
    pub action: Button,
    pub seats: ManagedRowSeats,
}

impl Render for ManagedRow {
    fn render(&self) -> Markup {
        seat(
            html! {
                li class="ui-managed-row" {
                    span class="ui-managed-row__meta" {
                        (seat(html! { strong class="ui-managed-row__name" { (&self.name) } }, &self.seats.name))
                        @if self.source.is_some() || !self.source_links.is_empty() || !self.seats.source.is_empty() {
                            (seat(html! {
                                small class="ui-managed-row__source" {
                                    @if let Some(source) = &self.source { (source) }
                                    @for (index, link) in self.source_links.iter().enumerate() {
                                        @if self.source.as_ref().is_some_and(|source| !source.is_empty()) || index > 0 { " · " }
                                        a class="ui-managed-row__link" href=(&link.href)
                                            target=[link.new_tab.then_some("_blank")]
                                            rel=[link.new_tab.then_some("noopener noreferrer")] { (&link.label) }
                                    }
                                }
                            }, &self.seats.source))
                        }
                    }
                    (seat(self.action.render(), &self.seats.action))
                }
            },
            &self.seats.row,
        )
    }
}

/// Quiet helper note or footer line inside a modal card (trust hint, pipeline pointer).
#[derive(Clone, Default)]
pub struct CardNote {
    pub body: Markup,
    pub footer: bool,
    pub seats: Vec<DataSeat>,
}

impl Render for CardNote {
    fn render(&self) -> Markup {
        let class = if self.footer { "ui-card-note ui-card-note--footer" } else { "ui-card-note" };
        seat(html! { p class=(class) { (&self.body) } }, &self.seats)
    }
}

/// A labelled list of managed items.
#[derive(Clone, Default)]
pub struct ManagedRows {
    pub label: String,
    pub rows: Vec<ManagedRow>,
    pub seats: Vec<DataSeat>,
}

impl Render for ManagedRows {
    fn render(&self) -> Markup {
        seat(
            html! {
                ul class="ui-managed-rows" aria-label=(&self.label) {
                    @for row in &self.rows { (row) }
                }
            },
            &self.seats,
        )
    }
}

/// An inline setting with its explanation separate from its switch label.
#[derive(Clone)]
pub struct InformedBoolean {
    pub label: String,
    pub icon: Option<String>,
    pub name: Option<String>,
    pub value: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub active_tone: ScaleTone,
    pub aria_label: Option<String>,
    pub hx: crate::ux::Hx,
    pub explain: crate::explain::Dot,
    pub seats: Vec<DataSeat>,
    pub input_seats: Vec<DataSeat>,
    pub spinner_seats: Vec<DataSeat>,
}

impl InformedBoolean {
    pub fn new(label: impl Into<String>, explain: crate::explain::Dot) -> Self {
        Self {
            label: label.into(), icon: None, name: None, value: None,
            checked: false, disabled: false, active_tone: ScaleTone::Success,
            aria_label: None, hx: crate::ux::Hx::default(), explain, seats: Vec::new(), input_seats: Vec::new(),
            spinner_seats: Vec::new(),
        }
    }
}

impl Render for InformedBoolean {
    fn render(&self) -> Markup {
        seat(html! {
            span class="ui-informed-boolean" data-active-tone=(self.active_tone.as_str()) {
                label class="ui-informed-boolean__toggle ui-toggle ui-toggle--small" {
                    @if let Some(icon) = &self.icon {
                        span class="ui-informed-boolean__icon" aria-hidden="true" { (icon) }
                    }
                    span class="ui-informed-boolean__label" { (&self.label) }
                    span class="ui-toggle__switch" {
                        (self.hx.apply_to_control(seat(html! {
                            input type="checkbox" role="switch" class="ui-toggle__input"
                                name=[self.name.as_deref()] value=[self.value.as_deref()]
                                aria-label=[self.aria_label.as_deref()]
                                checked[self.checked] disabled[self.disabled];
                        }, &self.input_seats), "input"))
                        span class="ui-toggle__slider" {}
                    }
                    @if !self.spinner_seats.is_empty() {
                        (seat(html! { span class="loading-spinner" hidden role="progressbar" aria-label="Saving" {} }, &self.spinner_seats))
                    }
                }
                (self.explain)
            }
        }, &self.seats)
    }
}

/// A labelled on/off row that applies at once, with the control on the right.
#[derive(Clone, Default)]
pub struct Switch {
    pub label: String,
    pub description: Option<String>,
    pub name: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub seats: Vec<DataSeat>,
}

impl Render for Switch {
    fn render(&self) -> Markup {
        let input = seat(
            html! {input class="ui-switch__input" type="checkbox" role="switch" name=[self.name.as_deref()] checked[self.checked] disabled[self.disabled];},
            &self.seats,
        );
        html! {
            label class=(if self.disabled { "ui-switch ui-switch--disabled" } else { "ui-switch" }) {
                span class="ui-switch__text" {
                    span class="ui-switch__label" { (&self.label) }
                    @if let Some(description) = &self.description {
                        span class="ui-switch__description" { (description) }
                    }
                }
                span class="ui-switch__control" {
                    (input)
                    span class="ui-switch__track" {}
                }
            }
        }
    }
}

/// What is missing, why, and the next step, with an optional single action.
#[derive(Clone, Default)]
pub struct EmptyState {
    pub title: String,
    pub why: Option<String>,
    pub next: Option<String>,
    pub action: Option<Button>,
}

impl Render for EmptyState {
    fn render(&self) -> Markup {
        html! {
            div class="ui-empty-state" role="status" {
                p class="ui-empty-state__title" { (&self.title) }
                @if let Some(why) = &self.why { p class="ui-empty-state__why" { (why) } }
                @if let Some(next) = &self.next { p class="ui-empty-state__next" { (next) } }
                @if let Some(action) = &self.action { div class="ui-empty-state__action" { (action) } }
            }
        }
    }
}

/// Delegated data attributes on the disconnect pane and its reload control.
#[derive(Clone, Default)]
pub struct HeadlessDisconnectSeats {
    pub root: Vec<DataSeat>,
    pub button: Vec<DataSeat>,
}

/// An inactivity notice with a reload control wired by the face.
#[derive(Clone, Default)]
pub struct HeadlessDisconnect {
    pub logo: Option<Markup>,
    pub message: String,
    pub action_label: String,
    pub footnote: Option<String>,
    pub seats: HeadlessDisconnectSeats,
}

impl Render for HeadlessDisconnect {
    fn render(&self) -> Markup {
        let action = Button {
            text: self.action_label.clone(),
            tone: Some(ButtonTone::Secondary),
            size: Some(Size::Medium),
            button_type: true,
            ..Button::default()
        }.render();
        seat(html! {
            article class="ui-headless-disconnect" {
                div class="ui-headless-disconnect__card" {
                    @if let Some(logo) = &self.logo {
                        div class="ui-headless-disconnect__logo" aria-hidden="true" { (logo) }
                    }
                    h1 class="ui-headless-disconnect__message" { (&self.message) }
                    (seat(action, &self.seats.button))
                    @if let Some(note) = &self.footnote {
                        small class="ui-headless-disconnect__footnote" { (note) }
                    }
                }
            }
        }, &self.seats.root)
    }
}

/// One guide paragraph, optionally beginning with an emphasized lead.
#[derive(Clone, Default)]
pub struct GuideLine {
    pub lead: Option<String>,
    pub text: String,
}

/// A block of plain guide paragraphs.
#[derive(Clone, Default)]
pub struct Guide {
    pub lines: Vec<GuideLine>,
}

impl Render for Guide {
    fn render(&self) -> Markup {
        use crate::explain::{check_prose, Part};
        html! { div class="ui-guide" {
            @for line in &self.lines {
                @let lead = line.lead.as_deref().filter(|lead| check_prose(Part::Title, lead));
                @let keep_text = check_prose(Part::Body, &line.text);
                @if lead.is_some() || keep_text {
                    p {
                        @if let Some(lead) = lead { strong { (lead) } }
                        @if keep_text { (&line.text) }
                    }
                }
            }
        } }
    }
}

/// One composed piece beside its name and always-visible explanation.
#[derive(Clone, Default)]
pub struct Exhibit {
    pub name: String,
    /// Public Rust builder path for the specimen, not authored prose.
    pub builder: Option<String>,
    pub piece: Markup,
    pub admin: bool,
    pub words: Vec<String>,
}

impl Render for Exhibit {
    fn render(&self) -> Markup {
        use crate::explain::{check_prose, Part};
        html! { div class="ui-exhibit" {
            div class="ui-exhibit__piece" data-admin-mode=[self.admin.then_some("true")] { (self.piece.clone()) }
            div class="ui-exhibit__words" {
                @if check_prose(Part::Title, &self.name) { h4 class="ui-exhibit__name" { (&self.name) } }
                @if let Some(builder) = self.builder.as_deref().filter(|path| !path.is_empty()) {
                    code class="ui-exhibit__builder" { (builder) }
                }
                @for paragraph in &self.words {
                    @if check_prose(Part::Body, paragraph) { p { (paragraph) } }
                }
            }
        } }
    }
}

/// One sub-view of an in-place tab group.
#[derive(Clone, Default)]
pub struct SubTab {
    pub id: String,
    pub label: String,
    /// A count shown after the label, such as the number of waiting updates.
    pub count: Option<String>,
    pub hidden: bool,
    pub content: Markup,
}

/// A nested slab tab group that switches its own sub-views in place.
///
/// The group owns one `data-tab-scope`; the host's delegated switcher selects
/// within that scope only, so groups nest to any depth. The first visible tab
/// is selected unless `selected` names another.
#[derive(Clone, Default)]
pub struct SubTabs {
    pub scope: String,
    pub label: String,
    pub depth: u8,
    pub selected: Option<String>,
    pub tabs: Vec<SubTab>,
    /// Optional control shared by all sub-views.
    pub trailing: Option<Markup>,
}

impl SubTabs {
    fn selected_id(&self) -> Option<&str> {
        self.selected
            .as_deref()
            .filter(|id| self.tabs.iter().any(|tab| !tab.hidden && tab.id == *id))
            .or_else(|| self.tabs.iter().find(|t| !t.hidden).map(|t| t.id.as_str()))
    }
}

impl Render for SubTabs {
    fn render(&self) -> Markup {
        let selected = self.selected_id();
        let scope = &self.scope;
        let tabs = html! {
                div class="ui-tab-group" data-tab-depth=(self.depth.max(1)) role="tablist" aria-label=(&self.label) {
                    @for tab in &self.tabs {
                        @let on = selected == Some(tab.id.as_str());
                        button type="button" role="tab"
                            class=(if on { "ui-tab ui-tab--active active" } else { "ui-tab" })
                            id=(format!("{scope}-tab-{}", tab.id))
                            data-tab-id=(&tab.id)
                            aria-selected=(on.to_string())
                            aria-controls=(format!("{scope}-panel-{}", tab.id))
                            hidden[tab.hidden] {
                            span class="ui-tab__content" {
                                span class="ui-tab__label" { (&tab.label) }
                                @if let Some(count) = &tab.count {
                                    span class="ui-badge ui-badge--secondary ui-badge--small" { (count) }
                                }
                            }
                        }
                    }
                }
        };
        html! {
            div class="ui-sub-tabs" data-tab-scope=(scope) data-tab-depth=(self.depth.max(1)) {
                @if let Some(trailing) = &self.trailing {
                    div class="ui-sub-tabs__strip" {
                        (tabs)
                        div class="ui-sub-tabs__trailing" { (trailing.clone()) }
                    }
                } @else {
                    (tabs)
                }
                @for tab in &self.tabs {
                    @let on = selected == Some(tab.id.as_str());
                    section class=(if on { "ui-sub-tabs__panel active" } else { "ui-sub-tabs__panel" })
                        role="tabpanel"
                        id=(format!("{scope}-panel-{}", tab.id))
                        aria-labelledby=(format!("{scope}-tab-{}", tab.id))
                        data-tab-panel=(&tab.id) {
                        (tab.content.clone())
                    }
                }
            }
        }
    }
}

/// The status of a write-only setting.
#[derive(Clone, Copy, Default)]
pub enum SettingState {
    #[default]
    Unset,
    Ok,
    Error,
    Saving,
}

impl SettingState {
    fn name(self) -> &'static str {
        match self {
            Self::Unset => "unset",
            Self::Ok => "ok",
            Self::Error => "error",
            Self::Saving => "saving",
        }
    }
}

/// A write-only password field; no stored value is accepted or rendered.
#[derive(Clone, Default)]
pub struct SettingField {
    pub name: String,
    pub minlength: Option<u16>,
    pub maxlength: Option<u16>,
    pub new_password: bool,
}

/// An optional POST form and its delegated root attributes.
#[derive(Clone, Default)]
pub struct SettingForm {
    pub action: String,
    pub seats: Vec<DataSeat>,
}

/// Delegated attributes for the status and feedback lines.
#[derive(Clone, Default)]
pub struct SettingRowSeats {
    pub status: Vec<DataSeat>,
    pub feedback: Vec<DataSeat>,
}

/// A setting label, status, feedback and optional write-only control.
#[derive(Clone, Default)]
pub struct SettingRow {
    pub label: String,
    pub status: Option<String>,
    pub state: SettingState,
    pub field: Option<SettingField>,
    pub action: Option<Button>,
    pub form: Option<SettingForm>,
    pub seats: SettingRowSeats,
}

impl Render for SettingRow {
    fn render(&self) -> Markup {
        let mut action = self.action.clone();
        if let Some(button) = &mut action { button.button_type = false; }
        let contents = html! {
            div class="ui-setting-row__text" {
                span class="ui-setting-row__label" { (&self.label) }
                (seat(html! { p class="ui-setting-row__status" role="status" aria-live="polite" { (self.status.as_deref().unwrap_or("")) } }, &self.seats.status))
                (seat(html! { p class="ui-setting-row__feedback" role="status" aria-live="polite" {} }, &self.seats.feedback))
            }
            div class="ui-setting-row__control" {
                @if let Some(field) = &self.field {
                    input class="ui-input ui-setting-row__field" type="password" name=(&field.name)
                        data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
                        aria-label=(&self.label) required minlength=[field.minlength] maxlength=[field.maxlength]
                        autocomplete=(if field.new_password { "new-password" } else { "off" });
                }
                @if let Some(button) = &action { (button) }
            }
        };
        if let Some(form) = &self.form {
            seat(html! { form class="ui-setting-row" data-state=(self.state.name()) method="post" action=(&form.action) autocomplete="off" { (contents) } }, &form.seats)
        } else {
            html! { div class="ui-setting-row" data-state=(self.state.name()) { (contents) } }
        }
    }
}

/// A labelled list of setting rows.
#[derive(Clone, Default)]
pub struct SettingRows {
    pub label: String,
    pub rows: Vec<SettingRow>,
}

impl Render for SettingRows {
    fn render(&self) -> Markup {
        html! {
            ul class="ui-setting-rows" aria-label=(&self.label) {
                @for row in &self.rows { li class="ui-setting-rows__item" { (row) } }
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct DrillDownRowSeats {
    pub button: Vec<DataSeat>,
    pub summary: Vec<DataSeat>,
}

/// One drill-down button with an optional summary.
#[derive(Clone, Default)]
pub struct DrillDownRow {
    pub label: String,
    pub summary: Option<String>,
    pub seats: DrillDownRowSeats,
}

#[derive(Clone, Default)]
pub struct DrillDownViewSeats {
    pub section: Vec<DataSeat>,
    pub back: Vec<DataSeat>,
}

/// One initially hidden sub-view with its own back control and optional child rows.
#[derive(Clone, Default)]
pub struct DrillDownView {
    pub title: String,
    pub title_id: Option<String>,
    pub back_label: String,
    pub body: Markup,
    pub rows_label: String,
    pub rows: Vec<DrillDownRow>,
    pub seats: DrillDownViewSeats,
}

#[derive(Clone, Default)]
pub struct DrillDownSeats {
    pub root: Vec<DataSeat>,
    pub overview: Vec<DataSeat>,
}

/// An overview and its in-place sub-views. The host wires switching via the data seats.
#[derive(Clone, Default)]
pub struct DrillDown {
    pub rows_label: String,
    pub overview: Markup,
    pub rows: Vec<DrillDownRow>,
    pub views: Vec<DrillDownView>,
    pub seats: DrillDownSeats,
}

fn render_drilldown_rows(label: &str, rows: &[DrillDownRow]) -> Markup {
    html! {
        ul class="ui-setting-rows" aria-label=(label) {
            @for row in rows {
                li class="ui-setting-rows__item" {
                    (seat(html! { button type="button" class="ui-button ui-button--plain ui-button--full-width ui-setting-row ui-setting-row--inline" {
                        span class="ui-setting-row__text" {
                            span class="ui-setting-row__label" { (&row.label) }
                            @if row.summary.is_some() || !row.seats.summary.is_empty() {
                                " "
                                (seat(html! { span class="ui-setting-row__status" { (row.summary.as_deref().unwrap_or("")) } }, &row.seats.summary))
                            }
                        }
                        span class="ui-button__icon" aria-hidden="true" { "›" }
                    } }, &row.seats.button))
                }
            }
        }
    }
}

impl Render for DrillDown {
    fn render(&self) -> Markup {
        seat(html! { div class="ui-drilldown" {
            (seat(html! { section aria-label="Overview" {
                (&self.overview)
                @if !self.rows.is_empty() {
                    (render_drilldown_rows(&self.rows_label, &self.rows))
                }
            } }, &self.seats.overview))
            @for view in &self.views {
                @let title_id = view.title_id.as_deref();
                @let back_label = if view.back_label.is_empty() { "← Back" } else { view.back_label.as_str() };
                @let back = Button {
                    tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
                    ..Button::new(back_label)
                };
                (seat(html! { section hidden aria-labelledby=[title_id] {
                    div class="ui-detail-sheet__head" {
                        (seat(back.render(), &view.seats.back))
                        h3 class="ui-detail-sheet__name" id=[title_id] { (&view.title) }
                    }
                    (&view.body)
                    @if !view.rows.is_empty() {
                        (render_drilldown_rows(&view.rows_label, &view.rows))
                    }
                } }, &view.seats.section))
            }
        } }, &self.seats.root)
    }
}

/// The input kind for a write-only secret tile field.
#[derive(Clone, Copy, Default)]
pub enum SecretTileFieldKind {
    #[default]
    Password,
    Text,
}

/// One required input, optionally labelled and (for text) pattern-constrained.
#[derive(Clone, Default)]
pub struct SecretTileField {
    pub field: SettingField,
    pub label: Option<String>,
    pub kind: SecretTileFieldKind,
    pub pattern: Option<String>,
}

/// Delegated data seats for the tile's status, feedback and state word.
#[derive(Clone, Default)]
pub struct SecretTileSeats {
    pub status: Vec<DataSeat>,
    pub feedback: Vec<DataSeat>,
    pub word: Vec<DataSeat>,
}

/// A tile with its own POST form. Inputs never accept or render a stored value.
#[derive(Clone, Default)]
pub struct SecretTile {
    pub label: String,
    pub about: Option<String>,
    pub status: Option<String>,
    pub state: SettingState,
    pub word: Option<String>,
    pub fields: Vec<SecretTileField>,
    /// The submit action; non-submit button and dialog modes are ignored.
    pub action: Button,
    pub form: SettingForm,
    pub seats: SecretTileSeats,
}

impl Render for SecretTile {
    fn render(&self) -> Markup {
        let word = self.word.as_deref().unwrap_or(match self.state {
            SettingState::Unset => "Not set",
            SettingState::Ok => "Set",
            SettingState::Error => "Refused",
            SettingState::Saving => "Saving",
        });
        let action = Button {
            button_type: false,
            crown_dialog_open: None,
            modal_dismiss: false,
            ..self.action.clone()
        };
        let tile = html! {
            form class="ui-secret-tile" data-state=(self.state.name()) method="post" action=(&self.form.action) autocomplete="off" {
                div class="ui-secret-tile__head" {
                    span class="ui-secret-tile__label" { (&self.label) }
                    (seat(html! { span class="ui-secret-tile__word" role="status" { (word) } }, &self.seats.word))
                }
                @if let Some(about) = &self.about { p class="ui-secret-tile__about" { (about) } }
                (seat(html! { p class="ui-secret-tile__status" role="status" { (self.status.as_deref().unwrap_or("")) } }, &self.seats.status))
                @for control in &self.fields {
                    @let field = &control.field;
                    @let (kind, pattern, autocomplete) = match control.kind {
                        SecretTileFieldKind::Password => ("password", None, if field.new_password { "new-password" } else { "off" }),
                        SecretTileFieldKind::Text => ("text", control.pattern.as_deref(), "off"),
                    };
                    label class="ui-secret-tile__field" {
                        @if let Some(label) = &control.label { span class="ui-input-label" { (label) } }
                        input class="ui-input" type=(kind) name=(&field.name)
                            data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
                            aria-label=[control.label.is_none().then_some(self.label.as_str())]
                            required minlength=[field.minlength] maxlength=[field.maxlength]
                            pattern=[pattern] autocomplete=(autocomplete);
                    }
                }
                (action)
                (seat(html! { p class="ui-secret-tile__feedback" role="status" {} }, &self.seats.feedback))
            }
        };
        seat(tile, &self.form.seats)
    }
}

/// A labelled, wrapping grid of write-only secret forms.
#[derive(Clone, Default)]
pub struct SecretTiles {
    pub label: String,
    pub tiles: Vec<SecretTile>,
}

impl Render for SecretTiles {
    fn render(&self) -> Markup {
        html! {
            div class="ui-secret-tiles" role="group" aria-label=(&self.label) {
                @for tile in &self.tiles { (tile) }
            }
        }
    }
}

/// Delegated seats on an update card and its content.
#[derive(Clone, Default)]
pub struct UpdateCardSeats {
    pub card: Vec<DataSeat>,
    pub path: Vec<DataSeat>,
    pub sentence: Vec<DataSeat>,
    pub diff: Vec<DataSeat>,
    pub feedback: Vec<DataSeat>,
}

/// An interactable file, its optional description and unified diff.
#[derive(Clone, Default)]
pub struct UpdateCard {
    pub id: String,
    pub path: String,
    pub sentence: Option<String>,
    pub diff: Option<String>,
    pub silenced: bool,
    pub seats: UpdateCardSeats,
}

fn update_action(label: &str, action: &str, primary: bool) -> Markup {
    let button = Button {
        button_type: true,
        size: Some(Size::Small),
        tone: primary.then_some(ButtonTone::Primary),
        ..Button::new(label)
    };
    let attr = DataSeat::new("data-update-action", Some(action.into())).expect("fixed data seat");
    seat(button.render(), &[attr])
}

impl Render for UpdateCard {
    fn render(&self) -> Markup {
        let sentence = html! {
            @if self.sentence.is_some() || !self.seats.sentence.is_empty() {
                (seat(html! { p class="ui-update-card__sentence" { (self.sentence.as_deref().unwrap_or("")) } }, &self.seats.sentence))
            }
        };
        let card = html! {
            article class="ui-update-card" data-state=(if self.silenced { "silenced" } else { "waiting" }) data-update-id=(&self.id) {
                div class="ui-update-card__head" {
                    div class="ui-update-card__meta" {
                        (seat(html! { h4 class="ui-update-card__path" { (&self.path) } }, &self.seats.path))
                    }
                    div class="ui-update-card__actions" {
                        @if self.silenced { (update_action("Review Again", "unsilence", false)) }
                        @else { (update_action("Keep Mine", "silence", false)) (update_action("Use New Version", "run", true)) }
                    }
                }
                @if let Some(diff) = &self.diff {
                    details class="ui-update-card__diff-disclosure" {
                        summary class="ui-update-card__diff-summary" { "View diff" }
                        (&sentence)
                        (seat(html! { pre class="ui-update-card__diff" tabindex="0" aria-label="Unified diff" {
                            @for (index, line) in diff.lines().enumerate() {
                                @if index > 0 { "\n" }
                                @let kind = if line.starts_with("+++") || line.starts_with("---") { "context" } else if line.starts_with('+') { "added" } else if line.starts_with('-') { "removed" } else { "context" };
                                span class=(format!("ui-update-card__line ui-update-card__line--{kind}")) { (line) }
                            }
                        } }, &self.seats.diff))
                    }
                } @else {
                    (&sentence)
                    p class="ui-update-card__diff-missing" { "Diff unavailable" }
                }
                (seat(html! { p class="ui-update-card__feedback" role="status" aria-live="polite" {} }, &self.seats.feedback))
            }
        };
        seat(card, &self.seats.card)
    }
}

/// A labelled list, with silenced files grouped after waiting files.
#[derive(Clone, Default)]
pub struct UpdateCards {
    pub label: String,
    pub cards: Vec<UpdateCard>,
}

impl Render for UpdateCards {
    fn render(&self) -> Markup {
        html! {
            section class="ui-update-cards" aria-label=(&self.label) {
                ul class="ui-update-cards__list" {
                    @for card in self.cards.iter().filter(|c| !c.silenced) { li class="ui-update-cards__item" { (card) } }
                }
                @if self.cards.iter().any(|c| c.silenced) {
                    h3 class="ui-update-cards__group" { "Kept Mine" }
                    ul class="ui-update-cards__list ui-update-cards__list--silenced" {
                        @for card in self.cards.iter().filter(|c| c.silenced) { li class="ui-update-cards__item" { (card) } }
                    }
                }
            }
        }
    }
}

/// The recorded outcome of an update run.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UpdateOutcomeTone {
    Ok,
    Failed,
    #[default]
    Unknown,
}

impl UpdateOutcomeTone {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }

    pub fn default_label(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Failed => "Failed",
            Self::Unknown => "Unknown",
        }
    }
}

/// An update outcome shown as a badge or a button with delegated seats.
#[derive(Clone, Default)]
pub struct UpdateOutcomePill {
    pub tone: UpdateOutcomeTone,
    pub label: Option<String>,
    pub title: Option<String>,
    pub interactive: bool,
    pub seats: Vec<DataSeat>,
}

impl Render for UpdateOutcomePill {
    fn render(&self) -> Markup {
        let label = self.label.as_deref().unwrap_or(self.tone.default_label());
        let title = self.title.as_deref();
        let content = html! {
            span class="ui-update-history__dot" aria-hidden="true" {}
            (label)
        };
        let pill = if self.interactive {
            html! {
                button type="button" class="ui-update-history__pill ui-update-history__pill--status"
                    data-tone=(self.tone.as_str()) title=[title] aria-label=[title] { (content) }
            }
        } else {
            html! {
                span class="ui-update-history__pill ui-update-history__pill--status"
                    data-tone=(self.tone.as_str()) title=[title] { (content) }
            }
        };
        seat(pill, &self.seats)
    }
}

/// A labelled, wrapping row of update outcomes.
#[derive(Clone, Default)]
pub struct UpdateOutcomeStrip {
    pub label: String,
    pub pills: Vec<UpdateOutcomePill>,
    pub seats: Vec<DataSeat>,
}

impl Render for UpdateOutcomeStrip {
    fn render(&self) -> Markup {
        seat(html! {
            div class="ui-update-history__strip" aria-label=(&self.label) {
                @for pill in &self.pills { (pill) }
            }
        }, &self.seats)
    }
}

fn update_history_copy_button(label: Option<&str>, seats: &[DataSeat]) -> Markup {
    let button = Button {
        button_type: true,
        tone: Some(ButtonTone::Secondary),
        size: Some(Size::Small),
        ..Button::new(label.unwrap_or("Copy"))
    };
    seat(button.render(), seats)
}

/// Borrowed data attributes for an optional failure diagnostic seat.
pub type Seats<'a> = &'a [DataSeat];

/// One failed module's diagnostics and a Copy control for the caller to bind.
#[derive(Clone, Default)]
pub struct UpdateHistoryFailure<'a> {
    pub module: Option<&'a str>,
    pub module_seats: Option<Seats<'a>>,
    pub summary: Option<&'a str>,
    pub summary_seats: Option<Seats<'a>>,
    pub detail: Option<&'a str>,
    pub detail_seats: Option<Seats<'a>>,
    pub details_container_seats: Option<Seats<'a>>,
    pub signal: String,
    pub copy_label: Option<String>,
    pub signal_seats: Vec<DataSeat>,
    pub copy_seats: Vec<DataSeat>,
    pub seats: Vec<DataSeat>,
}

impl Render for UpdateHistoryFailure<'_> {
    fn render(&self) -> Markup {
        let has_details = self.detail.is_some() || self.detail_seats.is_some();
        let has_summary = self.summary.is_some() || self.summary_seats.is_some();
        let signal_in_header = !has_details || !has_summary;
        seat(html! {
            div class="ui-update-history__failure" {
                div class="ui-update-history__failure-head" {
                    div class="ui-update-history__failure-description" {
                        @if self.module.is_some() || self.module_seats.is_some() {
                            (seat(html! { span class="ui-update-history__module" { (self.module.unwrap_or("")) } }, self.module_seats.unwrap_or(&[])))
                        }
                        @if has_summary {
                            (seat(html! { span class="ui-update-history__summary" { (self.summary.unwrap_or("")) } }, self.summary_seats.unwrap_or(&[])))
                        }
                        @if signal_in_header {
                            (seat(html! { code class="ui-update-history__signal" { (&self.signal) } }, &self.signal_seats))
                        }
                    }
                    (update_history_copy_button(self.copy_label.as_deref(), &self.copy_seats))
                }
                @if has_details {
                    (seat(html! {
                        details open class="ui-update-history__details" {
                            summary { "Technical details" }
                            (seat(html! { pre class="ui-update-history__detail-text" { (self.detail.unwrap_or("")) } }, self.detail_seats.unwrap_or(&[])))
                            @if !signal_in_header {
                                (seat(html! { code class="ui-update-history__signal" { (&self.signal) } }, &self.signal_seats))
                            }
                        }
                    }, self.details_container_seats.unwrap_or(&[])))
                }
            }
        }, &self.seats)
    }
}

/// Delegated seats for the run and its client-fillable parts.
#[derive(Clone, Default)]
pub struct UpdateRunItemSeats {
    pub item: Vec<DataSeat>,
    pub badges: Vec<DataSeat>,
    pub time: Vec<DataSeat>,
    pub meta: Vec<DataSeat>,
    pub failures: Vec<DataSeat>,
}

/// One recent update run, with optional module failures.
#[derive(Clone, Default)]
pub struct UpdateRunItem<'a> {
    pub tone: UpdateOutcomeTone,
    pub time: String,
    pub meta: String,
    pub selected: bool,
    pub extra_badges: Vec<String>,
    pub failures: Vec<UpdateHistoryFailure<'a>>,
    /// Leave the status pill for the caller to insert into a cloned row.
    pub omit_status_pill: bool,
    pub seats: UpdateRunItemSeats,
}

impl Render for UpdateRunItem<'_> {
    fn render(&self) -> Markup {
        seat(html! {
            li class="ui-update-history__item" data-tone=(self.tone.as_str()) aria-current=[self.selected.then_some("true")] {
                div class="ui-update-history__head" {
                    (seat(html! {
                        div class="ui-update-history__badges" {
                            @if !self.omit_status_pill {
                                (UpdateOutcomePill { tone: self.tone, interactive: false, ..UpdateOutcomePill::default() })
                            }
                            @for badge in &self.extra_badges {
                                span class="ui-update-history__pill" { (badge) }
                            }
                        }
                    }, &self.seats.badges))
                    (seat(html! { span class="ui-update-history__pill ui-update-history__time" { (&self.time) } }, &self.seats.time))
                }
                (seat(html! { p class="ui-update-history__meta" { (&self.meta) } }, &self.seats.meta))
                @if !self.failures.is_empty() || !self.seats.failures.is_empty() {
                    (seat(html! {
                        div class="ui-update-history__failures" {
                            @for failure in &self.failures { (failure) }
                        }
                    }, &self.seats.failures))
                }
            }
        }, &self.seats.item)
    }
}

/// Delegated seats for the receipt and its client-fillable parts.
#[derive(Clone, Default)]
pub struct UpdateReceiptItemSeats {
    pub item: Vec<DataSeat>,
    pub title: Vec<DataSeat>,
    pub time: Vec<DataSeat>,
    pub badges: Vec<DataSeat>,
    pub change: Vec<DataSeat>,
    pub detail: Vec<DataSeat>,
    pub actions: Vec<DataSeat>,
    pub copy: Vec<DataSeat>,
}

/// One module receipt in the update ledger.
#[derive(Clone, Default)]
pub struct UpdateReceiptItem {
    pub title: String,
    pub tone: UpdateOutcomeTone,
    pub time: String,
    pub change: String,
    pub details: Vec<String>,
    /// Show a Copy control with this label; seated controls default to "Copy".
    pub copy_label: Option<String>,
    /// Leave the status pill for the caller to insert into a cloned row.
    pub omit_status_pill: bool,
    pub seats: UpdateReceiptItemSeats,
}

impl Render for UpdateReceiptItem {
    fn render(&self) -> Markup {
        let empty_detail = (self.details.is_empty() && !self.seats.detail.is_empty()).then_some("");
        let details = self.details.iter().map(String::as_str).chain(empty_detail);
        let copy_label = self.copy_label.as_deref();
        seat(html! {
            li class="ui-update-history__item" data-tone=(self.tone.as_str()) {
                div class="ui-update-history__head" {
                    (seat(html! { strong class="ui-update-history__title" { (&self.title) } }, &self.seats.title))
                    (seat(html! { span class="ui-update-history__pill ui-update-history__time" { (&self.time) } }, &self.seats.time))
                }
                (seat(html! {
                    div class="ui-update-history__badges" {
                        @if !self.omit_status_pill {
                            (UpdateOutcomePill { tone: self.tone, interactive: false, ..UpdateOutcomePill::default() })
                        }
                        (seat(html! { span class="ui-update-history__pill" { (&self.change) } }, &self.seats.change))
                    }
                }, &self.seats.badges))
                @for detail in details {
                    (seat(html! { p class="ui-update-history__detail" { (detail) } }, &self.seats.detail))
                }
                @if copy_label.is_some() || !self.seats.actions.is_empty() || !self.seats.copy.is_empty() {
                    (seat(html! {
                        div class="ui-update-history__actions" {
                            (update_history_copy_button(copy_label, &self.seats.copy))
                        }
                    }, &self.seats.actions))
                }
            }
        }, &self.seats.item)
    }
}

/// A list of rendered update runs or module receipts.
#[derive(Clone, Default)]
pub struct UpdateHistoryList {
    pub ordered: bool,
    pub items: Vec<Markup>,
    pub seats: Vec<DataSeat>,
}

impl Render for UpdateHistoryList {
    fn render(&self) -> Markup {
        let list = if self.ordered {
            html! {
                ol class="ui-update-history__list" {
                    @for item in &self.items { (item) }
                }
            }
        } else {
            html! {
                ul class="ui-update-history__list" {
                    @for item in &self.items { (item) }
                }
            }
        };
        seat(list, &self.seats)
    }
}

/// The observed Safe mode state. An unknown state does not offer a change.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UpdateSafeMode {
    On,
    Off,
    #[default]
    Unknown,
}

impl UpdateSafeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
            Self::Unknown => "unknown",
        }
    }
}

/// An update module and its Enabled switch. Input seats bind to the checkbox.
#[derive(Clone, Default)]
pub struct UpdateModuleBubble {
    pub title: String,
    pub repo: Option<String>,
    pub summary: Option<String>,
    pub enabled: bool,
    pub disabled: bool,
    pub input_seats: Vec<DataSeat>,
    pub seats: Vec<DataSeat>,
}

impl Render for UpdateModuleBubble {
    fn render(&self) -> Markup {
        let enabled = Switch {
            label: "Enabled".into(),
            checked: self.enabled,
            disabled: self.disabled,
            seats: self.input_seats.clone(),
            ..Switch::default()
        };
        seat(html! {
            article class="ui-update-module-bubble" aria-label=(&self.title) {
                div class="ui-update-module-bubble__head" {
                    h4 class="ui-update-module-bubble__title" { (&self.title) }
                    @if let Some(repo) = &self.repo {
                        code class="ui-update-module-bubble__repo" title=(repo) { (repo) }
                    }
                }
                @if let Some(summary) = &self.summary {
                    p class="ui-update-module-bubble__summary" { (summary) }
                }
                (enabled)
            }
        }, &self.seats)
    }
}

fn update_modules_grid(bubbles: &[UpdateModuleBubble]) -> Markup {
    html! {
        div class="ui-update-modules__grid" {
            @for bubble in bubbles { (bubble) }
        }
    }
}

/// The modules outside the Safe mode breaker.
pub fn update_other_modules(bubbles: &[UpdateModuleBubble]) -> Markup {
    html! {
        section class="ui-update-modules__other" aria-label="Other modules" {
            h4 { "Other modules" }
            (update_modules_grid(bubbles))
        }
    }
}

/// The Safe mode switch, its information button and the core module grid.
#[derive(Clone, Default)]
pub struct UpdateSafeBreaker {
    pub mode: UpdateSafeMode,
    pub summary: String,
    pub bubbles: Vec<UpdateModuleBubble>,
    pub breaker_seats: Vec<DataSeat>,
    pub info_seats: Vec<DataSeat>,
    pub seats: Vec<DataSeat>,
}

impl Render for UpdateSafeBreaker {
    fn render(&self) -> Markup {
        let breaker = Switch {
            label: "Safe mode".into(),
            checked: self.mode == UpdateSafeMode::On,
            disabled: self.mode == UpdateSafeMode::Unknown,
            seats: self.breaker_seats.clone(),
            ..Switch::default()
        };
        let info = IconButton {
            icon: Icon::Text("ⓘ"),
            size: Size::Medium,
            shape: Shape::Circle,
            label: "Safe mode information".into(),
            disabled: false,
            ghost: true,
            danger: false,
            hx: Default::default(),
            seats: Vec::new(),
        };
        seat(html! {
            section class="ui-update-safe-breaker" data-safe-mode=(self.mode.as_str()) aria-label="Safe mode" {
                div class="ui-update-safe-breaker__bar" {
                    div class="ui-update-safe-breaker__controls" {
                        div class="ui-update-safe-breaker__control" { (breaker) }
                        span class="ui-update-safe-breaker__info" { (seat(info.render(), &self.info_seats)) }
                    }
                }
                p class="ui-update-safe-breaker__summary" { (&self.summary) }
                (update_modules_grid(&self.bubbles))
            }
        }, &self.seats)
    }
}

/// Delegated data seats for the update mode comparison and guide link.
#[derive(Clone, Default)]
pub struct UpdateModeDeltaSeats {
    pub root: Vec<DataSeat>,
    pub guide_wrap: Vec<DataSeat>,
    pub guide_link: Vec<DataSeat>,
}

/// A comparison of Safe mode and Developer mode, with an optional owner's guide.
#[derive(Clone, Default)]
pub struct UpdateModeDelta {
    pub manual_url: Option<String>,
    pub seats: UpdateModeDeltaSeats,
}

impl Render for UpdateModeDelta {
    fn render(&self) -> Markup {
        let has_url = self.manual_url.as_deref().is_some_and(|u| !u.is_empty());
        let has_seats = !self.seats.guide_wrap.is_empty() || !self.seats.guide_link.is_empty();
        seat(html! {
            div class="ui-update-mode-delta" {
                div class="ui-update-mode-delta__grid" {
                    section class="ui-update-mode-delta__card" data-mode="safe" {
                        div class="ui-update-mode-delta__head" {
                            h3 class="ui-update-mode-delta__title" { "Safe mode" }
                            (Badge { text: "Recommended".into(), tone: Some(BadgeTone::Success), pill: true, outline: true, ..Badge::default() })
                        }
                        ul class="ui-update-mode-delta__list" {
                            li { "Core updates follow a verified, tested set of releases." }
                            li { "Failed updates roll back automatically." }
                            li { "External packages wait 7 days after release." }
                        }
                    }
                    section class="ui-update-mode-delta__card" data-mode="developer" {
                        div class="ui-update-mode-delta__head" {
                            h3 class="ui-update-mode-delta__title" { "Developer mode" }
                            (Badge { text: "Advanced".into(), tone: Some(BadgeTone::Warning), pill: true, outline: true, ..Badge::default() })
                        }
                        ul class="ui-update-mode-delta__list" {
                            li { "Modules take their newest release right away." }
                            li { "Failed updates do not roll back automatically." }
                            li { "External packages update immediately." }
                        }
                    }
                }
                @if has_url || has_seats {
                    (seat(html! {
                        div class="ui-update-mode-delta__guide" hidden[!has_url] {
                            p class="ui-update-mode-delta__guide-note" { "Want the full breakdown and switching steps?" }
                            (crate::ux::LinkButton {
                                href: self.manual_url.as_deref().unwrap_or("#").into(),
                                text: "Read the owner's guide".into(),
                                tone: Some(ButtonTone::Secondary),
                                size: Some(Size::Small),
                                target: Some("_blank".into()),
                                rel: Some("noopener noreferrer".into()),
                                aria_label: Some("Open the Safe mode and Developer mode owner's guide in a new tab".into()),
                                seats: self.seats.guide_link.clone(),
                                ..crate::ux::LinkButton::default()
                            })
                        }
                    }, &self.seats.guide_wrap))
                }
            }
        }, &self.seats.root)
    }
}

/// An author-face colour role for a band of a scale strip.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScaleTone { Primary, Accent, Success, Warning, Error, Info, Muted }

impl ScaleTone {
    fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary", Self::Accent => "accent", Self::Success => "success",
            Self::Warning => "warning", Self::Error => "error", Self::Info => "info", Self::Muted => "muted",
        }
    }
}

/// Delegated data seats on a line chart and its live parts.
#[derive(Clone, Default)]
pub struct LineChartSeats {
    pub root: Vec<DataSeat>,
    pub meta: Vec<DataSeat>,
    pub svg: Vec<DataSeat>,
    pub empty: Vec<DataSeat>,
}

/// A zero-dependency, server-rendered line and area chart.
#[derive(Clone)]
pub struct LineChart {
    pub title: Cow<'static, str>,
    pub subtitle: Option<Cow<'static, str>>,
    pub label: Cow<'static, str>,
    pub unit: Cow<'static, str>,
    pub empty_text: Cow<'static, str>,
    pub points: Vec<f64>,
    pub x_start: Cow<'static, str>,
    pub x_mid: Cow<'static, str>,
    pub x_end: Cow<'static, str>,
    pub tone: ScaleTone,
    pub seats: LineChartSeats,
}

impl Default for LineChart {
    fn default() -> Self {
        Self {
            title: "Power history".into(), subtitle: None, label: "Power history".into(),
            unit: "W".into(), empty_text: "Waiting for power samples...".into(),
            points: Vec::new(), x_start: "-60s".into(), x_mid: "-30s".into(),
            x_end: "now".into(), tone: ScaleTone::Accent, seats: LineChartSeats::default(),
        }
    }
}

impl Render for LineChart {
    fn render(&self) -> Markup {
        let points: Vec<f64> = self.points.iter().copied().filter(|v| v.is_finite()).collect();
        let ready = points.len() >= 2;
        let mut line = String::new();
        let mut area = String::new();
        let mut dot_x = String::new();
        let mut dot_y = String::new();
        let mut min_label = "—".to_string();
        let mut max_label = "—".to_string();
        let mut meta = "—".to_string();
        if ready {
            let min = points.iter().copied().fold(f64::INFINITY, f64::min);
            let max = points.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            // Scale before subtracting, so even very large finite values cannot
            // overflow the span or lose a minimum pad to floating-point rounding.
            let scale = min.abs().max(max.abs()).max(1.0);
            let scaled_min = min / scale;
            let scaled_max = max / scale;
            let pad = ((scaled_max - scaled_min) * 0.15).max(1.0 / scale).max(1e-12);
            let low = if min >= 0.0 { (scaled_min - pad).max(0.0) } else { scaled_min - pad };
            let high = scaled_max + pad;
            for (i, value) in points.iter().enumerate() {
                let x = i as f64 * 360.0 / (points.len() - 1) as f64;
                let y = 120.0 - (value / scale - low) / (high - low) * 120.0;
                dot_x = format!("{x:.3}");
                dot_y = format!("{y:.3}");
                if !line.is_empty() { line.push(' '); }
                line.push_str(&format!("{} {dot_x},{dot_y}", if i == 0 { "M" } else { "L" }));
            }
            area = format!("{line} L 360,120 L 0,120 Z");
            min_label = format!("{min:.1}");
            max_label = format!("{max:.1}");
            meta = if self.unit.is_empty() { format!("{min_label}–{max_label}") } else { format!("{min_label}–{max_label} {}", self.unit) };
        }
        seat(html! {
            div class="ui-line-chart" data-ui-line-chart data-tone=(self.tone.as_str()) data-unit=(&self.unit) {
                div class="ui-line-chart__head" {
                    span class="ui-line-chart__title" { (&self.title) }
                    @if let Some(subtitle) = &self.subtitle { span class="ui-line-chart__subtitle" { (subtitle) } }
                    (seat(html! { span class="ui-line-chart__meta" data-ui-line-chart-meta { (meta) } }, &self.seats.meta))
                }
                div class="ui-line-chart__plot" {
                    div class="ui-line-chart__yaxis" aria-hidden="true" {
                        span data-ui-line-chart-max { (max_label) }
                        span data-ui-line-chart-min { (min_label) }
                    }
                    (seat(html! {
                        svg class="ui-line-chart__svg" viewBox="0 0 360 120" preserveAspectRatio="none" role="img" aria-label=(&self.label) data-ui-line-chart-svg hidden[!ready] {
                            @for y in [20, 60, 100] { line class="ui-line-chart__grid" x1="0" x2="360" y1=(y) y2=(y) vector-effect="non-scaling-stroke" {} }
                            path class="ui-line-chart__area" data-ui-line-chart-area d=(area) {}
                            path class="ui-line-chart__line" data-ui-line-chart-line vector-effect="non-scaling-stroke" d=(line) {}
                            circle class="ui-line-chart__dot" data-ui-line-chart-dot r="3.5" cx=(dot_x) cy=(dot_y) hidden[!ready] {}
                        }
                    }, &self.seats.svg))
                    (seat(html! { p class="ui-line-chart__empty" data-ui-line-chart-empty hidden[ready] { (&self.empty_text) } }, &self.seats.empty))
                }
                div class="ui-line-chart__xaxis" aria-hidden="true" {
                    span data-ui-line-chart-x-start { (&self.x_start) }
                    span data-ui-line-chart-x-mid { (&self.x_mid) }
                    span data-ui-line-chart-x-end { (&self.x_end) }
                }
            }
        }, &self.seats.root)
    }
}

/// Seats on one band's visible body, optional inside text, and caption.
#[derive(Clone, Default)]
pub struct ScaleBandSeats {
    pub band: Vec<DataSeat>,
    pub inside: Vec<DataSeat>,
    /// The legend's range text, for a face that writes its own units.
    pub range: Vec<DataSeat>,
    pub caption: Vec<DataSeat>,
}

/// A band occupies inclusive integer units, and may leave a gap to its neighbours.
#[derive(Clone, Default)]
pub struct ScaleBand {
    pub id: String,
    pub name: String,
    pub first: i64,
    pub last: i64,
    pub tone: Option<ScaleTone>,
    pub inside: Option<String>,
    pub caption: Option<String>,
    pub seats: ScaleBandSeats,
}

/// A labelled tick at an integer unit of the whole.
#[derive(Clone, Default)]
pub struct ScaleMark {
    pub unit: i64,
    pub label: String,
}

/// A whole drawn to scale as bands, with an independent layer of ticks.
#[derive(Clone, Default)]
pub struct ScaleStrip {
    pub label: String,
    pub first: i64,
    pub last: i64,
    pub bands: Vec<ScaleBand>,
    pub marks: Vec<ScaleMark>,
    pub seats: Vec<DataSeat>,
    pub marks_seats: Vec<DataSeat>,
}

impl Render for ScaleStrip {
    fn render(&self) -> Markup {
        let size = (i128::from(self.last) - i128::from(self.first) + 1).max(1);
        let scale = format!("--scale-origin:{};--scale-size:{}", self.first, size);
        let figure = html! {
            figure class="ui-scale-strip" style=(scale) {
                div class="ui-scale-strip__track" {
                    @for band in &self.bands {
                        @let position = format!("--scale-first:{};--scale-last:{}", band.first, band.last);
                        (seat(html! {
                            div class="ui-scale-strip__band" data-scale-band=(&band.id) data-tone=[band.tone.map(ScaleTone::as_str)] style=(position) {
                                span class="ui-scale-strip__band-name" { (&band.name) }
                                @if band.inside.is_some() || !band.seats.inside.is_empty() {
                                    (seat(html! { span class="ui-scale-strip__inside" { (band.inside.as_deref().unwrap_or("")) } }, &band.seats.inside))
                                }
                            }
                        }, &band.seats.band))
                    }
                    (seat(html! {
                        div class="ui-scale-strip__marks" {
                            @for mark in &self.marks {
                                span class="ui-scale-strip__mark" style=(format!("--scale-unit:{}", mark.unit)) role="img" aria-label=(&mark.label) title=(&mark.label) {}
                            }
                        }
                    }, &self.marks_seats))
                }
                figcaption class="ui-scale-strip__captions" {
                    span class="ui-scale-strip__label" { (&self.label) }
                    @for band in &self.bands {
                        div class="ui-scale-strip__legend" data-tone=[band.tone.map(ScaleTone::as_str)] {
                            span class="ui-scale-strip__name" { (&band.name) }
                            " " (seat(html! { span class="ui-scale-strip__range" { (band.first) "–" (band.last) } }, &band.seats.range))
                            @if band.caption.is_some() || !band.seats.caption.is_empty() {
                                (seat(html! { span class="ui-scale-strip__caption" { (band.caption.as_deref().unwrap_or("")) } }, &band.seats.caption))
                            }
                        }
                    }
                }
            }
        };
        seat(figure, &self.seats)
    }
}

/// The presentation state of a usage bar.
#[derive(Clone, Copy, Default)]
pub enum UsageBarState { #[default] Filled, Empty, Total }

/// Delegated seats on a usage bar and its readings.
#[derive(Clone, Default)]
pub struct UsageBarSeats {
    pub bar: Vec<DataSeat>,
    pub name: Vec<DataSeat>,
    pub reading: Vec<DataSeat>,
    pub meter: Vec<DataSeat>,
    pub detail: Vec<DataSeat>,
}

/// One tagged native meter with an optional detail and action.
#[derive(Clone, Default)]
pub struct UsageBar {
    pub tag: String,
    pub name: String,
    pub reading: String,
    pub value: u32,
    pub max: u32,
    pub detail: Option<String>,
    pub state: UsageBarState,
    pub action: Option<Button>,
    pub seats: UsageBarSeats,
}

impl Render for UsageBar {
    fn render(&self) -> Markup {
        let max = self.max.max(1);
        let state = match self.state { UsageBarState::Filled => "filled", UsageBarState::Empty => "empty", UsageBarState::Total => "total" };
        let action = self.action.as_ref().map(|button| { let mut button = button.clone(); button.button_type = true; button });
        let bar = html! {
            li class="ui-usage-bar" data-state=(state) {
                span class="ui-usage-bar__tag" { (&self.tag) }
                div class="ui-usage-bar__body" {
                    div class="ui-usage-bar__head" {
                        (seat(html! { span class="ui-usage-bar__name" { (&self.name) } }, &self.seats.name))
                        (seat(html! { span class="ui-usage-bar__reading" { (&self.reading) } }, &self.seats.reading))
                    }
                    (seat(html! { meter class="ui-usage-bar__meter" min="0" max=(max) value=(self.value.min(max)) aria-label=(&self.tag) {} }, &self.seats.meter))
                    @if self.detail.is_some() || !self.seats.detail.is_empty() {
                        (seat(html! { span class="ui-usage-bar__detail" { (self.detail.as_deref().unwrap_or("")) } }, &self.seats.detail))
                    }
                }
                @if let Some(button) = &action { (button) }
            }
        };
        seat(bar, &self.seats.bar)
    }
}

/// A labelled list of usage bars.
#[derive(Clone, Default)]
pub struct UsageBars {
    pub label: String,
    pub bars: Vec<UsageBar>,
}

impl Render for UsageBars {
    fn render(&self) -> Markup {
        html! { ul class="ui-usage-bars" aria-label=(&self.label) { @for bar in &self.bars { (bar) } } }
    }
}

/// The visual state of a block gauge cell.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BlockGaugeState {
    Held,
    #[default]
    Free,
    Ghost,
    Released,
    Over,
}

impl BlockGaugeState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Held => "held",
            Self::Free => "free",
            Self::Ghost => "ghost",
            Self::Released => "released",
            Self::Over => "over",
        }
    }
}

/// One block, or one excess block when appended with state `Over`.
#[derive(Clone, Default)]
pub struct BlockGaugeCell {
    pub tone: Option<ScaleTone>,
    pub state: BlockGaugeState,
    /// Reserve an excess cell without showing it until it is needed.
    pub hidden: bool,
    pub seats: Vec<DataSeat>,
    /// When a ghost reuses this block, show its release without adding a grid cell.
    pub released_tone: Option<ScaleTone>,
    /// Nonempty seats reserve the release mark even without a `data-tone`.
    pub release_seats: Vec<DataSeat>,
}

/// Delegated seats on the gauge and its readings. Cells carry their own seats.
#[derive(Clone, Default)]
pub struct BlockGaugeSeats {
    pub gauge: Vec<DataSeat>,
    pub reading: Vec<DataSeat>,
    pub preview: Vec<DataSeat>,
}

/// A labelled graphic with one cell per block and the face's own reading.
#[derive(Clone, Default)]
pub struct BlockGauge {
    /// The accessible name, including the reading and any current preview.
    pub label: String,
    pub name: String,
    pub reading: String,
    /// The preview line, which the face can update through `data-preview`.
    pub preview: Option<String>,
    /// Physical blocks in display order, followed by any excess blocks.
    pub cells: Vec<BlockGaugeCell>,
    pub seats: BlockGaugeSeats,
}

impl Render for BlockGauge {
    fn render(&self) -> Markup {
        let gauge = html! {
            div class="ui-block-gauge" role="img" aria-label=(&self.label) {
                div class="ui-block-gauge__head" {
                    span class="ui-block-gauge__name" { (&self.name) }
                    (seat(html! { span class="ui-block-gauge__reading" { (&self.reading) } }, &self.seats.reading))
                }
                div class="ui-block-gauge__cells" aria-hidden="true" {
                    @for cell in &self.cells {
                        (seat(html! {
                            span class="ui-block-gauge__cell" data-tone=[cell.tone.map(ScaleTone::as_str)] data-state=(cell.state.as_str()) hidden[cell.hidden] {
                                @if cell.released_tone.is_some() || !cell.release_seats.is_empty() {
                                    (seat(html! {
                                        span class="ui-block-gauge__release" data-tone=[cell.released_tone.map(ScaleTone::as_str)] data-state="released" {}
                                    }, &cell.release_seats))
                                }
                            }
                        }, &cell.seats))
                    }
                }
                (seat(html! {
                    div class="ui-block-gauge__preview" data-preview=(self.preview.as_deref().unwrap_or("")) {}
                }, &self.seats.preview))
            }
        };
        seat(gauge, &self.seats.gauge)
    }
}

/// The presentation state of one continuous segment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SegmentedBarState {
    #[default]
    Held,
    System,
    Ghost,
    Over,
    Free,
}

impl SegmentedBarState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Held => "held",
            Self::System => "system",
            Self::Ghost => "ghost",
            Self::Over => "over",
            Self::Free => "free",
        }
    }
}

/// One segment and its legend entry. The caller supplies the scale and display order.
#[derive(Clone, Default)]
pub struct SegmentedBarSegment {
    pub id: String,
    pub label: String,
    pub reading: Option<String>,
    /// Percentage points of capacity (e.g. `12.5`), clamped to 0–100 for drawing.
    /// A single `Over` segment marks excess at the track's end without rescaling capacity.
    pub pct: f64,
    pub tone: Option<ScaleTone>,
    pub state: SegmentedBarState,
    pub source_tag: Option<String>,
    /// Hide both the track segment and its legend entry, but keep them mounted.
    pub hidden: bool,
    /// Delegated attributes on the track segment, for example to update `--seg-pct`.
    pub seats: Vec<DataSeat>,
}

/// Delegated attributes for a continuous bar and its parts.
#[derive(Clone, Default)]
pub struct SegmentedBarSeats {
    pub bar: Vec<DataSeat>,
    pub reading: Vec<DataSeat>,
    pub track: Vec<DataSeat>,
    pub legend: Vec<DataSeat>,
    pub preview: Vec<DataSeat>,
}

/// A continuous, labelled capacity bar with a legend and optional preview caption.
#[derive(Clone, Default)]
pub struct SegmentedBar {
    /// The accessible name, including the reading, breakdown and any current preview.
    pub label: String,
    pub name: String,
    pub reading: String,
    pub preview: Option<String>,
    pub segments: Vec<SegmentedBarSegment>,
    pub seats: SegmentedBarSeats,
}

impl Render for SegmentedBar {
    fn render(&self) -> Markup {
        let bar = html! {
            div class="ui-segmented-bar" role="img" aria-label=(&self.label) {
                div class="ui-segmented-bar__head" {
                    span class="ui-segmented-bar__name" { (&self.name) }
                    (seat(html! { span class="ui-segmented-bar__reading" { (&self.reading) } }, &self.seats.reading))
                }
                (seat(html! {
                    div class="ui-segmented-bar__track" aria-hidden="true" {
                        @for seg in &self.segments {
                            @let pct = if seg.pct.is_finite() { seg.pct.clamp(0.0, 100.0) } else { 0.0 };
                            (seat(html! {
                                span class="ui-segmented-bar__seg" data-seg-id=(&seg.id)
                                    data-tone=[seg.tone.map(ScaleTone::as_str)] data-state=(seg.state.as_str())
                                    style=(format!("--seg-pct:{pct}%")) hidden[seg.hidden] {}
                            }, &seg.seats))
                        }
                    }
                }, &self.seats.track))
                (seat(html! {
                    div class="ui-segmented-bar__legend" {
                        @for seg in &self.segments {
                            span class="ui-segmented-bar__entry" data-legend-seg-id=(&seg.id) hidden[seg.hidden] {
                                span class="ui-segmented-bar__swatch" data-tone=[seg.tone.map(ScaleTone::as_str)]
                                    data-state=(seg.state.as_str()) aria-hidden="true" {}
                                span { (&seg.label) }
                                @if let Some(reading) = &seg.reading {
                                    span class="ui-segmented-bar__segment-reading" { (reading) }
                                }
                                @if let Some(tag) = &seg.source_tag {
                                    span class="ui-segmented-bar__source" data-source=(tag) { (tag) }
                                }
                            }
                        }
                    }
                }, &self.seats.legend))
                (seat(html! {
                    div class="ui-segmented-bar__preview" data-preview=(self.preview.as_deref().unwrap_or("")) {}
                }, &self.seats.preview))
            }
        };
        seat(bar, &self.seats.bar)
    }
}

/// The scale strip's legend swatch, always paired with a role word.
#[derive(Clone)]
pub struct RoleMark {
    pub tone: ScaleTone,
    pub word: String,
}

impl RoleMark {
    pub fn new(tone: ScaleTone, word: impl Into<String>) -> Self {
        Self { tone, word: word.into() }
    }
}

impl Render for RoleMark {
    fn render(&self) -> Markup {
        if self.word.trim().is_empty() {
            return html! {};
        }
        html! {
            span class="ui-role-mark ui-scale-strip__name" data-tone=(self.tone.as_str()) {
                (&self.word)
            }
        }
    }
}

/// An on-demand set of explanations, opened by data-explain-cards-open.
/// A view names each target with data-explain-part.
#[derive(Clone)]
pub struct ExplainCards {
    pub name: String,
    pub cards: Vec<crate::explain::Card>,
}

impl Render for ExplainCards {
    fn render(&self) -> Markup {
        if self.name.trim().is_empty() || self.cards.iter().filter(|card| card.has_pointer()).count() > 1 {
            crate::explain::report_card_set("invalid-card-set");
            return html! {};
        }
        html! {
            dialog data-explain-cards=(&self.name) aria-label="Explanations of this view" {
                button type="button" data-explain-cards-close { "Close" }
                ol data-explain-cards-list {
                    @for (index, card) in self.cards.iter().enumerate() { (card.render_numbered(index + 1)) }
                }
            }
        }
    }
}

/// Delegated seats for each part of a [`FieldHelp`] disclosure.
#[derive(Clone, Default)]
pub struct FieldHelpSeats {
    pub root: Vec<DataSeat>,
    pub summary: Vec<DataSeat>,
    pub body: Vec<DataSeat>,
    pub description: Vec<DataSeat>,
    pub declared: Vec<DataSeat>,
    pub primitive_meaning: Vec<DataSeat>,
    pub change_cost: Vec<DataSeat>,
    pub warning: Vec<DataSeat>,
}

/// Compact native `<details>` field-help disclosure (`?`) plus an optional
/// always-visible warning note.
#[derive(Clone, Default)]
pub struct FieldHelp {
    pub id: Option<String>,
    pub aria_label: Option<String>,
    pub open: bool,
    pub description: Option<String>,
    pub declared: Option<String>,
    pub primitive_meaning: Option<String>,
    pub change_cost: Option<String>,
    pub warning: Option<String>,
    pub seats: FieldHelpSeats,
}

impl FieldHelp {
    /// Render the optional always-visible warning note as a sibling outside `<details>`.
    pub fn render_warning(&self) -> Markup {
        if self.warning.is_some() || !self.seats.warning.is_empty() {
            seat(
                html! {
                    p class="ui-field-warning" role="note" {
                        (self.warning.as_deref().unwrap_or(""))
                    }
                },
                &self.seats.warning,
            )
        } else {
            html! {}
        }
    }
}

impl Render for FieldHelp {
    fn render(&self) -> Markup {
        let aria_label = self.aria_label.as_deref().unwrap_or("More information");
        let show_description = self.description.is_some() || !self.seats.description.is_empty();
        let show_declared = self.declared.is_some() || !self.seats.declared.is_empty();
        let show_primitive =
            self.primitive_meaning.is_some() || !self.seats.primitive_meaning.is_empty();
        let show_cost = self.change_cost.is_some() || !self.seats.change_cost.is_empty();

        let summary = seat(
            html! {
                summary class="ui-field-help__toggle" aria-label=(aria_label) { "?" }
            },
            &self.seats.summary,
        );
        let body = seat(
            html! {
                div class="ui-field-help__body" {
                    @if show_description {
                        (seat(html! {
                            p class="ui-field-help__description" {
                                (self.description.as_deref().unwrap_or(""))
                            }
                        }, &self.seats.description))
                    }
                    @if show_declared {
                        (seat(html! {
                            p class="ui-field-help__declared" {
                                (self.declared.as_deref().unwrap_or(""))
                            }
                        }, &self.seats.declared))
                    }
                    @if show_primitive {
                        (seat(html! {
                            p class="ui-field-help__primitive" {
                                (self.primitive_meaning.as_deref().unwrap_or(""))
                            }
                        }, &self.seats.primitive_meaning))
                    }
                    @if show_cost {
                        (seat(html! {
                            p class="ui-field-help__cost" {
                                (self.change_cost.as_deref().unwrap_or(""))
                            }
                        }, &self.seats.change_cost))
                    }
                }
            },
            &self.seats.body,
        );
        let root = html! {
            details class="ui-field-help" id=[self.id.as_deref()] open[self.open] {
                (summary)
                (body)
            }
        };
        seat(root, &self.seats.root)
    }
}

/// A form field pairing a `<label>` (or `<span>`) with a sibling [`FieldHelp`]
/// disclosure, the rendered control, and any always-visible warning note.
#[derive(Clone, Default)]
pub struct FieldWithHelp {
    pub label: String,
    pub label_for: Option<String>,
    pub help: FieldHelp,
    pub control: Markup,
    pub seats: Vec<DataSeat>,
}

impl Render for FieldWithHelp {
    fn render(&self) -> Markup {
        let root = html! {
            div class="ui-field" {
                div class="ui-field-head" {
                    @if let Some(label_for) = self.label_for.as_deref() {
                        label class="ui-field-head__label" for=(label_for) { (&self.label) }
                    } @else {
                        span class="ui-field-head__label" { (&self.label) }
                    }
                    (&self.help)
                }
                (&self.control)
                (self.help.render_warning())
            }
        };
        seat(root, &self.seats)
    }
}

/// Delegated seats for each part of a [`RangeField`].
#[derive(Clone, Default)]
pub struct RangeFieldSeats {
    pub root: Vec<DataSeat>,
    pub slider: Vec<DataSeat>,
    pub input: Vec<DataSeat>,
    pub reset: Vec<DataSeat>,
    pub min_label: Vec<DataSeat>,
    pub max_label: Vec<DataSeat>,
    pub ceiling_label: Vec<DataSeat>,
    pub hint: Vec<DataSeat>,
}

/// A labelled slider composed with a compact numeric input, optional ceiling
/// marker and overflow band, endpoint captions, reset button, and hint line.
#[derive(Clone, Default)]
pub struct RangeField {
    pub label: String,
    pub slider: crate::ux::Slider,
    pub input: crate::ux::Input,
    pub min_label: Option<String>,
    pub max_label: Option<String>,
    /// Optional 0..=100 percentage placing `--slider-ceiling-pct`, the ceiling
    /// marker, and the overflow band. Omitted from `style` when `None`,
    /// non-finite, or `>= 100`; marker nodes still render when `ceiling_label`
    /// or `seats.ceiling_label` is present so dynamic templates can reveal them
    /// by setting `--slider-ceiling-pct` at runtime.
    pub ceiling_pct: Option<f64>,
    pub ceiling_label: Option<String>,
    pub reset_label: Option<String>,
    pub reset_hidden: bool,
    pub hint: Option<String>,
    pub help: Option<FieldHelp>,
    pub seats: RangeFieldSeats,
}

impl Render for RangeField {
    fn render(&self) -> Markup {
        let mut slider = self.slider.clone();
        if slider.aria_label.is_none() && !self.label.is_empty() {
            slider.aria_label = Some(self.label.clone());
        }
        slider.input_seats.extend(self.seats.slider.iter().cloned());

        let mut input = self.input.clone();
        input.compact = true;
        if input.kind.is_none() {
            input.kind = Some("number".into());
        }
        if input.aria_label.is_none() && input.label.is_none() && !self.label.is_empty() {
            input.aria_label = Some(format!("{} value", self.label));
        }
        input.seats.extend(self.seats.input.iter().cloned());

        let ceiling_pct = self
            .ceiling_pct
            .filter(|pct| pct.is_finite() && *pct < 100.0)
            .map(|pct| pct.clamp(0.0, 100.0));
        let ceiling_style = ceiling_pct.map(|pct| {
            let formatted = format!("{pct:.4}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string();
            format!("--slider-ceiling-pct:{formatted}%")
        });

        let show_min = self.min_label.is_some() || !self.seats.min_label.is_empty();
        let show_ceiling_label =
            self.ceiling_label.is_some() || !self.seats.ceiling_label.is_empty();
        let show_max = self.max_label.is_some() || !self.seats.max_label.is_empty();
        let show_labels = show_min || show_ceiling_label || show_max;

        let show_reset = self.reset_label.is_some() || !self.seats.reset.is_empty();
        let show_hint = self.hint.is_some() || !self.seats.hint.is_empty();
        let show_actions = show_reset || show_hint;

        let reset_markup = show_reset.then(|| {
            let mut rendered = crate::ux::Button {
                text: self.reset_label.clone().unwrap_or_default(),
                tone: Some(crate::ux::ButtonTone::Secondary),
                size: Some(crate::ux::Size::Small),
                button_type: true,
                seats: self.seats.reset.clone(),
                ..crate::ux::Button::default()
            }
            .render();
            if self.reset_hidden {
                if let Some(at) = rendered.0.find('>') {
                    rendered.0.insert_str(at, " hidden");
                }
            }
            rendered
        });

        let root = html! {
            div class="ui-range-field" style=[ceiling_style.as_deref()] {
                div class="ui-range-field__head" {
                    @if let Some(help) = &self.help {
                        div class="ui-field-head" {
                            @if let Some(input_id) = input.id.as_deref() {
                                label class="ui-range-field__label ui-field-head__label" for=(input_id) { (&self.label) }
                            } @else {
                                span class="ui-range-field__label ui-field-head__label" { (&self.label) }
                            }
                            (help)
                        }
                    } @else if let Some(input_id) = input.id.as_deref() {
                        label class="ui-range-field__label" for=(input_id) { (&self.label) }
                    } @else {
                        span class="ui-range-field__label" { (&self.label) }
                    }
                    (input)
                }
                div class="ui-range-field__track" {
                    (slider)
                    @if ceiling_pct.is_some() || show_ceiling_label {
                        div class="ui-slider__overflow" aria-hidden="true" {}
                        div class="ui-slider__ceiling" aria-hidden="true" {}
                    }
                }
                @if show_labels {
                    div class="ui-range-field__labels" {
                        @if show_min {
                            (seat(html! {
                                span class="ui-range-field__min" { (self.min_label.as_deref().unwrap_or("")) }
                            }, &self.seats.min_label))
                        }
                        @if show_ceiling_label {
                            (seat(html! {
                                span class="ui-range-field__ceiling-label" hidden[ceiling_pct.is_none() && self.ceiling_label.is_none()] {
                                    (self.ceiling_label.as_deref().unwrap_or(""))
                                }
                            }, &self.seats.ceiling_label))
                        }
                        @if show_max {
                            (seat(html! {
                                span class="ui-range-field__max" { (self.max_label.as_deref().unwrap_or("")) }
                            }, &self.seats.max_label))
                        }
                    }
                }
                @if show_actions {
                    div class="ui-range-field__actions" {
                        @if let Some(reset) = reset_markup {
                            (reset)
                        }
                        @if show_hint {
                            (seat(html! {
                                p class="ui-range-field__hint" role="status" aria-live="polite" {
                                    (self.hint.as_deref().unwrap_or(""))
                                }
                            }, &self.seats.hint))
                        }
                    }
                }
                @if let Some(help) = &self.help {
                    (help.render_warning())
                }
            }
        };
        seat(root, &self.seats.root)
    }
}
