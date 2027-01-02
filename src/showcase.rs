//! Builder-generated examples of the crown's primitive specimens.
//!
//! Specimens use the kit's public builders, including visible lifecycle states.
use crate::ux::*;
use crate::{html, Markup, Render};
pub use crate::test_tab::test_tab;
use maud::PreEscaped;

fn rendered(parts: Vec<Markup>) -> Markup {
    PreEscaped(parts.into_iter().map(Markup::into_string).collect())
}

fn sample_badge(text: &str, tone: Option<Tone>, size: Option<Size>) -> Badge {
    Badge {
        text: text.into(),
        tone,
        size,
        pill: false,
        outline: false,
        hx: Hx::default(),
        seats: Vec::new(),
    }
}

/// Render the breadcrumbs specimens.
pub fn breadcrumbs() -> Markup {
    rendered(vec![Breadcrumbs {
        label: "Test directory path".into(),
        items: vec![
            Breadcrumb {
                text: "nas".into(),
                path: "/mnt/nas".into(),
                current: false,
            },
            Breadcrumb {
                text: "media".into(),
                path: "/mnt/nas/media".into(),
                current: false,
            },
            Breadcrumb {
                text: "kids".into(),
                path: "/mnt/nas/media/kids".into(),
                current: true,
            },
        ],
        delegated: true,
        hx: Hx::default(),
        seats: Vec::new(),
    }
    .render()])
}

/// Render the collapsible specimens.
pub fn collapsible() -> Markup {
    let make = |summary: &str, content: &str, preformatted, open, delegated| Collapsible {
        summary: summary.into(),
        content: content.into(),
        preformatted,
        open,
        delegated,
        hx: Hx::default(),
        seats: Vec::new(),
    };
    rendered(vec![
        make(
            "Open details",
            "Composable details content.",
            false,
            false,
            false,
        )
        .render(),
        make(
            "Open by default",
            "receipt: test.component.collapsible.v1",
            true,
            true,
            false,
        )
        .render(),
        make(
            "Interactive collapsible",
            "Click summary to open or close.",
            false,
            false,
            true,
        )
        .render(),
    ])
}

/// Render the modal specimens.
pub fn modal() -> Markup {
    let mut medium = Dialog::new(
        DialogId::new("ux-modal-demo-title-dialog").expect("static dialog id"),
        "Medium modal",
        DialogSize::Medium,
        html! { p { "Regular dialog body." } },
    ).with_action_row(ActionRow::new(
        Button { tone: Some(ButtonTone::Secondary), ..Button::dismiss("Cancel") },
        Button::dismiss("Confirm"),
    ));
    medium.close_label = "Close modal".into();
    let id = DialogId::new("ux-dialog-form-rhythm").expect("static dialog id");
    let form = Form::render_dialog("ux-dialog-form-rhythm-form", html! {
            (Select {
                label: "List".into(),
                options: vec!["Allowed websites".into(), "Blocked websites".into()],
                ..Select::default()
            })
            div class="ui-inline-add-row" {
                (Input {
                    label: Some("Website".into()),
                    placeholder: Some("example.com".into()),
                    ..Input::default()
                })
                (Button { button_type: true, size: Some(Size::Medium), ..Button::new("Add") })
            }
            p { "Example only. Nothing is sent or saved." }
    });
    rendered(vec![
        medium.render(),
        Button {
            crown_dialog_open: Some(id.clone()),
            tone: Some(ButtonTone::Secondary),
            ..Button::new("Open form rhythm dialog")
        }.render(),
        Dialog::new(id, "Form rhythm", DialogSize::Medium, form).render(),
    ])
}

