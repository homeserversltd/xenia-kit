//! Category C showcase content: the kit's base composites.
//!
//! No HTML element tags or class values are authored here.
use crate::composite::{SecretTile, SecretTileField, SecretTileFieldKind, SecretTileSeats, SecretTiles};
use crate::{
    composite::{
        update_other_modules,
        Band, BlockGauge, BlockGaugeCell, BlockGaugeState, DeviceTile, DeviceTileGauge, DeviceTiles,
        Choice, ChoiceOption,
        EmptyState, LineChart, MarkTone, RoleMark, ScaleTone, SettingField, SettingForm, SettingRow, SettingRowSeats, SettingRows,
        SettingState, Segmented, SegmentedOption, StatTile, StatTileToggle, StatTiles, StatusMark, StatusTile, StatusTiles, SubTab, SubTabs,
        Switch, UpdateCard, UpdateCards, UpdateHistoryFailure, UpdateHistoryList, UpdateModuleBubble,
        UpdateOutcomePill, UpdateOutcomeStrip, UpdateOutcomeTone, UpdateReceiptItem, UpdateRunItem,
        UpdateModeDelta, UpdateSafeBreaker, UpdateSafeMode,
        UsageBar, UsageBarState, UsageBars, UtilityRow, UtilityRows,
    },
    fragment::DataSeat,
    layout::{ShowcaseGrid, ShowcaseItem},
    present::Paragraph,
    ux::{Button, ButtonTone, Size},
    Markup, Render,
};

fn item(title: &str, builder: &str, content: Markup) -> Markup {
    ShowcaseItem { title: title.into(), builder: Some(builder.into()), content }.render()
}

fn grid(items: impl IntoIterator<Item = Markup>) -> Markup {
    let items: Vec<Markup> = items.into_iter().collect();
    ShowcaseGrid { content: maud::html! { @for item in &items { (item) } } }.render()
}

fn tile(label: &str, reading: &str, percent: Option<u8>, detail: Option<&str>) -> StatTile {
    StatTile {
        percent,
        detail: detail.map(Into::into),
        ..StatTile::new(label, reading)
    }
}

fn system_tiles() -> StatTiles {
    StatTiles {
        label: "System".into(),
        tiles: vec![
            tile("CPU", "26%", Some(26), None),
            tile("RAM", "15%", Some(15), Some("1.7 GiB of 11.4 GiB")),
            tile("Disk /", "93%", Some(93), Some("422.6 GiB of 454.5 GiB")),
            tile("Temperature", "47.6 °C", None, None),
            tile("Uptime", "1d 14h 42m", None, None),
        ],
        ..StatTiles::default()
    }
}

