//! Shared, write-only key-management dialog and independently swappable body.
use maud::{html, Markup, Render};
use crate::composite::{BubbleCard, DrillDown, DrillDownSeats, DrillDownView, DrillDownViewSeats};
use crate::fragment::{seat, DataSeat};
use crate::ux::{Badge, Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Form, Hx, Input, Size, Tone};

#[derive(Clone, Debug, Default)]
pub enum KeyEntryState { Set, #[default] Unset, Unavailable }
impl KeyEntryState {
    fn name(&self) -> &'static str { match self { Self::Set => "set", Self::Unset => "unset", Self::Unavailable => "unavailable" } }
    fn label(&self) -> &'static str { match self { Self::Set => "Set", Self::Unset => "Not set", Self::Unavailable => "Unavailable" } }
    fn prompt(&self) -> &'static str { match self { Self::Set => "This key is set. Would you like to change it?", Self::Unset => "This key is not set yet. Set it below.", Self::Unavailable => "Key status is unavailable. You can still set it below." } }
}

#[derive(Clone, Debug)]
pub enum KeyFormKind {
    Credentials { username_name: String, password_name: String, username_label: String, password_label: String, verify_label: String },
    PasswordChange { old_name: String, new_name: String, old_label: String, new_label: String, verify_label: String },
    SecretValue { value_name: String, value_label: String, verify_label: String, minlength: Option<usize>, maxlength: Option<usize> },
    AddKey { name_field: String, about_field: String, value_field: String, name_pattern: Option<String> },
}
#[derive(Clone, Debug, Default)]
pub struct KeyFormTarget {
    pub action: Option<String>, pub hx: Option<Hx>, pub hidden_fields: Vec<(String, String)>,
    pub submit_label: String, pub seats: Vec<DataSeat>, pub submit_seats: Vec<DataSeat>,
}
#[derive(Clone, Debug, Default)]
pub struct KeyDeleteAction {
    pub label: String, pub confirm: Option<String>, pub action: Option<String>, pub hx: Option<Hx>,
    pub hidden_fields: Vec<(String, String)>, pub seats: Vec<DataSeat>, pub button_seats: Vec<DataSeat>,
}
#[derive(Clone, Debug)]
pub struct KeyEntry {
    pub id: String, pub label: String, pub about: Option<String>, pub state: KeyEntryState,
    pub status_label: Option<String>, pub prompt: Option<String>, pub form_kind: KeyFormKind,
    pub form: KeyFormTarget, pub delete: Option<KeyDeleteAction>, pub tile_seats: Vec<DataSeat>,
}
#[derive(Clone, Debug, Default)]
pub enum VaultAutoUnlockState { Enabled, Disabled, Unmounted, #[default] Unavailable }

/// A caller-supplied mutation target owns authorization, payload and clearing the
/// current password as soon as native FormData or HTMX has captured it. Do not
/// attach data-keys-modal-form: that handler requires a duplicate-secret field.
#[derive(Clone, Debug, Default)]
pub struct VaultAutoUnlockSection {
    pub state: VaultAutoUnlockState,
    pub note: Option<String>,
    pub enable_form: Option<KeyFormTarget>,
    pub disable_form: Option<KeyFormTarget>,
    pub password_field: String,
    pub password_label: String,
    pub disable_prompt: Option<String>,
    pub seats: Vec<DataSeat>,
}

#[derive(Clone, Debug, Default)]
pub struct YourKeysBody {
    pub blurb: String, pub status_message: Option<String>, pub status_error: bool,
    pub entries: Vec<KeyEntry>, pub add_entry: Option<KeyEntry>, pub seats: Vec<DataSeat>,
    pub vault_auto_unlock: Option<VaultAutoUnlockSection>,
}
#[derive(Clone)]
pub struct YourKeysModal {
    pub id: DialogId, pub title: String, pub size: DialogSize, pub body: YourKeysBody, pub dialog_seats: DialogSeats,
}
impl std::fmt::Debug for YourKeysModal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("YourKeysModal").field("id", &self.id).field("title", &self.title)
            .field("size", &self.size).field("body", &self.body).finish_non_exhaustive()
    }
}
impl YourKeysModal {
    pub fn new(id: DialogId, body: YourKeysBody) -> Self {
        Self { id, title: "Your Keys".into(), size: DialogSize::Large, body, dialog_seats: DialogSeats::default() }
    }
}
fn data(name: &str, value: Option<String>) -> DataSeat { DataSeat::new(name, value).expect("static keys modal seat") }
fn hidden(fields: &[(String, String)]) -> Markup { html! { @for (name, value) in fields { input type="hidden" name=(name) value=(value); } } }
fn field(label: &str, name: &str, kind: &str, required: bool, autocomplete: &str, seats: Vec<DataSeat>, pattern: Option<String>, min: Option<usize>, max: Option<usize>) -> Markup {
    Input { label: Some(label.into()), name: Some(name.into()), kind: Some(kind.into()), required,
        autocomplete: Some(autocomplete.into()), seats, pattern, minlength: min, maxlength: max, ..Input::default() }.render()
}
fn secret_fields(kind: &KeyFormKind) -> Markup {
    let primary = |label: &str, name: &str, min, max| field(label, name, "password", true, "new-password", vec![data("data-keys-secret-primary", None)], None, min, max);
    let verify = |label: &str, name: &str, min, max| field(label, &format!("{name}_verify"), "password", true, "new-password", vec![data("data-keys-secret-verify", None)], None, min, max);
    match kind {
        KeyFormKind::Credentials { username_name, password_name, username_label, password_label, verify_label } => html! {
            (field(username_label, username_name, "text", true, "off", vec![data("data-keys-clear-on-reset", None)], None, None, None))
            (primary(password_label, password_name, None, None)) (verify(verify_label, password_name, None, None))
        },
        KeyFormKind::PasswordChange { old_name, new_name, old_label, new_label, verify_label } => html! {
            (field(old_label, old_name, "password", true, "current-password", vec![], None, None, None))
            (primary(new_label, new_name, None, None)) (verify(verify_label, new_name, None, None))
        },
        KeyFormKind::SecretValue { value_name, value_label, verify_label, minlength, maxlength } => html! {
            (primary(value_label, value_name, *minlength, *maxlength)) (verify(verify_label, value_name, *minlength, *maxlength))
        },
        KeyFormKind::AddKey { name_field, about_field, value_field, name_pattern } => html! {
            (field("Key Name", name_field, "text", true, "off", vec![], name_pattern.clone(), None, None))
            (field("About (optional, not secret)", about_field, "text", false, "off", vec![], None, None, None))
            (primary("Key Value", value_field, None, None)) (verify("Verify Key Value", value_field, None, None))
        },
    }
}
fn detail(entry: &KeyEntry) -> Markup {
    let mut seats = entry.form.seats.clone(); seats.push(data("data-keys-modal-form", None));
    let mut submit_seats = entry.form.submit_seats.clone(); submit_seats.push(data("data-keys-submit", None));
    let form = Form { method_post: true, action: entry.form.action.clone(), hx: entry.form.hx.clone().unwrap_or_default(),
        autocomplete: Some("off".into()), seats, body: html! {
            (hidden(&entry.form.hidden_fields))
            div data-dialog-form-fields { (secret_fields(&entry.form_kind)) p class="ui-keys-match" data-keys-match aria-live="polite" {} }
            div class="ui-keys-actions" {
                (Button { tone: Some(ButtonTone::Secondary), button_type: true, seats: vec![data("data-ui-drilldown-back", None)], ..Button::new("Cancel") })
                (Button { tone: Some(ButtonTone::Primary), disabled: true, seats: submit_seats, ..Button::new(&entry.form.submit_label) })
            }
        }, ..Form::default() };
    // Callers must only supply a delete action for user-managed, deletable keys.
    let delete_form = entry.delete.as_ref().filter(|_| matches!(entry.form_kind, KeyFormKind::SecretValue { .. } | KeyFormKind::Credentials { .. })).map(|delete| {
        let mut hx = delete.hx.clone().unwrap_or_default();
        let confirm = delete.confirm.clone().or_else(|| hx.confirm.clone()).unwrap_or_else(|| "Delete this key?".into());
        if hx.confirm.is_none() { hx.confirm = Some(confirm.clone()); }
        let mut seats = delete.seats.clone();
        seats.push(data("data-confirm", Some(confirm)));
        Form { method_post: true, action: delete.action.clone(), hx, seats,
            body: html! { (hidden(&delete.hidden_fields)) (Button { tone: Some(ButtonTone::Danger), seats: delete.button_seats.clone(), ..Button::new(&delete.label) }) }, ..Form::default() }.render()
    });
    html! { div class="ui-keys-detail" {
        p class="ui-keys-prompt" { (entry.prompt.as_deref().unwrap_or(entry.state.prompt())) }
        @if let Some(note) = &entry.about { p { (note) } }
        (form)
        @if let Some(delete) = delete_form { div class="ui-keys-danger-zone" { (delete) } }
    } }
}
fn vault_auto_unlock_card(section: &VaultAutoUnlockSection) -> Markup {
    let (label, tone, default_note) = match section.state {
        VaultAutoUnlockState::Enabled => ("Enabled", Tone::Success, "The vault unlocks automatically on boot."),
        VaultAutoUnlockState::Disabled => ("Disabled", Tone::Warning, "The vault requires unlocking after boot."),
        VaultAutoUnlockState::Unmounted => ("Unmounted", Tone::Warning, "Mount the vault to change auto-unlock."),
        VaultAutoUnlockState::Unavailable => ("Unavailable", Tone::Secondary, "Auto-unlock status is unavailable."),
    };
    let action = match section.state {
        VaultAutoUnlockState::Disabled => section.enable_form.as_ref().map(|target| Form {
            method_post: true, action: target.action.clone(), hx: target.hx.clone().unwrap_or_default(),
            seats: target.seats.clone(), body: html! {
                (hidden(&target.hidden_fields))
                div class="ui-keys-actions" {
                    (Button { tone: Some(ButtonTone::Primary), seats: target.submit_seats.clone(), ..Button::new("Enable Auto-Unlock") })
                }
            }, ..Form::default()
        }.render()),
        VaultAutoUnlockState::Enabled => Some(html! { div class="ui-keys-actions" {
            (Button { tone: Some(ButtonTone::Secondary), button_type: true,
                seats: vec![data("data-ui-drilldown-open", Some("vault-auto-unlock-disable".into()))],
                ..Button::new("Disable Auto-Unlock") })
        } }),
        VaultAutoUnlockState::Unmounted | VaultAutoUnlockState::Unavailable => None,
    };
    BubbleCard {
        seats: section.seats.clone(), body: html! {
            div class="ui-keys-vault-row" {
                div class="ui-keys-vault-copy" {
                    header class="ui-bubble-card__head ui-keys-vault-head" {
                        strong class="ui-bubble-card__title" { "Vault Auto-Unlock on Boot" }
                        (Badge { text: label.into(), tone: Some(tone), pill: true,
                            size: Some(Size::Small), outline: true, ..Badge::default() })
                    }
                    p class="ui-keys-vault-note" { (section.note.as_deref().unwrap_or(default_note)) }
                }
                @if let Some(action) = action { div class="ui-keys-vault-action" { (action) } }
            }
        }, ..BubbleCard::default()
    }.render()
}

