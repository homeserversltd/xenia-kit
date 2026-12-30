//! Typed library markup. Text and attributes are escaped by maud.
use maud::{html, Markup, Render};

use crate::fragment::{seat, DataSeat};

/// A small portal service key with optional caller-owned data seats.
#[derive(Clone, Debug)]
pub struct NestedButton {
    pub label: String,
    pub title: String,
    pub disabled: bool,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl Render for NestedButton {
    fn render(&self) -> Markup {
        crate::fragment::seat(html! { button type="button" class="ui-nested-button" title=(&self.title) disabled[self.disabled] { (&self.label) } }, &self.seats)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Swap {
    InnerHtml,
    OuterHtml,
    BeforeBegin,
    AfterBegin,
    BeforeEnd,
    AfterEnd,
    Delete,
    None,
}
impl Swap {
    fn name(self) -> &'static str {
        match self {
            Self::InnerHtml => "innerHTML",
            Self::OuterHtml => "outerHTML",
            Self::BeforeBegin => "beforebegin",
            Self::AfterBegin => "afterbegin",
            Self::BeforeEnd => "beforeend",
            Self::AfterEnd => "afterend",
            Self::Delete => "delete",
            Self::None => "none",
        }
    }
}
#[derive(Clone, Default, Debug)]
pub struct Hx {
    pub get: Option<String>,
    pub post: Option<String>,
    pub target: Option<String>,
    pub swap: Option<Swap>,
    pub trigger: Option<String>,
    pub vals: Option<String>,
    pub include: Option<String>,
    pub confirm: Option<String>,
    pub indicator: Option<String>,
    pub disabled_elt: Option<String>,
}
impl Hx {
    fn attributes(&self) -> String {
        let mut attrs = String::new();
        for (key, value) in [
            ("hx-get", self.get.as_deref()),
            ("hx-post", self.post.as_deref()),
            ("hx-target", self.target.as_deref()),
            ("hx-swap", self.swap.map(Swap::name)),
            ("hx-trigger", self.trigger.as_deref()),
            ("hx-vals", self.vals.as_deref()),
            ("hx-include", self.include.as_deref()),
            ("hx-confirm", self.confirm.as_deref()),
            ("hx-indicator", self.indicator.as_deref()),
            ("hx-disabled-elt", self.disabled_elt.as_deref()),
        ] {
            if let Some(value) = value {
                attrs.push_str(&format!(" {key}=\"{}\"", html! {(value)}.0));
            }
        }
        attrs
    }

    fn apply_at(&self, mut markup: Markup, tag: Option<&str>) -> Markup {
        let attrs = self.attributes();
        if !attrs.is_empty() {
            let at = if let Some(tag) = tag {
                let marker = format!("<{tag}");
                let start = markup.0.match_indices(&marker).find_map(|(start, _)| {
                    let boundary = markup.0.as_bytes().get(start + marker.len())?;
                    (boundary.is_ascii_whitespace() || matches!(*boundary, b'>' | b'/'))
                        .then_some(start)
                });
                start.and_then(|start| markup.0[start..].find('>').map(|end| start + end))
            } else {
                markup.0.find('>')
            };
            if let Some(at) = at {
                let at = if markup.0[..at].ends_with('/') { at - 1 } else { at };
                markup.0.insert_str(at, &attrs);
            }
        }
        markup
    }

    pub(crate) fn apply(&self, markup: Markup) -> Markup {
        self.apply_at(markup, None)
    }

    pub(crate) fn apply_to_control(&self, markup: Markup, tag: &str) -> Markup {
        self.apply_at(markup, Some(tag))
    }
}

#[derive(Clone, Default)]
pub struct Form {
    pub method_post: bool,
    pub action: Option<String>,
    pub autocomplete: Option<String>,
    /// An optional layout class on the form element.
    pub class: Option<String>,
    pub hx: Hx,
    pub body: Markup,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl Form {
    /// Render a form that closes its dialog on submit without sending a request.
    /// A submit button outside the form can target `id` via [`Button::form`].
    pub fn render_dialog(id: &str, body: Markup) -> Markup {
        Self { body, ..Self::default() }.render_form(Some(id), "dialog")
    }

    fn render_form(&self, id: Option<&str>, method: &str) -> Markup {
        let form = html! {
            form id=[id] method=(method) class=[self.class.as_deref()]
                action=[self.action.as_deref()] autocomplete=[self.autocomplete.as_deref()] {
                (&self.body)
            }
        };
        self.hx.apply(crate::fragment::seat(form, &self.seats))
    }
}
impl Render for Form {
    fn render(&self) -> Markup {
        self.render_form(None, if self.method_post { "post" } else { "get" })
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Size {
    Small,
    Medium,
    Large,
}
impl Size {
    fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Tone {
    Primary,
    Secondary,
    Success,
    Warning,
    Danger,
    Info,
}
impl Tone {
    fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}
impl ToastKind {
    fn name(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ToastTimeout(u64);
impl ToastTimeout {
    // Keep Toast's public Option field: None still means the default lifetime.
    const PERSISTENT: Self = Self(0);

    pub fn new(milliseconds: u64) -> Result<Self, String> {
        if !(1..=2_147_483_647).contains(&milliseconds) {
            return Err("toast timeout must be between 1 and 2147483647 milliseconds".into());
        }
        Ok(Self(milliseconds))
    }

    /// Returns zero only for the timeout of a persistent request.
    pub fn milliseconds(self) -> u64 {
        self.0
    }
}
#[derive(Clone, Debug)]
pub struct Toast {
    pub kind: ToastKind,
    pub message: String,
    pub timeout: Option<ToastTimeout>,
}
impl Toast {
    pub fn new(kind: ToastKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            timeout: None,
        }
    }

    pub fn with_timeout(mut self, timeout: ToastTimeout) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Build an out-of-band toast request with no automatic dismissal.
    pub fn persistent(kind: ToastKind, message: impl Into<String>) -> Self {
        Self::new(kind, message).with_timeout(ToastTimeout::PERSISTENT)
    }
}
impl Render for Toast {
    fn render(&self) -> Markup {
        if self.message.is_empty() {
            return html! {};
        }
        let milliseconds = self.timeout.map(ToastTimeout::milliseconds);
        html! {
            div hx-swap-oob="beforeend:[data-coronatio-toast-stack]" {
                span hidden data-coronatio-toast-request data-toast-kind=(self.kind.name())
                    data-toast-timeout-ms=[milliseconds.filter(|ms| *ms != 0)]
                    data-toast-persistent=[(milliseconds == Some(0)).then_some("")] {
                    (&self.message)
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum ButtonTone {
    Primary,
    Secondary,
    Accent,
    Success,
    Warning,
    Danger,
}
impl ButtonTone {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum EditableSize {
    Small,
    Medium,
}
impl EditableSize {
    fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
        }
    }
}
fn classes(base: &str, modifiers: &[Option<&str>]) -> String {
    let mut c = base.to_string();
    for m in modifiers.iter().flatten() {
        c.push_str(&format!(" {base}--{m}"));
    }
    c
}
macro_rules! renderer {
    ($t:ty,$s:ident,$body:block) => {
        impl Render for $t {
            fn render(&self) -> Markup {
                let $s = self;
                let body: Markup = $body;
                $s.hx.apply(body)
            }
        }
    };
    ($t:ty, $s:ident, $body:block, plain) => {
        impl Render for $t {
            fn render(&self) -> Markup {
                let $s = self;
                $body
            }
        }
    };
}
pub(crate) use renderer;

macro_rules! control_renderer {
    ($t:ty,$s:ident,$body:block,$tag:literal) => {
        impl Render for $t {
            fn render(&self) -> Markup {
                let $s = self;
                let body: Markup = $body;
                $s.hx.apply_to_control(body, $tag)
            }
        }
    };
}

#[derive(Clone, Default)]
pub struct Badge {
    pub text: String,
    pub tone: Option<Tone>,
    pub size: Option<Size>,
    pub pill: bool,
    pub outline: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl Badge {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}
renderer!(Badge, s, {
    crate::fragment::seat(html! {span class=(classes("ui-badge",&[s.tone.map(Tone::name),s.size.map(Size::name),s.pill.then_some("pill"),s.outline.then_some("outline")])){(&s.text)}}, &s.seats)
});

#[derive(Clone, Default)]
pub struct Button {
    pub text: String,
    pub id: Option<String>,
    pub title: Option<String>,
    pub tone: Option<ButtonTone>,
    pub size: Option<Size>,
    pub full_width: bool,
    pub loading: bool,
    pub disabled: bool,
    pub left_icon: Option<String>,
    pub right_icon: Option<String>,
    pub button_type: bool,
    /// ID of the associated form, including when the button sits outside it.
    pub form: Option<String>,
    pub modal_open: Option<String>,
    /// Use at most one of the crown, schedule, and folder-picker openers per button.
    pub crown_dialog_open: Option<DialogId>,
    pub schedule_modal_open: Option<DialogId>,
    pub folder_picker_open: Option<DialogId>,
    pub modal_dismiss: bool,
    pub modal_confirm: bool,
    pub interaction_result: Option<String>,
    pub aria_label: Option<String>,
    pub aria_pressed: Option<bool>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl Button {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// A non-submitting control dismissed by the crown's dialog listener.
    pub fn dismiss(text: impl Into<String>) -> Self {
        Self { modal_dismiss: true, ..Self::new(text) }
    }
}
renderer!(Button, s, {
    let schedule = s.schedule_modal_open.as_ref().map(DialogId::as_str);
    let folder = s.folder_picker_open.as_ref().map(DialogId::as_str);
    let crown = s.crown_dialog_open.as_ref().map(DialogId::as_str);
    let dialog = schedule.or(folder).or(crown);
    crate::fragment::seat(html! {
        button type=[(s.button_type || dialog.is_some() || s.modal_dismiss).then_some("button")]
            id=[s.id.as_deref()] title=[s.title.as_deref()] form=[s.form.as_deref()]
            class=(classes("ui-button", &[s.tone.map(ButtonTone::name), s.loading.then_some("loading"), s.size.map(Size::name), s.full_width.then_some("full-width")]))
            aria-busy=[s.loading.then_some("true")] aria-label=[s.aria_label.as_deref()]
            aria-pressed=[s.aria_pressed.map(|pressed| if pressed { "true" } else { "false" })]
            aria-haspopup=[dialog.map(|_| "dialog")] aria-controls=[dialog]
            disabled[s.disabled] data-ux-modal-open=[s.modal_open.as_deref()]
            data-crown-dialog-open=[crown] data-schedule-modal-open=[schedule] data-folder-picker-open=[folder]
            data-modal-dismiss[s.modal_dismiss] data-modal-confirm[s.modal_confirm] data-interaction-result=[s.interaction_result.as_deref()] {
            @if let Some(icon)=&s.left_icon {span class="ui-button__icon ui-button__icon--left" {(icon)}}
            (&s.text)
            @if let Some(icon)=&s.right_icon {" " span class="ui-button__icon ui-button__icon--right" {(icon)}}
        }
    }, &s.seats)
});

/// The states styled by the crown's indicator strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndicatorState {
    Loading,
    Ok,
    Warn,
    Error,
}
impl IndicatorState {
    fn name(self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// A status-strip button with a caller-supplied icon and optional readout.
#[derive(Clone, Default)]
pub struct IndicatorChip {
    pub kind_class: Option<String>,
    pub state: Option<IndicatorState>,
    pub title: Option<String>,
    pub aria_label: String,
    pub icon: Markup,
    pub badge: Option<Markup>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(IndicatorChip, s, {
    let mut class = String::from("indicator");
    for name in [s.kind_class.as_deref(), s.state.map(IndicatorState::name)]
        .into_iter()
        .flatten()
        .filter(|name| !name.is_empty())
    {
        class.push(' ');
        class.push_str(name);
    }
    crate::fragment::seat(html! {
        button type="button" class=(class) title=[s.title.as_deref()] aria-label=(&s.aria_label) {
            (&s.icon)
            @if let Some(badge) = &s.badge { (badge) }
        }
    }, &s.seats)
});

/// A native link styled as a button.
#[derive(Clone, Default)]
pub struct LinkButton {
    pub href: String,
    pub text: String,
    pub tone: Option<ButtonTone>,
    pub size: Option<Size>,
    pub target: Option<String>,
    pub rel: Option<String>,
    pub download: Option<String>,
    pub aria_label: Option<String>,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl LinkButton {
    pub fn new(href: impl Into<String>, text: impl Into<String>) -> Self {
        Self { href: href.into(), text: text.into(), ..Self::default() }
    }
}
renderer!(LinkButton, s, {
    crate::fragment::seat(html! {
        a href=(&s.href) class=(classes("ui-button", &[s.tone.map(ButtonTone::name), s.size.map(Size::name)]))
            target=[s.target.as_deref()] rel=[s.rel.as_deref()] download=[s.download.as_deref()]
            aria-label=[s.aria_label.as_deref()] { (&s.text) }
    }, &s.seats)
}, plain);

/// Delegated data attributes for the row and its two actions.
#[derive(Clone, Default)]
pub struct ActionRowSeats {
    pub row: Vec<crate::fragment::DataSeat>,
    pub back: Vec<crate::fragment::DataSeat>,
    pub confirm: Vec<crate::fragment::DataSeat>,
}

/// A backing-out action followed by its confirming action.
#[derive(Clone)]
pub struct ActionRow {
    pub back: Button,
    pub confirm: Button,
    pub hx: Hx,
    pub seats: ActionRowSeats,
}

impl ActionRow {
    pub fn new(back: Button, confirm: Button) -> Self {
        Self { back, confirm, hx: Hx::default(), seats: ActionRowSeats::default() }
    }
}

renderer!(ActionRow, s, {
    let mut confirm = s.confirm.clone();
    if confirm.tone.is_none() {
        confirm.tone = Some(ButtonTone::Primary);
    }
    if !confirm.modal_dismiss {
        confirm.modal_confirm = true;
    }
    crate::fragment::seat(html! { div class="ui-action-row" {
        (crate::fragment::seat(s.back.render(), &s.seats.back))
        (crate::fragment::seat(confirm.render(), &s.seats.confirm))
    } }, &s.seats.row)
});

/// A non-empty ASCII token shared by a guest dialog and its opener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogId(String);

impl DialogId {
    pub fn new(id: impl Into<String>) -> Result<Self, String> {
        let id = id.into();
        if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
            return Err("dialog id must be a non-empty ASCII token (letters, digits, hyphen, underscore)".into());
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str { &self.0 }
}

/// The crown's four dialog dimensions; callers must choose one explicitly.
#[derive(Clone, Copy, Debug)]
pub enum DialogSize { Small, Medium, Large, Full }

impl DialogSize {
    fn name(self) -> &'static str {
        match self {
            Self::Small => "small", Self::Medium => "medium",
            Self::Large => "large", Self::Full => "full",
        }
    }
}

/// Delegated data attributes for the dialog and its parts.
#[derive(Clone, Default)]
pub struct DialogSeats {
    pub dialog: Vec<crate::fragment::DataSeat>,
    pub title: Vec<crate::fragment::DataSeat>,
    pub body: Vec<crate::fragment::DataSeat>,
    pub close: Vec<crate::fragment::DataSeat>,
}

/// A guest dialog. The crown opens and closes it; the guest supplies its contents.
#[derive(Clone)]
pub struct Dialog {
    pub id: DialogId,
    pub title: String,
    pub size: DialogSize,
    pub body: Markup,
    pub actions: Option<Markup>,
    pub close_label: String,
    pub seats: DialogSeats,
}

impl Dialog {
    pub fn new(id: DialogId, title: impl Into<String>, size: DialogSize, body: Markup) -> Self {
        Self {
            id, title: title.into(), size, body, actions: None, close_label: "Close".into(),
            seats: DialogSeats::default(),
        }
    }

    pub fn with_seats(mut self, seats: DialogSeats) -> Self {
        self.seats = seats;
        self
    }

    /// Use the kit's ordered backing-out and confirming actions.
    pub fn with_action_row(mut self, row: ActionRow) -> Self {
        self.actions = Some(row.render());
        self
    }

    fn render_frame(
        id: Option<&DialogId>,
        (title, title_id): (&str, Option<&str>),
        size: DialogSize,
        body: &Markup,
        actions: Option<&Markup>,
        close_label: &str,
        seats: &DialogSeats,
    ) -> Markup {
        let id = id.map(DialogId::as_str);
        let body_id = id.map(|id| format!("{id}-body"));
        crate::fragment::seat(html! {
            dialog class="crown-dialog" id=[id] data-size=(size.name())
                aria-labelledby=[title_id] aria-label=[title_id.is_none().then_some(title)] {
                (crate::fragment::seat(html! { button type="button" class="crown-dialog__close" data-modal-dismiss aria-label=(close_label) { "×" } }, &seats.close))
                (crate::fragment::seat(html! { h2 class="crown-dialog__title" id=[title_id] { (title) } }, &seats.title))
                (crate::fragment::seat(html! { div class="crown-dialog__body" id=[body_id.as_deref()] { (body) } }, &seats.body))
                @if let Some(actions) = actions { div class="crown-dialog__actions" { (actions) } }
            }
        }, &seats.dialog)
    }
}

impl Render for Dialog {
    fn render(&self) -> Markup {
        let title_id = format!("{}-title", self.id.as_str());
        Self::render_frame(
            Some(&self.id),
            (&self.title, Some(&title_id)),
            self.size,
            &self.body,
            self.actions.as_ref(),
            &self.close_label,
            &self.seats,
        )
    }
}

#[derive(Clone)]
pub enum CardBody {
    Text(String),
    Paragraph(String),
    Markup(Markup),
}
impl Default for CardBody {
    fn default() -> Self {
        Self::Text(String::new())
    }
}
impl Render for CardBody {
    fn render(&self) -> Markup {
        match self {
            Self::Text(t) => html! {(t)},
            Self::Paragraph(t) => html! {p {(t)}},
            Self::Markup(markup) => markup.clone(),
        }
    }
}
#[derive(Clone, Copy)]
pub enum CardState {
    Clickable,
    Active,
    Error,
}
#[derive(Clone, Default)]
pub struct Card {
    pub body: CardBody,
    pub header: Option<String>,
    /// Additional header content. Use noninteractive phrasing content on clickable cards.
    pub header_markup: Option<Markup>,
    pub header_badges: Vec<Badge>,
    pub footer: Vec<Button>,
    pub body_wrapper: bool,
    pub state: Option<CardState>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(Card, s, {
    let class = classes(
        "ui-card",
        &[s.state.map(|v| match v {
            CardState::Clickable => "clickable",
            CardState::Active => "active",
            CardState::Error => "error",
        })],
    );
    let header = (s.header.is_some() || s.header_markup.is_some() || !s.header_badges.is_empty()).then(|| html! {
        @if let Some(text) = &s.header { (text) }
        @if let Some(markup) = &s.header_markup { (markup) }
        @for badge in &s.header_badges { (badge) }
    });
    let body = if matches!(s.state, Some(CardState::Clickable)) {
        html! {button class=(class){
            @if let Some(header) = &header { span class="ui-card__header" { (header) } }
            (&s.body)
        }}
    } else {
        html! {div class=(class){
            @if let Some(header) = &header { div class="ui-card__header" { (header) } }
            @if s.body_wrapper || header.is_some() || !s.footer.is_empty(){div class="ui-card__body"{(&s.body)}}@else{(&s.body)}
            @if !s.footer.is_empty(){div class="ui-card__footer"{@for action in &s.footer{(action)}}}
        }}
    };
    crate::fragment::seat(body, &s.seats)
});
#[derive(Clone, Default)]
pub struct Toggle {
    pub label: Option<String>,
    /// Place the optional label before the switch instead of after it.
    pub label_before: bool,
    pub name: Option<String>,
    pub value: Option<String>,
    pub size: Option<Size>,
    pub checked: bool,
    pub disabled: bool,
    pub aria_label: Option<String>,
    pub delegated: bool,
    pub hx: Hx,
    /// Attributes on the outer label; `hx` applies to the checkbox input.
    pub seats: Vec<crate::fragment::DataSeat>,
    /// Delegated attributes on the checkbox input itself.
    pub input_seats: Vec<crate::fragment::DataSeat>,
}
control_renderer!(
    Toggle,
    s,
    {
        let input = crate::fragment::seat(html! {
            input class="ui-toggle__input" type="checkbox" name=[s.name.as_deref()]
                value=[s.value.as_deref()] checked[s.checked] disabled[s.disabled]
                aria-label=[s.aria_label.as_deref()] data-ui-toggle[s.delegated];
        }, &s.input_seats);
        crate::fragment::seat(html! {
            label class=(classes("ui-toggle", &[s.size.map(Size::name)])) {
                @if let (true, Some(label)) = (s.label_before, &s.label) {
                    span class="ui-toggle__label" { (label) }
                }
                span class="ui-toggle__switch" {
                    (input)
                    span class="ui-toggle__slider" {}
                }
                @if let (false, Some(label)) = (s.label_before, &s.label) {
                    span class="ui-toggle__label" { (label) }
                }
            }
        }, &s.seats)
    },
    "input"
);
#[derive(Clone)]
pub enum Cell {
    Text(String),
    Badge(Badge),
    Button(Button),
    Markup(Markup),
}
impl Render for Cell {
    fn render(&self) -> Markup {
        match self {
            Self::Text(t) => html! {(t)},
            Self::Badge(b) => b.render(),
            Self::Button(b) => b.render(),
            Self::Markup(markup) => markup.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}
impl SortDir {
    fn aria_sort(self) -> &'static str {
        match self {
            Self::Asc => "ascending",
            Self::Desc => "descending",
        }
    }
}

#[derive(Clone, Default)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
    pub ruled: bool,
    pub stack_list: bool,
    pub stack_grid: bool,
    pub scroll_y: bool,
    pub region_label: Option<String>,
    /// Zero-based columns that should render plain headers instead of sort buttons.
    pub unsortable_columns: Vec<usize>,
    /// The column and direction already reflected in `rows`, if any.
    pub initial_sort: Option<(usize, SortDir)>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
    pub thead_seats: Vec<DataSeat>,
    pub tbody_seats: Vec<DataSeat>,
}
renderer!(Table, s, {
    let sortable = (0..s.headers.len()).any(|idx| !s.unsortable_columns.contains(&idx));
    let mut wrapper_class = String::from("ui-table-container");
    if s.ruled || s.stack_list || s.stack_grid || s.scroll_y {
        wrapper_class.push_str(" ui-table");
    }
    if s.ruled {
        wrapper_class.push_str(" ui-table--ruled");
    }
    if s.stack_list {
        wrapper_class.push_str(" ui-table--stack-list");
    }
    if s.stack_grid {
        wrapper_class.push_str(" ui-table--stack-grid");
    }
    if s.scroll_y {
        wrapper_class.push_str(" ui-table--scroll-y");
    }
    crate::fragment::seat(html! {
        div class=(wrapper_class) role=[s.region_label.as_ref().map(|_| "region")]
            aria-label=[s.region_label.as_deref()] tabindex=[s.region_label.as_ref().map(|_| "0")] {
            table class="ui-table" data-ui-sortable-table[sortable] {
                (seat(html! { thead {
                    tr {
                        @for (idx, header) in s.headers.iter().enumerate() {
                            @if s.unsortable_columns.contains(&idx) {
                                th scope="col" { (header) }
                            } @else {
                                @let initial_aria = match s.initial_sort {
                                    Some((col, dir)) if col == idx => Some(dir.aria_sort()),
                                    _ => None,
                                };
                                th scope="col" aria-sort=[initial_aria] {
                                    button type="button" class="ui-table__sort" data-ui-table-sort=(idx) {
                                        span { (header) }
                                        span class="ui-table__sort-indicator" aria-hidden="true" {}
                                    }
                                }
                            }
                        }
                    }
                } }, &s.thead_seats))
                (seat(html! { tbody {
                    @for row in &s.rows {
                        tr {
                            @for (idx, cell) in row.iter().enumerate() {
                                td data-label=[if s.stack_list || s.stack_grid { s.headers.get(idx) } else { None }] { (cell) }
                            }
                        }
                    }
                } }, &s.tbody_seats))
            }
        }
    }, &s.seats)
});

#[derive(Clone, Default)]
pub struct Checkbox {
    pub label: String,
    pub name: Option<String>,
    pub value: Option<String>,
    pub size: Option<Size>,
    pub checked: bool,
    pub disabled: bool,
    pub delegated: bool,
    pub hx: Hx,
    /// Attributes on the outer label; `hx` applies to the checkbox input.
    pub seats: Vec<crate::fragment::DataSeat>,
}
control_renderer!(
    Checkbox,
    s,
    {
        crate::fragment::seat(html! {label class=(classes("ui-checkbox",&[s.size.map(Size::name)])){input type="checkbox" name=[s.name.as_deref()] value=[s.value.as_deref()] checked[s.checked] disabled[s.disabled] data-ui-checkbox[s.delegated];(&s.label)}}, &s.seats)
    },
    "input"
);
#[derive(Clone, Default)]
pub struct Collapsible {
    pub summary: String,
    pub content: String,
    pub preformatted: bool,
    pub open: bool,
    pub delegated: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(Collapsible, s, {
    crate::fragment::seat(html! {details class="collapsible" open[s.open] data-ui-collapsible[s.delegated]{summary{(&s.summary)}@if s.preformatted{pre{(&s.content)}}@else{p{(&s.content)}}}}, &s.seats)
});
#[derive(Clone, Default)]
pub struct EditableField {
    pub value: String,
    pub size: Option<EditableSize>,
    pub placeholder: bool,
    pub disabled: bool,
    pub aria_label: Option<String>,
    pub hx: Hx,
    pub seats: Vec<DataSeat>,
}
renderer!(EditableField, s, {
    seat(html! {span class=(classes("ui-editable-field",&[s.size.map(EditableSize::name),s.disabled.then_some("disabled")])) contenteditable=[(!s.disabled).then_some("true")] aria-label=[s.aria_label.as_deref()]{@if s.disabled{(&s.value)}@else{span class=(if s.placeholder{"ui-editable-field__value ui-editable-field__placeholder"}else{"ui-editable-field__value"}){(&s.value)}}}}, &s.seats)
});
#[derive(Clone, Default)]
pub struct Input {
    pub label: Option<String>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub kind: Option<String>,
    pub autocomplete: Option<String>,
    /// Permit password managers to offer autofill for this input.
    pub allow_password_manager: bool,
    pub min: Option<String>,
    pub max: Option<String>,
    pub step: Option<String>,
    pub minlength: Option<usize>,
    pub maxlength: Option<usize>,
    pub pattern: Option<String>,
    pub aria_label: Option<String>,
    pub aria_describedby: Option<String>,
    pub autofocus: bool,
    pub spellcheck: Option<bool>,
    pub size: Option<Size>,
    pub compact: bool,
    pub error: Option<String>,
    pub display: bool,
    pub required: bool,
    pub disabled: bool,
    pub readonly: bool,
    pub delegated: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
control_renderer!(
    Input,
    s,
    {
        let field = crate::fragment::seat(html! {
            input class=(classes("ui-input", &[s.error.as_ref().map(|_| "error"), s.display.then_some("display"), s.size.map(Size::name), s.compact.then_some("compact")]))
                id=[s.id.as_deref()]
                type=[s.kind.as_deref()] name=[s.name.as_deref()] required[s.required]
                placeholder=[s.placeholder.as_deref()] value=[s.value.as_deref()] disabled[s.disabled]
                readonly[s.readonly] data-ui-input[s.delegated] autocomplete=[s.autocomplete.as_deref()]
                data-bwignore[!s.allow_password_manager] data-1p-ignore[!s.allow_password_manager]
                data-lpignore=[(!s.allow_password_manager).then_some("true")]
                data-protonpass-ignore=[(!s.allow_password_manager).then_some("true")]
                min=[s.min.as_deref()] max=[s.max.as_deref()] step=[s.step.as_deref()]
                minlength=[s.minlength] maxlength=[s.maxlength] pattern=[s.pattern.as_deref()]
                aria-label=[s.aria_label.as_deref()] aria-describedby=[s.aria_describedby.as_deref()]
                autofocus[s.autofocus] spellcheck=[s.spellcheck.map(|enabled| if enabled { "true" } else { "false" })];
        }, &s.seats);
        if let Some(label) = &s.label {
            html! {label class="ui-input-label"{(label)(field)@if let Some(error)=&s.error{span class="ui-input__error"{(error)}}}}
        } else {
            field
        }
    },
    "input"
);

/// A native multiline form field styled like an input.
#[derive(Clone, Default)]
pub struct Textarea {
    pub label: Option<String>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub rows: Option<u16>,
    pub cols: Option<u16>,
    pub size: Option<Size>,
    pub error: Option<String>,
    pub required: bool,
    pub disabled: bool,
    pub readonly: bool,
    pub maxlength: Option<usize>,
    pub aria_label: Option<String>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
control_renderer!(
    Textarea,
    s,
    {
        let field = crate::fragment::seat(html! {
            textarea class=(classes("ui-input", &[s.error.as_ref().map(|_| "error"), s.size.map(Size::name)]))
                data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
                id=[s.id.as_deref()] name=[s.name.as_deref()] placeholder=[s.placeholder.as_deref()]
                rows=[s.rows] cols=[s.cols] required[s.required] disabled[s.disabled] readonly[s.readonly]
                maxlength=[s.maxlength] aria-label=[s.aria_label.as_deref()] {
                @if let Some(value) = &s.value {
                    // HTML discards the first newline immediately after the opening tag.
                    @if value.starts_with(['\n', '\r']) { "\n" }
                    (value)
                }
            }
        }, &s.seats);
        if let Some(label) = &s.label {
            html! { label class="ui-input-label" {
                (label) (field)
                @if let Some(error) = &s.error { span class="ui-input__error" { (error) } }
            } }
        } else {
            field
        }
    },
    "textarea"
);

#[derive(Clone, Default)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub selected: bool,
    pub disabled: bool,
}
#[derive(Clone, Default)]
pub struct Select {
    pub label: String,
    pub id: Option<String>,
    pub aria_label: Option<String>,
    pub aria_describedby: Option<String>,
    pub options: Vec<String>,
    pub choices: Vec<SelectOption>,
    pub name: Option<String>,
    pub required: bool,
    pub disabled: bool,
    pub delegated: bool,
    pub error: Option<String>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
control_renderer!(
    Select,
    s,
    {
        let field = crate::fragment::seat(html! {
            select class="ui-select" id=[s.id.as_deref()] aria-label=[s.aria_label.as_deref()]
                aria-describedby=[s.aria_describedby.as_deref()]
                data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
                name=[s.name.as_deref()] data-ui-select[s.delegated] required[s.required] disabled[s.disabled] {
                @if s.choices.is_empty() {
                    @for option in &s.options { option { (option) } }
                } @else {
                    @for choice in &s.choices {
                        option value=(&choice.value) selected[choice.selected] disabled[choice.disabled] { (&choice.label) }
                    }
                }
            }
        }, &s.seats);
        if s.label.is_empty() && s.error.is_none() {
            field
        } else {
            html! {
                label class=(if s.error.is_some() { "ui-select-label ui-select--error" } else { "ui-select-label" }) {
                    (&s.label) (field)
                    @if let Some(error) = &s.error { span class="ui-input__error" { (error) } }
                }
            }
        }
    },
    "select"
);
#[derive(Clone, Default)]
pub struct PlusButton {
    pub size: Option<Size>,
    pub secondary: bool,
    pub disabled: bool,
    pub hx: Hx,
}
renderer!(PlusButton, s, {
    html! {button class=(classes("ui-plus-button",&[s.size.map(Size::name),s.secondary.then_some("secondary")])) disabled[s.disabled]{"+"}}
});
#[derive(Clone, Copy)]
pub enum Icon {
    Refresh,
    Sync,
    Settings,
    Text(&'static str),
}
impl Icon {
    fn class(self) -> &'static str {
        match self {
            Self::Refresh => "fas fa-rotate",
            Self::Sync => "fas fa-sync",
            Self::Settings => "fas fa-cog",
            Self::Text(_) => "",
        }
    }
}
#[derive(Clone, Copy)]
pub enum Shape {
    Square,
    Circle,
}
#[derive(Clone)]
pub struct IconButton {
    pub icon: Icon,
    pub size: Size,
    pub shape: Shape,
    pub label: String,
    pub disabled: bool,
    pub ghost: bool,
    pub danger: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(IconButton, s, {
    crate::fragment::seat(html! {button type="button" class=(classes("ui-icon-button",&[Some(s.size.name()),Some(match s.shape{Shape::Square=>"square",Shape::Circle=>"circle"}),s.ghost.then_some("ghost"),s.danger.then_some("danger")])) disabled[s.disabled] aria-label=(&s.label){@match s.icon { Icon::Text(text) => { (text) }, _ => { i class=(s.icon.class()) aria-hidden="true"{} } }}}, &s.seats)
});
#[derive(Clone, Default)]
pub struct VisibilityToggle {
    pub visible: bool,
    pub size: Option<Size>,
    pub label: String,
    pub title: Option<String>,
    pub tab_column: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(VisibilityToggle, s, {
    let mut class = classes(
        "ui-visibility-toggle",
        &[
            Some(if s.visible { "visible" } else { "hidden" }),
            s.size.map(Size::name),
        ],
    );
    if s.tab_column {
        class = format!("ui-tab__visibility-toggle {class}");
    }
    crate::fragment::seat(html! {button type="button" class=(class) data-ui-visibility-toggle data-visible=(s.visible.to_string()) aria-pressed=(s.visible.to_string()) aria-label=(&s.label) title=[s.title.as_deref()]{i class=(if s.visible{"fas fa-eye"}else{"fas fa-eye-slash"}) aria-hidden="true"{}}}, &s.seats)
});
#[derive(Clone)]
pub struct LoadingSpinner {
    pub size: Size,
    pub label: Option<String>,
    pub inline: bool,
    pub hidden: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(LoadingSpinner, s, {
    let class = format!("loading-spinner {}", s.size.name());
    let body = if s.inline {
        html! {span class=(class) role=[(!s.hidden).then_some("progressbar")] aria-label=[s.label.as_deref()] aria-hidden=[s.hidden.then_some("true")] {}}
    } else {
        html! {div class=(class) role=[(!s.hidden).then_some("progressbar")] aria-label=[s.label.as_deref()] aria-hidden=[s.hidden.then_some("true")] {}}
    };
    crate::fragment::seat(body, &s.seats)
});
#[derive(Clone, Default)]
pub struct TimePicker {
    pub value: String,
    pub disabled: bool,
    pub delegated: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(TimePicker, s, {
    crate::fragment::seat(html! {input class="time-picker" type=[(!s.disabled).then_some("time")] value=(&s.value) disabled[s.disabled] data-ui-time-picker[s.delegated] data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true";}, &s.seats)
});
#[derive(Clone)]
pub struct Breadcrumb {
    pub text: String,
    pub path: String,
    pub current: bool,
}
#[derive(Clone, Default)]
pub struct Breadcrumbs {
    pub label: String,
    pub items: Vec<Breadcrumb>,
    pub delegated: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(Breadcrumbs, s, {
    crate::fragment::seat(html! {nav class="ui-breadcrumbs" data-test-upload-breadcrumbs[s.delegated] aria-label=(&s.label){@for (i,item) in s.items.iter().enumerate(){@if i>0{span class="ui-breadcrumbs__separator"{" / "}}button type="button" class=(if item.current{"ui-breadcrumbs__item ui-breadcrumbs__item--current"}else{"ui-breadcrumbs__item"}) data-test-breadcrumb-path=(&item.path) aria-current=[item.current.then_some("page")]{(&item.text)}}}}, &s.seats)
});
#[derive(Clone)]
pub enum CalendarMode {
    Weekdays(Vec<String>),
    Monthly {
        previous: String,
        next: String,
        previous_label: String,
        next_label: String,
        month: String,
        weekdays: Vec<String>,
        output: String,
    },
    Disabled(String),
}
#[derive(Clone)]
pub struct Calendar {
    pub mode: CalendarMode,
    pub hx: Hx,
}
renderer!(Calendar, s, {
    match &s.mode {
        CalendarMode::Weekdays(days) => {
            html! {select class="calendar-picker" data-ui-calendar data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true" {@for day in days{option{(day)}}}}
        }
        CalendarMode::Disabled(value) => {
            html! {input class="calendar-picker" value=(value) disabled data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true";}
        }
        CalendarMode::Monthly {
            previous,
            next,
            previous_label,
            next_label,
            month,
            weekdays,
            output,
        } => {
            html! {div class="ui-calendar-monthly"{div class="ui-calendar-monthly__chrome"{button type="button" class="ui-button ui-button--secondary ui-button--small" data-ui-calendar-monthly-prev aria-label=(previous_label){(previous)}strong data-ui-calendar-monthly-month{(month)}button type="button" class="ui-button ui-button--secondary ui-button--small" data-ui-calendar-monthly-next aria-label=(next_label){(next)}}div class="ui-calendar-monthly__weekdays"{@for day in weekdays{span{(day)}}}div class="ui-calendar-monthly__grid" role="grid" data-ui-calendar-monthly-grid{}p data-ui-calendar-output data-ui-calendar-monthly-output aria-live="polite"{(output)}}}
        }
    }
});
#[derive(Clone, Default)]
pub struct IpCalendar {
    pub prefix: String,
    pub range: String,
    pub previous: String,
    pub next: String,
    pub previous_label: String,
    pub next_label: String,
    pub grid_label: String,
    pub readout: String,
    pub hx: Hx,
}
renderer!(IpCalendar, s, {
    html! {div class="ui-lan-ip-calendar"{div class="ui-lan-ip-calendar__chrome"{span class="ui-lan-ip-calendar__prefix"{(&s.prefix)}div class="ui-lan-ip-calendar__pager"{button type="button" class="ui-button ui-button--secondary ui-button--small" data-lan-ip-prev aria-label=(&s.previous_label){(&s.previous)}strong data-lan-ip-range{(&s.range)}button type="button" class="ui-button ui-button--secondary ui-button--small" data-lan-ip-next aria-label=(&s.next_label){(&s.next)}}}div class="ui-lan-ip-calendar__grid" role="grid" aria-label=(&s.grid_label) data-lan-ip-grid{}p class="ui-lan-ip-calendar__readout" data-lan-ip-readout aria-live="polite"{(&s.readout)}}}
});
#[derive(Clone, Default)]
pub struct Slider {
    pub min: i64,
    pub max: i64,
    pub value: i64,
    pub step: Option<u64>,
    pub disabled: bool,
    pub dhcp_boundary: bool,
    pub id: Option<String>,
    pub aria_label: Option<String>,
    pub input_seats: Vec<DataSeat>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(Slider, s, {
    let percent = if s.max <= s.min {
        0.0
    } else {
        ((s.value as f64 - s.min as f64) / (s.max as f64 - s.min as f64) * 100.0).clamp(0.0, 100.0)
    };
    let pct = format!("{percent:.4}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string();
    crate::fragment::seat(html! {div class="ui-slider__container"{div class="ui-slider__track"{}div class="ui-slider__fill" data-slider-fill style=(format!("width:{pct}%")){}(seat(html! { input class="ui-slider__input" type="range" id=[s.id.as_deref()] aria-label=[s.aria_label.as_deref()] min=(s.min) max=(s.max) step=[s.step] value=(s.value) data-ui-slider disabled[s.disabled] data-dhcp-example-boundary[s.dhcp_boundary]; }, &s.input_seats))}}, &s.seats)
});
#[derive(Clone, Default)]
pub struct FileInput {
    pub label: String,
    pub button: String,
    pub display: String,
    pub input_label: String,
    pub display_label: String,
    pub multiple: bool,
    pub disabled: bool,
    pub error: Option<String>,
    pub delegated: bool,
    pub hx: Hx,
    pub input_seats: Vec<DataSeat>,
    pub button_seats: Vec<DataSeat>,
    pub display_seats: Vec<DataSeat>,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(FileInput, s, {
    crate::fragment::seat(html! {label class="ui-file-input" data-test-file-input[s.delegated]{span class="ui-file-input__label"{(&s.label)}span class="ui-file-input__controls"{
    @if !s.disabled && s.error.is_none(){(seat(html! {input class="ui-file-input__input" type="file" multiple[s.multiple] data-ui-file-input[s.delegated] aria-label=(&s.input_label);}, &s.input_seats))}
    (seat(html! {button type="button" class="ui-button ui-file-input__button" disabled[s.disabled || s.error.is_some()]{(&s.button)}}, &s.button_seats))
    (seat(html! {input class=(if s.error.is_some(){"ui-file-input__display ui-input--error"}else if s.disabled{"ui-file-input__display"}else{"ui-file-input__display ui-file-input__display--medium"}) value=(&s.display) data-file-input-label[s.delegated] aria-invalid=[s.error.as_ref().map(|_|"true")] readonly[!s.disabled] disabled[s.disabled] aria-label=(&s.display_label) data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true";}, &s.display_seats))
    }@if let Some(error)=&s.error{span class="error-message"{(error)}}}}, &s.seats)
});
#[derive(Clone, Copy)]
pub enum ProgressKind {
    Small,
    Medium,
    Large,
    Memory,
    Swap,
    Process,
    Disk,
}
impl ProgressKind {
    fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
            Self::Memory => "memory",
            Self::Swap => "swap",
            Self::Process => "process",
            Self::Disk => "disk",
        }
    }
    fn meter(self) -> bool {
        matches!(self, Self::Memory | Self::Swap | Self::Process | Self::Disk)
    }
}
#[derive(Clone)]
pub struct ProgressBar {
    pub kind: ProgressKind,
    pub label: String,
    pub right: Option<String>,
    pub aria_label: String,
    pub value: Option<u8>,
    pub fill_text: Option<String>,
    pub styled_labels: bool,
    pub default_fill: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(ProgressBar, s, {
    let fill = if s.kind.meter() {
        classes("ui-progress-bar__fill", &[Some(s.kind.name())])
    } else {
        classes(
            "ui-progress-bar__fill",
            &[s.default_fill.then_some("default")],
        )
    };
    crate::fragment::seat(html! {div class=(classes("ui-progress-bar",&[Some(s.kind.name()),s.value.is_none().then_some("indeterminate")])){div class="ui-progress-bar__labels"{span class=[s.styled_labels.then_some("ui-progress-bar__label")]{(&s.label)}@if let Some(right)=&s.right{span class=[s.styled_labels.then_some("ui-progress-bar__label-right")]{(right)}}}div class="ui-progress-bar__container" role=(if s.kind.meter(){"meter"}else{"progressbar"}) aria-label=(&s.aria_label) aria-valuemin=[s.value.map(|_|0)] aria-valuemax=[s.value.map(|_|100)] aria-valuenow=[s.value]{div class=(fill) style=[s.value.map(|v|format!("width:{}%",v.min(100)))]{@if let Some(text)=&s.fill_text{span class="ui-progress-bar__text"{(text)}}}}}}, &s.seats)
});
#[derive(Clone)]
pub enum RowKind {
    Info {
        icon: String,
        name: String,
        detail: Option<String>,
        badges: Vec<Badge>,
    },
    Selected {
        checked: bool,
        text: String,
        badge: Badge,
    },
    Clickable {
        text: String,
        hint: String,
    },
    Error {
        text: String,
        badge: Badge,
    },
}
#[derive(Clone)]
pub struct RowInfoTile {
    pub kind: RowKind,
    pub hx: Hx,
}
renderer!(RowInfoTile, s, {
    match &s.kind {
        RowKind::Info {
            icon,
            name,
            detail,
            badges,
        } => {
            html! {div class="row-info-tile"{span{(icon)}strong{(name)}@if let Some(detail)=detail{span{(detail)}}@for badge in badges{(badge)}}}
        }
        RowKind::Selected {
            checked,
            text,
            badge,
        } => {
            html! {label class="row-info-tile row-info-tile--selected"{input type="checkbox" checked[*checked];(text)" "(badge)}}
        }
        RowKind::Clickable { text, hint } => {
            html! {
                button class="row-info-tile" {
                    (text)
                    " "
                    span { (hint) }
                }
            }
        }
        RowKind::Error { text, badge } => {
            html! {div class="row-info-tile row-info-tile--error"{(text)" "(badge)}}
        }
    }
});
#[derive(Clone, Copy)]
pub enum TextBoxKind {
    Log,
    Code,
    Terminal,
}
#[derive(Clone)]
pub struct TextBox {
    pub kind: TextBoxKind,
    pub title: Option<String>,
    pub content: String,
    pub empty: bool,
    pub copy_label: Option<String>,
    pub copy_seats: Vec<DataSeat>,
    pub refresh_label: Option<String>,
    pub delegated: bool,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl Default for TextBox {
    fn default() -> Self {
        Self {
            kind: TextBoxKind::Code,
            title: None,
            content: String::new(),
            empty: false,
            copy_label: None,
            copy_seats: Vec::new(),
            refresh_label: None,
            delegated: false,
            hx: Hx::default(),
            seats: Vec::new(),
        }
    }
}
renderer!(TextBox, s, {
    crate::fragment::seat(html! {div class=(format!("ui-text-box ui-text-box--{} ui-text-box--monospace",match s.kind{TextBoxKind::Log=>"log",TextBoxKind::Code=>"code",TextBoxKind::Terminal=>"terminal"})){
        @if s.title.is_some() || s.copy_label.is_some(){header class="ui-text-box__header"{@if let Some(title)=&s.title{span class="ui-text-box__header-title"{(title)}}span class="ui-text-box__header-actions"{@if let Some(label)=&s.copy_label{(seat(html! {button type="button" class="ui-button ui-button--small" data-copy-textbox{(label)}}, &s.copy_seats))}@if let Some(label)=&s.refresh_label{button class="ui-button ui-button--secondary ui-button--small" data-refresh-log{(label)}}}}}
        div class="ui-text-box__container"{@if s.empty{div class="ui-text-box__content"{em{(&s.content)}}}@else{pre class="ui-text-box__content" data-log-content[s.delegated]{(&s.content)}}}
    }}, &s.seats)
});

/// A monospace editor with an optional Copy control for the caller to bind.
#[derive(Clone, Default)]
pub struct EditableTextBox {
    pub title: Option<String>,
    pub value: String,
    pub placeholder: Option<String>,
    pub aria_label: Option<String>,
    pub rows: Option<u16>,
    pub spellcheck: bool,
    pub copy_label: Option<String>,
    pub copy_seats: Vec<DataSeat>,
    pub textarea_seats: Vec<DataSeat>,
    pub seats: Vec<DataSeat>,
}

renderer!(EditableTextBox, s, {
    // HTML discards the first line feed after the textarea's opening tag.
    let content = html! {
        textarea class="ui-text-box__content" rows=(s.rows.unwrap_or(8))
            data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
            spellcheck=(if s.spellcheck { "true" } else { "false" })
            placeholder=[s.placeholder.as_deref()] aria-label=[s.aria_label.as_deref()] {
            "\n" (&s.value)
        }
    };
    seat(html! {
        div class="ui-text-box ui-text-box--code ui-text-box--monospace ui-text-box--editable" {
            @if s.title.is_some() || s.copy_label.is_some() {
                header class="ui-text-box__header" {
                    @if let Some(title) = &s.title {
                        span class="ui-text-box__header-title" { (title) }
                    }
                    @if let Some(label) = &s.copy_label {
                        @let copy = Button {
                            tone: Some(ButtonTone::Secondary),
                            size: Some(Size::Small),
                            button_type: true,
                            ..Button::new(label)
                        };
                        span class="ui-text-box__header-actions" { (seat(copy.render(), &s.copy_seats)) }
                    }
                }
            }
            div class="ui-text-box__container" { (seat(content, &s.textarea_seats)) }
        }
    }, &s.seats)
}, plain);

/// Compatibility builder for text-only dialogs. Prefer `Dialog` for new callers.
#[derive(Clone, Default)]
pub struct Modal {
    pub title: String,
    /// The heading's id. With a nonempty heading id, the opener can target
    /// `{title_id}-dialog` if it is a valid `DialogId`.
    pub title_id: String,
    pub body: String,
    pub cancel: String,
    pub confirm: String,
    pub close_label: String,
    /// Retained for source compatibility. The native dialog starts closed; the crown opens it.
    pub hidden: bool,
    pub hx: Hx,
}
renderer!(Modal, s, {
    let title_id = (!s.title_id.is_empty()).then_some(s.title_id.as_str());
    let id = title_id.and_then(|id| DialogId::new(format!("{id}-dialog")).ok());
    let actions = ActionRow::new(
        Button {
            tone: Some(ButtonTone::Secondary),
            ..Button::dismiss(&s.cancel)
        },
        Button::dismiss(&s.confirm),
    )
    .render();
    Dialog::render_frame(
        id.as_ref(),
        (&s.title, title_id),
        DialogSize::Medium,
        &html! { p { (&s.body) } },
        Some(&actions),
        &s.close_label,
        &DialogSeats::default(),
    )
});
#[derive(Clone, Default)]
pub struct Tab {
    pub label: String,
    pub icon: Option<String>,
    pub active: bool,
    pub disabled: bool,
    pub hidden: bool,
    pub admin_only: bool,
    pub size: Option<Size>,
    /// Retained for source compatibility; this field no longer emits markup.
    pub depth: Option<u8>,
    pub visibility: Option<VisibilityToggle>,
    pub starred: Option<bool>,
    pub star_label: Option<String>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
impl Tab {
    fn content(&self) -> Markup {
        html! {span class="ui-tab__content"{@if let Some(icon)=&self.icon{span class="ui-tab__icon"{(icon)}}span class="ui-tab__label"{(&self.label)}}}
    }
}
renderer!(Tab, s, {
    let mut class = "ui-tab".to_string();
    if s.active {
        class.push_str(" ui-tab--active active");
    }
    if s.hidden {
        class.push_str(" ui-tab--hidden");
    }
    if s.admin_only {
        class.push_str(" ui-tab--admin-only");
    }
    if let Some(size) = s.size {
        class.push_str(&format!(" ui-tab--{}", size.name()));
    }
    let body = if s.hidden || s.admin_only || s.visibility.is_some() || s.starred.is_some() {
        html! {div class=(class) data-visibility-specimen[s.visibility.is_some() && s.starred.is_none()] data-visible=[s.visibility.as_ref().filter(|_|s.starred.is_none()).map(|v|v.visible.to_string())] data-has-both-icons=[(s.visibility.is_some() && s.starred.is_some()).then_some("true")]{
            @if let Some(visibility)=&s.visibility{div class="ui-tab__visibility-column"{(visibility)}}
            (s.content())
            @if let Some(starred)=s.starred{div class="ui-tab__star-column"{button type="button" class=(if starred{"ui-tab__star-button ui-tab__star-button--starred fas fa-star"}else{"ui-tab__star-button far fa-star"}) aria-pressed=(starred.to_string()) aria-label=[s.star_label.as_deref()] title=[s.star_label.as_deref()] {}}}
        }}
    } else {
        html! {button type="button" class=(class) disabled[s.disabled]{(s.content())}}
    };
    crate::fragment::seat(body, &s.seats)
});
#[derive(Clone, Default)]
pub struct Tabs {
    pub tabs: Vec<Tab>,
    pub hx: Hx,
    pub seats: Vec<crate::fragment::DataSeat>,
}
renderer!(Tabs, s, {
    crate::fragment::seat(html! {div class="ui-tab-group"{@for tab in &s.tabs{(tab)}}}, &s.seats)
});

#[derive(Clone, Copy, Debug)]
pub enum SkeletonLine {
    Full,
    Medium,
    Short,
}

#[derive(Clone)]
pub enum SkeletonChild {
    Row(Vec<SkeletonChild>),
    Stack(Vec<SkeletonChild>),
    Line(SkeletonLine),
    Avatar,
    Block,
    Slot(Slot),
    ReadySlot(ReadySlot),
    LifecycleSlot(ScaffoldSlot),
}

#[derive(Clone)]
pub struct Skeleton {
    guest_id: String,
    version: String,
    label: Option<String>,
    children: Vec<SkeletonChild>,
}

impl Skeleton {
    pub fn new(guest_id: impl Into<String>, version: impl Into<String>) -> Result<Self, String> {
        let guest_id = guest_id.into();
        if !valid_scaffold_guest_id(&guest_id) {
            return Err("guest id must match ^[a-z0-9][a-z0-9-]*$".into());
        }
        let version = version.into();
        if version.is_empty() {
            return Err("skeleton version must not be empty".into());
        }
        Ok(Self {
            guest_id,
            version,
            label: None,
            children: Vec::new(),
        })
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_children(mut self, children: Vec<SkeletonChild>) -> Self {
        self.children = children;
        self
    }
}

fn valid_scaffold_guest_id(guest_id: &str) -> bool {
    let mut chars = guest_id.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

impl Render for Skeleton {
    fn render(&self) -> Markup {
        html! {
            div class="ui-skeleton" data-scaffold-root data-guest-id=(&self.guest_id)
                data-scaffold-version=(&self.version) aria-label=[self.label.as_deref()] {
                @for child in &self.children {
                    (render_skeleton_child(child, &self.guest_id))
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SlotTimeout(u32);

impl SlotTimeout {
    pub fn new(milliseconds: u32) -> Result<Self, String> {
        if !(1..=30_000).contains(&milliseconds) {
            return Err("slot timeout must be between 1 and 30000 milliseconds".into());
        }
        Ok(Self(milliseconds))
    }
}

#[derive(Clone)]
pub struct Slot {
    name: String,
    parts: Vec<String>,
    content: Markup,
    placeholder: Option<String>,
    fill: Option<String>,
    timeout: Option<SlotTimeout>,
    children: Vec<SkeletonChild>,
}

impl Slot {
    pub fn new(
        name: impl Into<String>,
        part: impl AsRef<str>,
        content: Markup,
    ) -> Result<Self, String> {
        Self::from_segments(name, std::iter::once(part.as_ref().to_owned()), content)
    }

    pub fn from_segments(
        name: impl Into<String>,
        parts: impl IntoIterator<Item = impl AsRef<str>>,
        content: Markup,
    ) -> Result<Self, String> {
        let name = valid_scaffold_slot_name(name.into())?;
        let parts = parts
            .into_iter()
            .map(|part| part.as_ref().to_owned())
            .collect::<Vec<_>>();
        if parts.is_empty() {
            return Err("slot path must contain at least one segment".into());
        }
        if parts.iter().any(|part| !valid_scaffold_path_segment(part)) {
            return Err("slot path segments must be non-empty ASCII unreserved path segments".into());
        }
        Ok(Self {
            name,
            parts,
            content,
            placeholder: None,
            fill: None,
            timeout: None,
            children: Vec::new(),
        })
    }

    pub fn ready(name: impl Into<String>, content: Markup) -> Result<ReadySlot, String> {
        Ok(ReadySlot {
            name: valid_scaffold_slot_name(name.into())?,
            content,
            placeholder: None,
            fill: None,
        })
    }

    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn with_fill(mut self, fill: impl Into<String>) -> Self {
        self.fill = Some(fill.into());
        self
    }

    pub fn with_timeout(mut self, timeout: SlotTimeout) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn with_children(mut self, children: Vec<SkeletonChild>) -> Self {
        self.children = children;
        self
    }

    fn render_pending(&self, guest_id: &str) -> Markup {
        let href = format!("/api/tabs/{guest_id}/{}", self.parts.join("/"));
        let request = self
            .timeout
            .map(|timeout| format!(r#"{{"timeout":{}}}"#, timeout.0));
        html! {
            div class="ui-slot" data-scaffold-slot=(&self.name)
                data-scaffold-placeholder=[self.placeholder.as_deref()]
                data-scaffold-fill=[self.fill.as_deref()]
                data-scaffold-state="pending" aria-busy="true"
                hx-get=(href.as_str()) hx-trigger="load" hx-request=[request.as_deref()] {
                (self.content.clone())
                @for child in &self.children {
                    (render_skeleton_child(child, guest_id))
                }
            }
        }
    }
}

fn valid_scaffold_slot_name(name: String) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err("slot name must not be empty or whitespace-only".into());
    }
    Ok(name)
}

fn valid_scaffold_path_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && !segment.contains('/')
        && !segment.contains('\\')
        && segment.as_bytes().iter().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~')
        })
}

#[derive(Clone)]
pub struct ReadySlot {
    name: String,
    content: Markup,
    placeholder: Option<String>,
    fill: Option<String>,
}

impl ReadySlot {
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn with_fill(mut self, fill: impl Into<String>) -> Self {
        self.fill = Some(fill.into());
        self
    }
}

impl Render for ReadySlot {
    fn render(&self) -> Markup {
        html! {
            div class="ui-slot" data-scaffold-slot=(&self.name)
                data-scaffold-placeholder=[self.placeholder.as_deref()]
                data-scaffold-fill=[self.fill.as_deref()]
                data-scaffold-state="ready" aria-busy="false" {
                (self.content.clone())
            }
        }
    }
}

fn render_skeleton_child(child: &SkeletonChild, guest_id: &str) -> Markup {
    match child {
        SkeletonChild::Row(children) => html! {
            div class="ui-skeleton__row" {
                @for child in children {
                    (render_skeleton_child(child, guest_id))
                }
            }
        },
        SkeletonChild::Stack(children) => html! {
            div class="ui-skeleton__stack" {
                @for child in children {
                    (render_skeleton_child(child, guest_id))
                }
            }
        },
        SkeletonChild::Line(SkeletonLine::Full) => {
            html! { span class="ui-skeleton__line" {} }
        }
        SkeletonChild::Line(SkeletonLine::Medium) => {
            html! { span class="ui-skeleton__line ui-skeleton__line--medium" {} }
        }
        SkeletonChild::Line(SkeletonLine::Short) => {
            html! { span class="ui-skeleton__line ui-skeleton__line--short" {} }
        }
        SkeletonChild::Avatar => html! { span class="ui-skeleton__avatar" {} },
        SkeletonChild::Block => html! { div class="ui-skeleton__block" {} },
        SkeletonChild::Slot(slot) => slot.render_pending(guest_id),
        SkeletonChild::ReadySlot(slot) => slot.render(),
        SkeletonChild::LifecycleSlot(slot) => slot.render(),
    }
}

/// The document's toast stack and templates, driven by `style::TOAST_SCRIPT`.
pub struct ToastStack;

impl Render for ToastStack {
    fn render(&self) -> Markup {
        html! {
            div class="toast-container" popover="manual" data-coronatio-toast-stack
                aria-live="polite" aria-atomic="false" {}
            @for kind in [ToastKind::Info, ToastKind::Success, ToastKind::Warning, ToastKind::Error] {
                template data-coronatio-toast-template=(kind.name()) {
                    (VisibleToast { kind, message: String::new() })
                }
            }
        }
    }
}

/// A visible notification element, distinct from a toast request.
#[derive(Clone, Debug)]
pub struct VisibleToast {
    pub kind: ToastKind,
    pub message: String,
}

impl VisibleToast {
    /// Render a specimen without registering it with the host's toast listeners.
    pub fn render_inert(&self) -> Markup {
        self.render_with_marker(false)
    }

    fn render_with_marker(&self, host_managed: bool) -> Markup {
        let (role, icon) = match self.kind {
            ToastKind::Info => ("status", "ℹ️"),
            ToastKind::Success => ("status", "✅"),
            ToastKind::Warning => ("alert", "⚠️"),
            ToastKind::Error => ("alert", "❌"),
        };
        html! {
            div class=(format!("toast {}", self.kind.name())) data-coronatio-toast=[host_managed.then_some("")]
                tabindex=[host_managed.then_some("0")] role=(role) {
                span class="toast-icon" aria-hidden="true" { (icon) }
                span class="toast-message" { (&self.message) }
            }
        }
    }
}

impl Render for VisibleToast {
    fn render(&self) -> Markup {
        self.render_with_marker(true)
    }
}

/// A rendered slot lifecycle state; nested children may issue requests.
#[derive(Clone)]
pub enum SlotLifecycle {
    Pending {
        children: Vec<SkeletonChild>,
        message: String,
    },
    Ready {
        updated_at: Option<u64>,
        content: Markup,
    },
    Fault {
        error: String,
        children: Vec<SkeletonChild>,
        message: String,
        retry_guest: String,
        retry_key: String,
    },
}

/// The visible state of a scaffold slot.
#[derive(Clone)]
pub struct ScaffoldSlot {
    guest_id: String,
    pub name: String,
    pub placeholder: Option<String>,
    pub fill: Option<String>,
    pub state: SlotLifecycle,
}

impl ScaffoldSlot {
    /// Create a lifecycle slot with a validated guest identity and slot name.
    pub fn new(
        guest_id: impl Into<String>,
        name: impl Into<String>,
        state: SlotLifecycle,
    ) -> Result<Self, String> {
        let guest_id = guest_id.into();
        if !valid_scaffold_guest_id(&guest_id) {
            return Err("guest id must match ^[a-z0-9][a-z0-9-]*$".into());
        }
        Ok(Self {
            guest_id,
            name: valid_scaffold_slot_name(name.into())?,
            placeholder: None,
            fill: None,
            state,
        })
    }
}

impl Render for ScaffoldSlot {
    fn render(&self) -> Markup {
        let (state, updated, error, busy, invalid) = match &self.state {
            SlotLifecycle::Pending { .. } => ("pending", None, None, "true", None),
            SlotLifecycle::Ready { updated_at, .. } => {
                ("ready", *updated_at, None, "false", None)
            }
            SlotLifecycle::Fault { error, .. } => {
                ("fault", None, Some(error.as_str()), "false", Some("true"))
            }
        };
        html! {
            div class="ui-slot" data-scaffold-slot=(&self.name)
                data-scaffold-placeholder=[self.placeholder.as_deref()]
                data-scaffold-fill=[self.fill.as_deref()]
                data-scaffold-state=(state) data-scaffold-updated-at=[updated]
                data-scaffold-error=[error] aria-busy=(busy) aria-invalid=[invalid] {
                @match &self.state {
                    SlotLifecycle::Pending { children, message } => {
                        @for child in children { (render_skeleton_child(child, &self.guest_id)) }
                        div class="scaffold-slot-pending" data-scaffold-status="pending" role="status" { (message) }
                    }
                    SlotLifecycle::Ready { content, .. } => { (content.clone()) }
                    SlotLifecycle::Fault { children, message, retry_guest, retry_key, .. } => {
                        @for child in children { (render_skeleton_child(child, &self.guest_id)) }
                        div class="scaffold-slot-fault" data-scaffold-status="fault" role="alert" {
                            span { (message) }
                            button type="button" class="scaffold-slot-retry" data-scaffold-retry=(retry_guest) data-scaffold-read-key=(retry_key) { "Retry" }
                        }
                    }
                }
            }
        }
    }
}