pub(super) fn stat_tiles() -> Markup {
    let states = StatTiles {
        label: "Tile states".into(),
        tiles: vec![
            tile("Normal", "42%", Some(42), Some("below the warning line")),
            tile("At the line", "90%", Some(90), Some("warning starts at 90")),
            tile("Full", "100%", Some(100), Some("the fill reaches the end")),
            tile("Unavailable", "—", None, Some("no reading yet")),
        ],
        ..StatTiles::default()
    };
    let raised = |label, glyph: &str, reading, percent, unit: Option<&str>, band| StatTile {
        raised: true,
        glyph: Some(glyph.into()),
        percent,
        unit: unit.map(Into::into),
        band,
        ..StatTile::new(label, reading)
    };
    let raised_readings = StatTiles {
        label: "Raised readings".into(),
        tiles: vec![
            raised("CPU", "↗", "26%", Some(26), None, None),
            raised("RAM", "◒", "76%", Some(76), None, None),
            raised("Disk /", "⌂", "93%", Some(93), None, None),
            raised("Load", "↗", "1.3", None, None, Some(Band::Calm)),
            raised("Network", "⇅", "553.6", None, Some("KiB/s"), None),
            raised("Temperature", "℃", "47.6", None, Some("°C"), None),
        ],
        ..StatTiles::default()
    };
    let row_tile = |label, reading, percent, unit: Option<&str>| StatTile {
        raised: true,
        percent,
        unit: unit.map(Into::into),
        ..StatTile::new(label, reading)
    };
    let readings_in_a_row = StatTiles {
        label: "Readings in a row".into(),
        row: true,
        tiles: vec![
            row_tile("Load · 1 min", "0.6", None, None),
            row_tile("Memory", "11", Some(11), Some("%")),
            row_tile("Root /", "92", Some(92), Some("%")),
            StatTile {
                seats: crate::composite::StatTileSeats {
                    unit: vec![DataSeat::new("data-unit", None).expect("valid seat")],
                    ..Default::default()
                },
                ..row_tile("Network", "42.0", None, Some("KiB/s"))
            },
            row_tile("CPU °C", "46.0", None, None),
        ],
    };
    let toggle_tile = |label: &str, reading: &str, checked, disabled| StatTile {
        toggle: Some(StatTileToggle {
            aria_label: label.into(),
            checked,
            disabled,
            ..StatTileToggle::default()
        }),
        ..StatTile::new(label, reading)
    };
    let toggleable = StatTiles {
        label: "Toggleable tiles".into(),
        row: true,
        tiles: vec![
            toggle_tile("Tailscale", "CONNECTED", true, false),
            toggle_tile("Start at boot", "Enabled", true, false),
            toggle_tile("Service", "Stopped", false, false),
            toggle_tile("Unavailable", "Loading…", false, true),
        ],
    };
    let semantic = StatTiles {
        label: "Semantic status tiles".into(),
        tiles: vec![
            StatTile {
                tone: Some(ScaleTone::Success),
                status_mark: Some(StatusMark::new(MarkTone::Good, "Connected")),
                toggle: Some(StatTileToggle { aria_label: "Connection".into(), checked: true, ..Default::default() }),
                seats: crate::composite::StatTileSeats {
                    status_mark: vec![DataSeat::new("data-test-status-mark", None).expect("valid seat")],
                    ..Default::default()
                },
                ..StatTile::default()
            },
            StatTile {
                tone: Some(ScaleTone::Muted),
                toggle: Some(StatTileToggle { aria_label: "Start automatically".into(), ..Default::default() }),
                detail: Some("Start automatically".into()),
                ..StatTile::default()
            },
            StatTile { tone: Some(ScaleTone::Warning), ..StatTile::new("Attention", "Pending") },
            StatTile { tone: Some(ScaleTone::Error), ..StatTile::new("Service", "Stopped") },
            StatTile { tone: Some(ScaleTone::Accent), ..StatTile::new("Activity", "Running") },
            StatTile { tone: Some(ScaleTone::Info), ..StatTile::new("Queue", "Ready") },
        ],
        ..StatTiles::default()
    };
    grid([
        item("System readings", "xenia_kit::composite::StatTiles", system_tiles().render()),
        item("States", "xenia_kit::composite::StatTiles", states.render()),
        item("Raised readings", "xenia_kit::composite::StatTiles", raised_readings.render()),
        item("Readings in a row", "xenia_kit::composite::StatTiles", readings_in_a_row.render()),
        item("Toggleable tiles", "xenia_kit::composite::StatTiles", toggleable.render()),
        item("Semantic tiles", "xenia_kit::composite::StatTiles", semantic.render()),
    ])
}

pub(super) fn status_tiles() -> Markup {
    StatusTiles {
        label: "Sample statuses".into(),
        wide: true,
        tiles: vec![
            StatusTile {
                mark: Some(StatusMark::new(MarkTone::Good, "Ready")),
                reading: Some("24 of 24".into()),
                lines: vec!["Checks passed: 24".into(), "Checks failed: 0".into()],
                ..StatusTile::new("Sample counter")
            },
            StatusTile {
                mark: Some(StatusMark::new(MarkTone::Moving, "Working")),
                lines: vec!["Total: 12".into(), "Complete: 7".into(), "Remaining: 5".into()],
                ..StatusTile::new("Sample queue")
            },
            StatusTile {
                mark: Some(StatusMark::new(MarkTone::Stopped, "Stopped")),
                ..StatusTile::new(
                    "Sample task with a deliberately long name that extends past the available title space",
                )
            },
            StatusTile {
                mark: Some(StatusMark::new(MarkTone::Idle, "Unknown")),
                ..StatusTile::new("Sample feed")
            },
        ],
    }
    .render()
}