/// Render the row-info-tile specimens.
pub fn row_info_tile() -> Markup {
    rendered(vec![
        RowInfoTile {
            kind: RowKind::Info {
                icon: "📁".into(),
                name: "Documents".into(),
                detail: Some("Folder".into()),
                badges: vec![],
            },
            hx: Hx::default(),
        }
        .render(),
        RowInfoTile {
            kind: RowKind::Info {
                icon: "📄".into(),
                name: "report.pdf".into(),
                detail: None,
                badges: vec![
                    sample_badge("PDF", Some(Tone::Primary), None),
                    sample_badge("2.3 MB", Some(Tone::Info), None),
                ],
            },
            hx: Hx::default(),
        }
        .render(),
        RowInfoTile {
            kind: RowKind::Selected {
                checked: true,
                text: "📁 Old".into(),
                badge: sample_badge("Directory", Some(Tone::Success), None),
            },
            hx: Hx::default(),
        }
        .render(),
        RowInfoTile {
            kind: RowKind::Clickable {
                text: "📁 Clickable Folder".into(),
                hint: "Double-click to open".into(),
            },
            hx: Hx::default(),
        }
        .render(),
        RowInfoTile {
            kind: RowKind::Error {
                text: "⚠️ Error File".into(),
                badge: sample_badge("Error", Some(Tone::Danger), None),
            },
            hx: Hx::default(),
        }
        .render(),
    ])
}

/// Render the select specimens.
pub fn select() -> Markup {
    let make =
        |label: &str, options: &[&str], required, disabled, delegated, error: Option<&str>| {
            Select {
                label: label.into(),
                options: options.iter().map(|value| (*value).into()).collect(),
                required,
                disabled,
                delegated,
                error: error.map(str::to_owned),
                ..Select::default()
            }
        };
    rendered(vec![
        make(
            "Select Device to Update",
            &[
                "Select a device",
                "sdb - 🔒 Unlocked",
                "sdc - 🔒 Unlocked",
                "sdd - 🔒 Locked",
            ],
            false,
            false,
            true,
            None,
        )
        .render(),
        make(
            "Strategy",
            &[
                "Select a strategy",
                "Safe Key Rotation",
                "Replace Primary Key",
                "Add to Slot 2",
            ],
            false,
            false,
            true,
            None,
        )
        .render(),
        make(
            "Required Selection",
            &["Please select an option", "Option 1"],
            true,
            false,
            false,
            None,
        )
        .render(),
        make(
            "Select with Error",
            &["Select an option"],
            false,
            false,
            false,
            Some("This field is required"),
        )
        .render(),
        make(
            "Disabled Selection",
            &["Selected Option"],
            false,
            true,
            false,
            None,
        )
        .render(),
    ])
}

/// Render the table specimens.
pub fn table() -> Markup {
    let run = DialogId::new("test-table-run-health-monitor").expect("static dialog id");
    let backup = DialogId::new("test-table-inspect-backup-sync").expect("static dialog id");
    let generator = DialogId::new("test-table-inspect-data-generator").expect("static dialog id");
    let action = |text: &str, dialog: &DialogId| Button {
        size: Some(Size::Small),
        button_type: true,
        crown_dialog_open: Some(dialog.clone()),
        ..Button::new(text)
    };
    let table = Table {
        headers: ["Name", "Status", "Version", "Action"]
            .map(str::to_owned)
            .to_vec(),
        rows: vec![
            vec![
                Cell::Text("Health Monitor".into()),
                Cell::Badge(sample_badge("active", Some(Tone::Success), None)),
                Cell::Text("1.2.0".into()),
                Cell::Button(action("Run", &run)),
            ],
            vec![
                Cell::Text("Backup Sync".into()),
                Cell::Badge(sample_badge("idle", Some(Tone::Secondary), None)),
                Cell::Text("2.10.0".into()),
                Cell::Button(action("Inspect", &backup)),
            ],
            vec![
                Cell::Text("Data Generator".into()),
                Cell::Badge(sample_badge("warning", Some(Tone::Warning), None)),
                Cell::Text("1.10.0".into()),
                Cell::Button(action("Inspect", &generator)),
            ],
        ],
        unsortable_columns: vec![3],
        thead_seats: vec![crate::fragment::DataSeat::new("data-test-table-head", None).expect("valid specimen seat")],
        ..Table::default()
    };
    rendered(vec![
        table.render(),
        Dialog::new(run, "Run Health Monitor", DialogSize::Medium,
            html! { p { "This example opens a dialog without starting the service." } }).render(),
        Dialog::new(backup, "Inspect Backup Sync", DialogSize::Medium,
            html! { p { "Backup Sync is idle." } }).render(),
        Dialog::new(generator, "Inspect Data Generator", DialogSize::Medium,
            html! { p { "Data Generator needs attention." } }).render(),
    ])
}