fn vault_auto_unlock_detail(section: &VaultAutoUnlockSection) -> Markup {
    let name = if section.password_field.is_empty() { "passphrase" } else { &section.password_field };
    let label = if section.password_label.is_empty() { "Current Vault Password" } else { &section.password_label };
    let target = section.disable_form.as_ref();
    let body = html! {
        @if let Some(target) = target { (hidden(&target.hidden_fields)) }
        div data-dialog-form-fields {
            (field(label, name, "password", true, "current-password", vec![], None, None, None))
        }
        div class="ui-keys-actions" {
            (Button { tone: Some(ButtonTone::Secondary), button_type: true,
                seats: vec![data("data-ui-drilldown-back", None)], ..Button::new("Cancel") })
            (Button { tone: Some(ButtonTone::Primary), seats: target.map(|t| t.submit_seats.clone()).unwrap_or_default(),
                ..Button::new("Confirm") })
        }
    };
    let form = if let Some(target) = target {
        Form { method_post: true, action: target.action.clone(), hx: target.hx.clone().unwrap_or_default(),
            autocomplete: Some("off".into()), seats: target.seats.clone(), body, ..Form::default() }.render()
    } else {
        // With no mutation target, the specimen closes its dialog without sending a request.
        Form::render_dialog("vault-auto-unlock-disable-preview", body)
    };
    html! { div class="ui-keys-detail" {
        p class="ui-keys-prompt" { (section.disable_prompt.as_deref().unwrap_or("Enter your current vault password to disable auto-unlock.")) }
        (form)
    } }
}