pub(super) fn device_tiles() -> Markup {
    DeviceTiles {
        label: "Sample devices".into(),
        tiles: vec![
            DeviceTile { line: "samplecamera.home.arpa".into(), label: "Sample camera, 192.168.123.7, not answering, pinned".into(), tone: MarkTone::Stopped, ..DeviceTile::new("Sample camera", ".7") },
            DeviceTile { line: "sampletv.home.arpa".into(), label: "Sample TV, 192.168.123.12, here now, pinned".into(), tone: MarkTone::Good, gauge: Some(DeviceTileGauge { label: "/".into(), level: 3, band: Some(Band::Calm) }), ..DeviceTile::new("Sample TV", ".12") },
            DeviceTile { line: "samplelaptop.home.arpa".into(), label: "Sample laptop, 192.168.123.34, not here, pinned".into(), tone: MarkTone::Idle, ..DeviceTile::new("Sample laptop", ".34") },
            DeviceTile { label: "Sample phone, 192.168.123.101, on a lease, not pinned yet".into(), tone: MarkTone::Moving, pinned: false, claim: Some("Claim".into()), ..DeviceTile::new("Sample phone", ".101") },
            DeviceTile { line: "sample-device-with-a-long-name.home.arpa".into(), label: "Sample device with a long name, 192.168.123.240, here now, pinned".into(), tone: MarkTone::Good, gauge: Some(DeviceTileGauge { label: "/".into(), level: 8, band: Some(Band::Hot) }), ..DeviceTile::new("Sample device with a deliberately long name that extends past the available tile space", ".240") },
        ],
        seats: vec![DataSeat::new("data-test-device-list", None).expect("valid specimen seat")],
    }.render()
}

pub(super) fn utility_rows() -> Markup {
    let button = |text: &str, tone| Button {
        text: text.into(), tone: Some(tone), size: Some(Size::Small), button_type: true,
        ..Button::default()
    };
    let secondary = ButtonTone::Secondary;
    UtilityRows {
        label: "Sample utilities".into(),
        rows: vec![
            UtilityRow {
                label: "Name".into(), state: "sample-laptop.home.arpa".into(),
                sub: Some("Other devices reach it by this name.".into()),
                actions: Some(maud::html! { (button("Add name", secondary)) (button("Remove", secondary)) }),
                ..UtilityRow::default()
            },
            UtilityRow {
                label: "Number".into(), state: ".34 · pinned".into(),
                sub: Some("Always gets this number.".into()),
                note: Some("Held by Internet access: set it to Open to change its number.".into()),
                actions: Some(maud::html! { (button("Change number…", secondary)) (button("Unpin", ButtonTone::Danger)) }),
                ..UtilityRow::default()
            },
            UtilityRow {
                label: "Wake".into(), state: "Last heard 6 min ago.".into(),
                actions: Some(button("Wake", secondary).render()),
                ..UtilityRow::default()
            },
            UtilityRow {
                label: "Health".into(), state: "Sample readings".into(),
                state_markup: Some(StatusMark::new(MarkTone::Good, "Answered").render()),
                note: Some("Sample readings".into()), note_hidden: true,
                body: Some(StatusMark::new(MarkTone::Good, "Answered").render()),
                ..UtilityRow::default()
            },
        ],
    }.render()
}

pub(super) fn segmented() -> Markup {
    let groups: &[(&str, &[&str])] = &[
        ("Two", &["Near", "Far"]),
        ("Three", &["Small", "Medium", "Large"]),
        ("Four", &["First", "Second", "Third", "A deliberately long choice that must be cut off"]),
    ];
    let mut items = Vec::new();
    for (group, words) in groups {
        for selected in 0..words.len() {
            let name = format!("segmented-{}-{}", group.to_lowercase(), selected);
            let mut choice = Segmented::new(&name, format!("{group} choices"));
            choice.busy = *group == "Three" && selected == 1;
            choice.options = words.iter().enumerate().map(|(index, word)| {
                let mut option = SegmentedOption::new(index.to_string(), *word);
                option.checked = index == selected;
                option
            }).collect();
            items.push(item(&format!("{group} — {}", selected + 1), "xenia_kit::composite::Segmented", choice.render()));
        }
    }
    grid(items)
}

pub(super) fn choice() -> Markup {
    grid([item("Sample update schedule", "xenia_kit::composite::Choice", Choice {
        name: "test-update-schedule".into(),
        label: "Sample update schedule".into(),
        options: vec![
            ChoiceOption {
                value: "automatic".into(),
                icon: "fa-clock".into(),
                title: "Automatic".into(),
                line: "Check for updates every day.".into(),
                checked: true,
                seats: vec![DataSeat::new("data-test-choice-option", None).expect("valid specimen seat")],
                input_seats: vec![DataSeat::new("data-test-choice-input", None).expect("valid specimen seat")],
                ..ChoiceOption::default()
            },
            ChoiceOption {
                value: "manual".into(),
                icon: "fa-hand-pointer".into(),
                title: "Manual".into(),
                line: "Check for updates only when requested.".into(),
                ..ChoiceOption::default()
            },
        ],
        ..Choice::default()
    }.render()), item("Upstream resolver", "xenia_kit::composite::Choice", Choice {
        name: "test-inline-resolver".into(),
        label: "Upstream resolver".into(),
        inline: true,
        options: vec![
            ChoiceOption { value: "quad9".into(), title: "Quad9".into(), line: "9.9.9.9, 149.112.112.112".into(), checked: true, ..ChoiceOption::default() },
            ChoiceOption { value: "cloudflare".into(), title: "Cloudflare".into(), line: "1.1.1.1, 1.0.0.1".into(), trailing: Some(crate::explain_dot!("Upstream resolver", "Choose one or more public upstreams.", Does, "This specimen composes addresses and encrypted-DNS state without changing resolver settings.").render()), seats: vec![DataSeat::new("data-explain-part", Some("resolver".into())).expect("valid specimen seat")], ..ChoiceOption::default() },
            ChoiceOption { value: "google".into(), title: "Google".into(), line: "8.8.8.8, 8.8.4.4".into(), disabled: true, ..ChoiceOption::default() },
        ],
        ..Choice::default()
    }.render())])
}

pub(super) fn switches() -> Markup {
    let switch = |label: &str, description: Option<&str>, checked: bool, disabled: bool| {
        Switch {
            label: label.into(),
            description: description.map(Into::into),
            checked,
            disabled,
            ..Switch::default()
        }
        .render()
    };
    grid([
        item("On", "xenia_kit::composite::Switch", switch("Wi-Fi radio", Some("Applies at once."), true, false)),
        item("Off", "xenia_kit::composite::Switch", switch("Wi-Fi radio", None, false, false)),
        item("Disabled", "xenia_kit::composite::Switch", switch("Wi-Fi radio", Some("No radio answered."), false, true)),
    ])
}

pub(super) fn empty_states() -> Markup {
    grid([
        item(
            "With a next step",
            "xenia_kit::composite::EmptyState",
            EmptyState {
                title: "No GPU on this box".into(),
                why: Some("Local models load into a graphics card's own memory.".into()),
                next: Some("Fit a GPU, and its memory slots appear here.".into()),
                action: None,
            }
            .render(),
        ),
        item(
            "With an action",
            "xenia_kit::composite::EmptyState",
            EmptyState {
                title: "No portals yet".into(),
                why: Some("A portal opens one of your services from here.".into()),
                next: None,
                action: Some(Button {
                    tone: Some(ButtonTone::Primary),
                    button_type: true,
                    ..Button::new("Add a portal")
                }),
            }
            .render(),
        ),
        item(
            "Nothing waiting",
            "xenia_kit::composite::EmptyState",
            EmptyState {
                title: "Nothing waiting".into(),
                why: Some("Every file this box watches is as it should be.".into()),
                ..EmptyState::default()
            }
            .render(),
        ),
    ])
}