impl Render for YourKeysBody {
    fn render(&self) -> Markup {
        let tile = |entry: &KeyEntry, add: bool| seat(html! {
            button type="button" class=(if add { "ui-key-tile ui-key-tile--add" } else { "ui-key-tile" })
                data-ui-drilldown-open=(format!("key-{}", entry.id)) data-key-state=(entry.state.name()) {
                span class="ui-key-tile__head" { span class="ui-key-tile__label" { @if add { "+ Add a key" } @else { (&entry.label) } }
                    @if !add { span class="ui-key-tile__status" { (entry.status_label.as_deref().unwrap_or(entry.state.label())) } }
                }
                @if let Some(note) = &entry.about { span class="ui-key-tile__note" { (note) } }
            }
        }, &entry.tile_seats);
        let mut root = self.seats.clone(); root.push(data("data-ui-drilldown", None)); root.push(data("data-keys-modal-root", None));
        let mut views: Vec<DrillDownView> = self.entries.iter().chain(self.add_entry.iter()).map(|entry| DrillDownView {
            title: entry.label.clone(), body: detail(entry), seats: DrillDownViewSeats {
                section: vec![data("data-ui-drilldown-view", Some(format!("key-{}", entry.id)))],
                back: vec![data("data-ui-drilldown-back", None)], }, ..DrillDownView::default()
        }).collect();
        if let Some(section) = &self.vault_auto_unlock {
            if matches!(section.state, VaultAutoUnlockState::Enabled) {
                views.push(DrillDownView {
                    title: "Disable Auto-Unlock".into(), body: vault_auto_unlock_detail(section),
                    seats: DrillDownViewSeats {
                        section: vec![data("data-ui-drilldown-view", Some("vault-auto-unlock-disable".into()))],
                        back: vec![data("data-ui-drilldown-back", None)],
                    }, ..DrillDownView::default()
                });
            }
        }
        DrillDown { overview: html! { div class="ui-keys-overview" {
            @if let Some(status) = &self.status_message { p role="status" class=(if self.status_error { "ui-keys-status ui-keys-status--error" } else { "ui-keys-status" }) { (status) } }
            p class="ui-keys-blurb" { (&self.blurb) }
            @if let Some(section) = &self.vault_auto_unlock { (vault_auto_unlock_card(section)) }
            div class="ui-keys-grid" role="group" aria-label="Keys" { @for entry in &self.entries { (tile(entry, false)) } @if let Some(add) = &self.add_entry { (tile(add, true)) } }
        } }, views, seats: DrillDownSeats { root, overview: vec![data("data-ui-drilldown-view", Some("overview".into()))] }, ..DrillDown::default() }.render()
    }
}
impl Render for YourKeysModal {
    fn render(&self) -> Markup {
        let mut seats = self.dialog_seats.clone(); seats.dialog.push(data("data-keys-modal", None));
        Dialog::new(self.id.clone(), &self.title, self.size, self.body.render()).with_seats(seats).render()
    }
}