pub(super) fn sub_tabs(depth: u8) -> Markup {
    let text = |line: &str| Paragraph { text: line.into() }.render();
    let inner = SubTabs {
        scope: "sub-tabs-specimen-nested".into(),
        label: "Nested sub-views".into(),
        depth: depth + 1,
        selected: None,
        tabs: vec![
            SubTab { id: "brain".into(), label: "Brain".into(), content: text("A nested group switches only its own views."), ..SubTab::default() },
            SubTab { id: "ear".into(), label: "Ear".into(), content: text("Its parent group keeps its selection."), ..SubTab::default() },
        ],
        ..SubTabs::default()
    };
    let outer = SubTabs {
        scope: "sub-tabs-specimen".into(),
        label: "Admin sub-views".into(),
        depth,
        selected: None,
        tabs: vec![
            SubTab { id: "system".into(), label: "System".into(), content: system_tiles().render(), ..SubTab::default() },
            SubTab { id: "secrets".into(), label: "Secrets".into(), content: text("Write-only fields live here, in place."), ..SubTab::default() },
            SubTab { id: "updates".into(), label: "Updates".into(), count: Some("3".into()), content: text("Waiting files, each as its diff."), ..SubTab::default() },
            SubTab { id: "memory".into(), label: "Memory".into(), content: inner.render(), ..SubTab::default() },
            SubTab { id: "wifi".into(), label: "Wi-Fi".into(), hidden: true, content: text("Hidden on a box with no radio."), ..SubTab::default() },
        ],
        ..SubTabs::default()
    };
    let trailing = SubTabs {
        scope: "sub-tabs-specimen-trailing".into(),
        label: "Device sub-views".into(),
        depth,
        tabs: ["Devices", "Groups", "History"].into_iter().map(|label| SubTab {
            id: label.to_lowercase(), label: label.into(), content: text(label), ..SubTab::default()
        }).collect(),
        trailing: Some(crate::ux::Toggle { label: Some("Anonymize".into()), ..Default::default() }.render()),
        ..SubTabs::default()
    };
    grid([item("In-place sub-views", "xenia_kit::composite::SubTabs", outer.render()), item("Shared control", "xenia_kit::composite::SubTabs", trailing.render())])
}

pub(super) fn setting_rows() -> Markup {
    let row = |label: &str, status: &str, state: SettingState| SettingRow {
        label: label.into(),
        status: Some(status.into()),
        state,
        field: Some(SettingField { name: "secret".into(), maxlength: Some(256), ..SettingField::default() }),
        action: Some(Button { disabled: true, ..Button::new("Set") }),
        ..SettingRow::default()
    };
    let mut connected = row("Forgejo token", "Connected to git.home.arpa", SettingState::Ok);
    connected.form = Some(SettingForm {
        action: "#".into(),
        seats: vec![DataSeat::new("data-setting-form", None).expect("valid seat")],
    });
    connected.seats = SettingRowSeats {
        status: vec![DataSeat::new("data-setting-status", None).expect("valid seat")],
        ..SettingRowSeats::default()
    };
    let mut password = row("Dashboard password", "Not set", SettingState::Unset);
    password.field = Some(SettingField { name: "dashboard_password".into(), minlength: Some(12), maxlength: Some(256), new_password: true });
    grid([
        item("Connected", "xenia_kit::composite::SettingRows", SettingRows { label: "Connected setting".into(), rows: vec![connected] }.render()),
        item("Unset", "xenia_kit::composite::SettingRows", SettingRows { label: "Unset setting".into(), rows: vec![row("API token", "Not set", SettingState::Unset)] }.render()),
        item("Error", "xenia_kit::composite::SettingRows", SettingRows { label: "Refused setting".into(), rows: vec![row("Forgejo token", "The box refused this token.", SettingState::Error)] }.render()),
        item("Saving", "xenia_kit::composite::SettingRows", SettingRows { label: "Saving setting".into(), rows: vec![row("API token", "Saving", SettingState::Saving)] }.render()),
        item("Secrets", "xenia_kit::composite::SettingRows", SettingRows { label: "Secrets".into(), rows: vec![password, row("Forgejo token", "Connected to git.home.arpa", SettingState::Ok), row("API token", "Not set", SettingState::Unset)] }.render()),
    ])
}

pub(super) fn secret_tiles() -> Markup {
    let marker = |name: &str| vec![DataSeat::new(name, None).expect("valid seat")];
    let tile = |label: &str, action: &str| SecretTile {
        label: label.into(),
        action: Button { disabled: true, ..Button::new(action) },
        form: SettingForm { action: "#".into(), seats: marker("data-secret-form") },
        seats: SecretTileSeats {
            status: marker("data-secret-status"),
            feedback: marker("data-secret-feedback"),
            word: marker("data-secret-word"),
        },
        ..SecretTile::default()
    };
    let password = |name: &str, label: &str, maxlength| SecretTileField {
        field: SettingField { name: name.into(), maxlength, ..SettingField::default() },
        label: Some(label.into()),
        ..SecretTileField::default()
    };
    SecretTiles {
        label: "Secrets".into(),
        tiles: vec![
            SecretTile {
                status: Some("Connected to Forgejo.".into()),
                state: SettingState::Ok,
                fields: vec![password("token", "Token", None)],
                ..tile("Forgejo token", "Set")
            },
            SecretTile {
                about: Some("For the voice bot".into()),
                state: SettingState::Ok,
                word: Some("Saved".into()),
                fields: vec![password("value", "Value", Some(511))],
                ..tile("OPENAI_KEY", "Replace")
            },
            SecretTile {
                fields: vec![
                    SecretTileField {
                        field: SettingField { name: "name".into(), maxlength: Some(64), ..SettingField::default() },
                        label: Some("Name".into()),
                        kind: SecretTileFieldKind::Text,
                        pattern: Some("[A-Za-z0-9_]{1,64}".into()),
                    },
                    SecretTileField {
                        field: SettingField { name: "about".into(), maxlength: Some(200), ..SettingField::default() },
                        label: Some("What it's for".into()),
                        kind: SecretTileFieldKind::Text,
                        pattern: None,
                    },
                    password("value", "Value", Some(511)),
                ],
                ..tile("Any named key", "Put")
            },
        ],
    }
    .render()
}

pub(super) fn update_cards() -> Markup {
    let waiting = UpdateCard {
        id: "sample-service-config".into(), path: "Sample service settings".into(),
        sentence: Some("Your file differs from the default.".into()),
        diff: Some("--- current\n+++ default\n-old: true\n+new: true\n unchanged".into()),
        ..UpdateCard::default()
    };
    let missing = UpdateCard { id: "missing".into(), path: "Secondary service settings".into(), ..UpdateCard::default() };
    let silenced = UpdateCard { id: "silenced".into(), path: "Kept service settings".into(), silenced: true, diff: Some("-old\n+new".into()), ..UpdateCard::default() };
    let list = |label: &str, cards| UpdateCards { label: label.into(), cards }.render();
    let tones = [
        (UpdateOutcomeTone::Ok, "OK: The update run completed successfully."),
        (UpdateOutcomeTone::Failed, "Failed: The update run reported a failure."),
        (UpdateOutcomeTone::Unknown, "Unknown: No outcome was recorded for this run."),
    ];
    let outcomes = |label: &str, interactive: bool| UpdateOutcomeStrip {
        label: label.into(),
        pills: tones
            .iter()
            .map(|&(tone, title)| UpdateOutcomePill {
                tone,
                title: interactive.then(|| title.into()),
                interactive,
                ..UpdateOutcomePill::default()
            })
            .collect(),
        ..UpdateOutcomeStrip::default()
    };
    grid([
        item("Waiting", "xenia_kit::composite::UpdateCards", list("Waiting file", vec![waiting.clone()])),
        item("No diff", "xenia_kit::composite::UpdateCards", list("File without diff", vec![missing.clone()])),
        item("Kept Mine", "xenia_kit::composite::UpdateCards", list("Kept file", vec![silenced.clone()])),
        item("File list", "xenia_kit::composite::UpdateCards", list("Updates", vec![waiting, UpdateCard { diff: Some("-before\n+after".into()), ..missing }, silenced])),
        item("Recent run outcomes", "xenia_kit::composite::UpdateOutcomeStrip", maud::html! {
            (Paragraph { text: "These example buttons show hover and keyboard focus. They don't open a run here.".into() })
            (outcomes("Interactive outcome buttons", true))
            (Paragraph { text: "Read-only badges show the same outcomes.".into() })
            (outcomes("Static outcome badges", false))
        }),
        item("Update history & activity", "xenia_kit::composite::UpdateHistoryList", maud::html! {
            (Paragraph { text: "Recent runs show what finished and what failed. The Copy buttons are for display here.".into() })
            (UpdateHistoryList {
                ordered: true,
                items: vec![
                    UpdateRunItem {
                        tone: UpdateOutcomeTone::Ok,
                        time: "09:42".into(),
                        meta: "38 seconds · 6 modules · 2 updated".into(),
                        extra_badges: vec!["Scheduled".into()],
                        ..UpdateRunItem::default()
                    }.render(),
                    UpdateRunItem {
                        tone: UpdateOutcomeTone::Failed,
                        time: "09:15".into(),
                        meta: "12 seconds · 6 modules · 2 failed".into(),
                        selected: true,
                        failures: vec![
                            UpdateHistoryFailure {
                                module: Some("update-engine".into()),
                                summary: Some("Could not download the update engine from any of 2 configured sources.".into()),
                                detail: Some("#1 Primary update source: TLS certificate error; #2 Mirror source: HTTP 404 Not Found".into()),
                                signal: "No update source answered".into(),
                                ..UpdateHistoryFailure::default()
                            },
                            UpdateHistoryFailure {
                                signal: "Web interface update did not finish".into(),
                                ..UpdateHistoryFailure::default()
                            },
                        ],
                        ..UpdateRunItem::default()
                    }.render(),
                ],
                ..UpdateHistoryList::default()
            })
            (Paragraph { text: "The activity list shows what changed for each module.".into() })
            (UpdateHistoryList {
                items: vec![
                    UpdateReceiptItem {
                        title: "file-sharing".into(),
                        tone: UpdateOutcomeTone::Ok,
                        time: "09:42".into(),
                        change: "Changed".into(),
                        ..UpdateReceiptItem::default()
                    }.render(),
                    UpdateReceiptItem {
                        title: "media-library".into(),
                        tone: UpdateOutcomeTone::Failed,
                        time: "09:15".into(),
                        change: "Unchanged".into(),
                        details: vec!["Signal: ready".into(), "Error: Health check did not answer.".into()],
                        copy_label: Some("Copy".into()),
                        ..UpdateReceiptItem::default()
                    }.render(),
                ],
                ..UpdateHistoryList::default()
            })
        }),
        item("Module bubbles & Safe mode breaker", "xenia_kit::composite::UpdateSafeBreaker", {
            let bubble = |title: &str, repo: &str, summary: &str, enabled, disabled| UpdateModuleBubble {
                title: title.into(),
                repo: Some(repo.into()),
                summary: Some(summary.into()),
                enabled,
                disabled,
                ..UpdateModuleBubble::default()
            };
            let breaker = UpdateSafeBreaker {
                mode: UpdateSafeMode::On,
                summary: "Safe mode is on in this example. Core update settings are read-only.".into(),
                bubbles: vec![
                    bubble("System components", "system-core", "Updates for the base system.", true, true),
                    bubble("Update tools", "updater", "Updates for the tools that install updates.", true, true),
                ],
                ..UpdateSafeBreaker::default()
            };
            let other = [
                bubble("Calibre Web", "calibreweb", "Updates for the ebook library.", true, false),
                bubble("Jellyfin", "jellyfin", "Updates for the media server.", false, false),
            ];
            maud::html! { (breaker) (update_other_modules(&other)) }
        }),
        item("Safe mode vs Developer mode", "xenia_kit::composite::UpdateModeDelta", UpdateModeDelta {
            manual_url: Some("/manual/how/update-modes/".into()),
            ..UpdateModeDelta::default()
        }.render()),
    ])
}

pub(super) fn usage_bars() -> Markup {
    let bar = |tag: &str, name: &str, reading: &str, value: u32, detail: Option<&str>, state, action| UsageBar {
        tag: tag.into(), name: name.into(), reading: reading.into(), value, max: 16,
        detail: detail.map(Into::into), state, action, ..UsageBar::default()
    };
    let gpu = UsageBars { label: "GPU memory".into(), bars: vec![
        bar("BRAIN", "ornith-1.5-9b-q6-k", "7 of 16 blocks", 7, Some("7 GiB · 7 blocks · port 8085"), UsageBarState::Filled, Some(Button { button_type: true, ..Button::new("Eject") })),
        bar("EMBED", "granite-embedding", "3 of 16 blocks", 3, Some("3 GiB · 3 blocks · port 8081"), UsageBarState::Filled, None),
        bar("EAR", "Empty", "0 of 16 blocks", 0, None, UsageBarState::Empty, None),
        bar("USED", "Used", "10 of 16 · 62%", 10, None, UsageBarState::Total, None),
    ] };
    grid([item("GPU · 16 GiB", "xenia_kit::composite::UsageBars", gpu.render())])
}

pub(super) fn block_gauge() -> Markup {
    use BlockGaugeState::{Free, Ghost, Held, Over};
    use ScaleTone::{Accent, Muted, Success, Warning};

    let cell = |tone, state| BlockGaugeCell { tone, state, ..BlockGaugeCell::default() };
    let graphics_card = BlockGauge {
        label: "Graphics card memory: 14 of 15 blocks, 93% used".into(),
        name: "GPU memory".into(),
        reading: "14 of 15 · 93%".into(),
        cells: [
            (8, Some(Accent), Held),
            (1, Some(Warning), Held),
            (4, Some(Success), Held),
            (1, Some(Muted), Held),
            (1, None, Free),
        ].into_iter().flat_map(|(count, tone, state)| vec![cell(tone, state); count]).collect(),
        ..BlockGauge::default()
    };
    let sentence = "ornith-1.5-9b-q6-k · BRAIN · needs 2 more blocks";
    let mut preview = graphics_card.clone();
    preview.label = format!("{}; {sentence}", graphics_card.label);
    preview.preview = Some(sentence.into());
    for block in &mut preview.cells {
        if block.tone == Some(Accent) {
            block.state = Ghost;
            block.released_tone = block.tone;
        } else if block.state == Free {
            *block = cell(Some(Accent), Ghost);
        }
    }
    preview.cells.extend([cell(Some(Accent), Over), cell(Some(Accent), Over)]);

    let small = BlockGauge {
        label: "GPU memory: 0 of 8 blocks, 0% used".into(),
        name: "GPU memory".into(),
        reading: "0 of 8 · 0%".into(),
        cells: vec![cell(None, Free); 8],
        ..BlockGauge::default()
    };
    let marks = maud::html! {
        @for (tone, word) in [(Accent, "BRAIN"), (Warning, "EMBED"), (Success, "EAR"), (Muted, "RERANK")] {
            (RoleMark::new(tone, word)) " "
        }
    };
    grid([
        item("Graphics card · 15 blocks", "xenia_kit::composite::BlockGauge", graphics_card.render()),
        item("Graphics card · 11-block BRAIN preview", "xenia_kit::composite::BlockGauge", preview.render()),
        item("8-block card", "xenia_kit::composite::BlockGauge", small.render()),
        item("Role marks", "xenia_kit::composite::RoleMark", marks),
    ])
}

pub(super) fn line_chart() -> Markup {
    let populated = LineChart {
        title: "Power · 60s".into(),
        subtitle: Some("Last 60s".into()),
        label: "Power consumption over the last 60 seconds".into(),
        points: vec![42.1, 44.2, 43.8, 46.5, 48.0, 47.4, 50.6, 54.0, 52.5, 55.9, 58.1, 61.2, 57.8, 60.0, 64.2, 68.4, 74.3, 70.1, 67.2, 65.0, 61.4, 59.0, 62.1, 58.7],
        ..LineChart::default()
    };
    let waiting = LineChart {
        title: "Waiting for samples".into(),
        label: "Waiting for power samples".into(),
        points: vec![],
        ..LineChart::default()
    };
    grid([item("Power · 60s", "xenia_kit::composite::LineChart", populated.render()), item("Waiting for samples", "xenia_kit::composite::LineChart", waiting.render())])
}
