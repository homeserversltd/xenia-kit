#[path="test_tab_a.rs"] mod categories_a;
#[path="test_tab_b.rs"] mod categories_b;
#[path="test_tab_c.rs"] mod categories_c;
use crate::{html, Markup, Fragment, Render, layout::*, status::*, motion::*, composite::{Guide, GuideLine, Exhibit, DetailFact, DetailGroup, DetailStatus, DetailSheet, MarkTone, StatusMark, NotificationTile, NotificationTiles, NoticeTone}, ux::{Badge, Button, ButtonTone, Toggle, Size, IconButton, Icon, Shape, LoadingSpinner, ToastKind, VisibleToast, Input}};
use crate::composite::{
    BubbleCard, CollapsibleBubble, DangerCallout, DetailDanger, DrillDown, DrillDownRow, DrillDownRowSeats, InlineControlRow,
    DrillDownSeats, DrillDownView, DrillDownViewSeats, HeadlessDisconnect, ManagedRow, ManagedRowLink, ManagedRows, CardNote,
    PaneFrame, PaneTone, StatTile, SubTab, SubTabs, Switch, StepItem, StepState, StepStrip,
    DriveChiplet, DriveChipletUsage, DriveStatusSummary, DriveOverviewCard,
    ExplainedActionList, ExplainedActionRow,
};
use crate::fragment::DataSeat;
use crate::keys_modal::{KeyDeleteAction, KeyEntry, KeyEntryState, KeyFormKind, KeyFormTarget, VaultAutoUnlockSection, VaultAutoUnlockState, YourKeysBody, YourKeysModal};
use crate::ux::{
    ActionRow, Card, CardBody, Checkbox, Dialog, DialogId, DialogSize, EditableTextBox, Form,
    IndicatorChip, IndicatorState, LinkButton, Select, SelectOption, Tone,
};

fn eye() -> PortalEye { PortalEye { visible:true, label:"Hide portal".into(), gate:None, seats:vec![] } }

fn toast_specimen() -> Markup {
    let variants = [
        ("Info", ToastKind::Info, ToastSpawnKind::Info, "Checking for updates"),
        ("Success", ToastKind::Success, ToastSpawnKind::Success, "Settings saved"),
        ("Warning", ToastKind::Warning, ToastSpawnKind::Warning, "Storage is nearly full"),
        ("Error", ToastKind::Error, ToastSpawnKind::Error, "Could not save settings"),
    ];
    let dialog = DialogId::new("test-toast-dialog").expect("static toast specimen dialog id");
    let spawn = |label: &str, message: &str, kind| ToastSpawn {
        label: label.into(),
        message: message.into(),
        kind,
    };
    let persistent = crate::fragment::seat(
        spawn("Persistent", "Dismiss this toast when you are ready", ToastSpawnKind::Info).render(),
        &[DataSeat::new("data-toast-persistent", None).expect("static toast spawn seat")],
    );
    // The face supplies its single ToastStack and its regular dialog opener.
    html! {
        div class="ui-exhibit__variants" data-catalog-specimen="anatomy" {
            @for (_, kind, _, message) in variants {
                (VisibleToast { kind, message: message.into() }.render_inert())
            }
        }
        div class="ui-exhibit__variants" {
            @for (label, _, kind, message) in variants {
                (spawn(label, message, kind))
            }
            (spawn("Repeat (×N)", "Checking for updates", ToastSpawnKind::Stack))
            (persistent)
            (Button { crown_dialog_open: Some(dialog.clone()), tone: Some(ButtonTone::Secondary), ..Button::new("Open dialog") })
        }
        (Dialog::new(dialog, "Toast over a dialog", DialogSize::Small,
            spawn("Show toast above dialog", "This toast is above the dialog", ToastSpawnKind::Success).render()))
    }
}

fn actions() -> Markup {
    let rows = [[("Start","Start service"),("Stop","Stop service"),("Restart","Restart service")],[("Enable","Enable service at boot"),("Disable","Disable service at boot"),("Status","Check service status")]].into_iter().map(|row| row.into_iter().map(|(label,title)| ServiceAction { label:label.into(), title:title.into(), action:None }).collect()).collect();
    ServiceActions { rows, gate:None, services_json:None }.render()
}
fn room(id: &str, active: bool, content: Markup) -> Panel { Panel { id:id.into(), active, kind:PanelKind::Basic, catalog_specimen:None, content } }

fn drill_down_specimen() -> Markup {
    let seats = |name: &str, value: Option<&str>| {
        vec![DataSeat::new(name, value.map(str::to_owned)).expect("static drill-down seat name")]
    };
    let row = |label: &str, target: &str| DrillDownRow {
        label: label.into(),
        seats: DrillDownRowSeats {
            button: seats("data-test-drilldown-open", Some(target)),
            ..DrillDownRowSeats::default()
        },
        ..DrillDownRow::default()
    };
    let view_seats = |id: &str| DrillDownViewSeats {
        section: seats("data-test-drilldown-view", Some(id)),
        back: seats("data-test-drilldown-back", None),
    };
    let provider = Form {
        seats: seats("data-test-drilldown-form", None),
        body: html! {
            (Select {
                label: "Provider".into(),
                options: vec!["Sample provider A".into(), "Sample provider B".into()],
                seats: seats("data-test-drilldown-provider", None),
                ..Select::default()
            })
            (Input {
                label: Some("Profile name".into()),
                kind: Some("text".into()),
                autocomplete: Some("off".into()),
                seats: seats("data-test-drilldown-profile", None),
                ..Input::default()
            })
            (Button {
                tone: Some(ButtonTone::Secondary),
                size: Some(Size::Small),
                ..Button::new("Preview")
            })
            output data-test-drilldown-preview {}
        },
        ..Form::default()
    };
    DrillDown {
        rows_label: "Service settings".into(),
        overview: html! { p { "The sample service is running." } },
        rows: vec![row("Settings", "settings")],
        views: vec![
            DrillDownView {
                title: "Settings".into(),
                title_id: Some("test-drilldown-settings-title".into()),
                rows_label: "Connection settings".into(),
                rows: vec![row("Provider", "provider")],
                seats: view_seats("settings"),
                ..DrillDownView::default()
            },
            DrillDownView {
                title: "Provider".into(),
                title_id: Some("test-drilldown-provider-title".into()),
                body: provider.render(),
                seats: view_seats("provider"),
                ..DrillDownView::default()
            },
        ],
        seats: DrillDownSeats {
            root: seats("data-test-drilldown", None),
            overview: seats("data-test-drilldown-view", Some("overview")),
        },
    }
    .render()
}

fn recording_detail_specimen() -> Markup {
    let seats = |name| vec![DataSeat::new(name, None).expect("static recording detail seat")];
    let labels = [
        "Basic (recommended)",
        "Standard",
        "Detailed",
        "Verbose (for troubleshooting)",
        "Everything (for troubleshooting)",
    ];
    let id = DialogId::new("test-threshold-confirm").expect("static threshold dialog id");
    let confirm = Dialog::new(id, "Turn on Verbose recording?", DialogSize::Small, html! {
        p { "This level writes heavily to the disk and can wear it faster. Return to Basic when you finish troubleshooting." }
    }).with_action_row(ActionRow::new(
        Button { tone: Some(ButtonTone::Secondary), ..Button::dismiss("Cancel") },
        Button {
            tone: Some(ButtonTone::Danger),
            button_type: true,
            seats: seats("data-test-recording-confirm"),
            ..Button::new("Turn on")
        },
    ));
    html! {
        div data-test-recording-detail data-catalog-specimen="anatomy" {
            (CollapsibleBubble {
                title: "Recording detail".into(),
                line: labels[0].into(),
                open: false,
                seats: seats("data-test-recording-bubble"),
                body: html! {
                    (InlineControlRow {
                        items: html! {
                            (Select {
                                aria_label: Some("Recording detail".into()),
                                aria_describedby: Some("test-recording-consequence test-recording-scope".into()),
                                choices: labels.into_iter().enumerate().map(|(index, label)| SelectOption {
                                    value: (index + 1).to_string(), label: label.into(),
                                    selected: index == 0, ..SelectOption::default()
                                }).collect(),
                                seats: seats("data-test-recording-select"),
                                ..Select::default()
                            })
                            (crate::explain_dot!(
                                "Recording detail",
                                "Basic records the essentials and is the default to reduce wear on the solid-state drive (SSD).",
                                Does, "Use higher levels only for troubleshooting because they write more to the drive.",
                                Limit, "Changes apply only to new activity."
                            ))
                        },
                        ..InlineControlRow::default()
                    })
                    p id="test-recording-consequence"
                        data-level-1="Records changes, sign-in attempts and problems."
                        data-level-2="Also records sign-outs, schedules starting and additional problems."
                        data-level-3="Also records routine jobs that finish normally and normal status changes."
                        data-level-4="Also records individual steps that make changes and routine requests, with heavy disk writes."
                        data-level-5="Also records steps that change nothing and read requests, with the most disk writes." {
                        "Records changes, sign-in attempts and problems."
                    }
                    p id="test-recording-scope" { "Changing this only affects new activity." }
                    div role="status" data-test-recording-status {}
                },
                ..CollapsibleBubble::default()
            })
            (confirm)
        }
    }
}

fn tabbed_manage_dialog_specimen() -> Markup {
    let id = DialogId::new("test-tabbed-manage-dialog").expect("static tabbed manage dialog id");
    let sample_action = |text: &str, tone| Button {
        tone: Some(tone),
        button_type: true,
        ..Button::new(text)
    };
    let managed = ManagedRows {
        label: "Additional tabs on this HomeServer".into(),
        rows: [("Test", "Built from main · 2d ago"), ("testing", "Running service")]
            .into_iter()
            .map(|(name, source)| ManagedRow {
                name: name.into(),
                source: Some(source.into()),
                source_links: if name == "Test" { vec![
                    ManagedRowLink { label: "View code".into(), href: "https://git.home.arpa/you/cartridge-test".into(), new_tab: true },
                    ManagedRowLink { label: "View build".into(), href: "https://ci.home.arpa/".into(), new_tab: true },
                ] } else { vec![] },
                action: Button {
                    aria_label: Some(format!("Remove {name}")),
                    size: Some(Size::Small),
                    ..sample_action("Remove", ButtonTone::Danger)
                },
                seats: Default::default(),
            })
            .collect(),
        ..ManagedRows::default()
    };
    let visibility = Card {
        body: CardBody::Markup(html! {
            div class="ui-inline-explain-head" {
                span class="ui-inline-explain-head__title" { "Visibility for any tab you add" }
                (crate::explain_dot!(
                    "Only admins see it",
                    "Admins are the people who have entered Admin Mode with the PIN.",
                    Does,
                    "Everyone else sees every tab that is not marked admin-only."
                ))
            }
            (Switch {
                label: "Only admins see it".into(),
                description: Some("Turn on to keep any tab you add hidden unless someone is in Admin Mode.".into()),
                ..Switch::default()
            })
        }),
        body_wrapper: true,
        ..Card::default()
    };
    let install = Card {
        header: Some("Install a repository".into()),
        body: CardBody::Markup(html! {
            p { "Enter the repository address to check it before adding a tab." }
            (Input {
                label: Some("Repository address".into()),
                placeholder: Some("https://git.home.arpa/you/cartridge-weather".into()),
                kind: Some("url".into()),
                ..Input::default()
            })
            (CardNote { body: html! { "Only install a repository you trust." }, ..CardNote::default() })
            (ActionRow::new(
                sample_action("Check", ButtonTone::Secondary),
                sample_action("Install tab", ButtonTone::Primary),
            ))
            (CollapsibleBubble {
                title: "Need to build one?".into(),
                line: "Ask your assistant".into(),
                body: html! {
                    (Input {
                        label: Some("Prompt".into()),
                        value: Some("Help me build a tab for my HomeServer.".into()),
                        readonly: true,
                        ..Input::default()
                    })
                    (sample_action("Copy", ButtonTone::Secondary))
                },
                ..CollapsibleBubble::default()
            })
            (CardNote {
                body: html! { "Find code on " a href="https://git.home.arpa/" { "Git" } " and builds on " a href="https://ci.home.arpa/" { "CI" } "." },
                footer: true,
                ..CardNote::default()
            })
        }),
        ..Card::default()
    };
    let connect = Card {
        header: Some("Connect something already running".into()),
        body: CardBody::Markup(html! {
            p { "Enter a tab name and the address where you open the service." }
            (Input {
                label: Some("Tab name".into()),
                placeholder: Some("Media Server".into()),
                ..Input::default()
            })
            (Input {
                label: Some("Service address".into()),
                kind: Some("url".into()),
                placeholder: Some("http://home.arpa:8096/web/".into()),
                ..Input::default()
            })
            (sample_action("Add web app", ButtonTone::Primary))
        }),
        ..Card::default()
    };
    let tabs = SubTabs {
        scope: "test-manage-dialog".into(),
        label: "Manage additional tabs".into(),
        depth: 2,
        selected: Some("list".into()),
        tabs: vec![
            SubTab {
                id: "list".into(),
                label: "Installed".into(),
                content: html! {
                    p { "These are the tabs you have added to this HomeServer." }
                    (managed)
                },
                ..SubTab::default()
            },
            SubTab {
                id: "add".into(),
                label: "Add".into(),
                content: html! {
                    div class="ui-global-setting" { (visibility) }
                    div class="ui-stacked-cards" { (install) (connect) }
                },
                ..SubTab::default()
            },
        ],
        ..SubTabs::default()
    };
    html! {
        (Button {
            crown_dialog_open: Some(id.clone()),
            tone: Some(ButtonTone::Secondary),
            ..Button::new("Open tabbed manage dialog")
        })
        (Dialog::new(id, "Additional tabs", DialogSize::Medium, tabs.render()))
    }
}

fn settings_dialog_specimen() -> Markup {
    let id = DialogId::new("test-settings-dialog").expect("static settings dialog id");
    let form = Form {
        method_post: true,
        action: Some("/test/settings-dialog".into()),
        autocomplete: Some("off".into()),
        body: html! {
            div data-dialog-form-fields {
                div class="ui-inline-explain-head" {
                    div { "Status: " (StatusMark::new(MarkTone::Idle, "Not configured")) }
                    (crate::explain_dot!(
                        "Example settings",
                        "This window shows a settings form with an inline note.",
                        Limit,
                        "The examples here are for looking at: nothing is sent or saved."
                    ))
                }
                (Input {
                    label: Some("Profile name".into()),
                    name: Some("profile_name".into()),
                    kind: Some("text".into()),
                    ..Input::default()
                })
                (Input {
                    label: Some("Server address".into()),
                    name: Some("server_address".into()),
                    kind: Some("text".into()),
                    ..Input::default()
                })
                (Input {
                    label: Some("Password (optional)".into()),
                    name: Some("password".into()),
                    kind: Some("password".into()),
                    autocomplete: Some("new-password".into()),
                    ..Input::default()
                })
                (Checkbox {
                    label: "Verify connection".into(),
                    name: Some("verify_connection".into()),
                    ..Checkbox::default()
                })
                div role="status" aria-live="polite" { "Example only. Nothing is sent or saved." }
            }
            // The sample action has no handler; a disabled submit also prevents implicit submission.
            (ActionRow::new(
                Button::dismiss("Cancel"),
                Button { disabled: true, ..Button::new("Save") },
            ))
        },
        ..Form::default()
    };
    let opener = Button {
        crown_dialog_open: Some(id.clone()),
        tone: Some(ButtonTone::Secondary),
        ..Button::new("Open Settings Dialog")
    };
    let dialog = Dialog::new(id, "Settings Dialog", DialogSize::Medium, form.render());
    html! { div data-catalog-specimen="anatomy" { (opener) (dialog) } }
}

fn your_keys_specimen() -> Markup {
    let id = DialogId::new("test-your-keys").expect("static dialog id");
    let form = || KeyFormTarget { submit_label: "Save".into(), ..KeyFormTarget::default() };
    let secret = || KeyFormKind::SecretValue { value_name: "value".into(), value_label: "New Key Value".into(), verify_label: "Verify New Key Value".into(), minlength: None, maxlength: None };
    let entry = |id: &str, label: &str, state, form_kind| KeyEntry {
        id: id.into(), label: label.into(), about: Some("Example only; nothing is saved.".into()), state,
        status_label: None, prompt: None, form_kind, form: form(), delete: None, tile_seats: vec![],
    };
    let pia = entry("pia", "PIA VPN", KeyEntryState::Set, KeyFormKind::Credentials {
        username_name: "username".into(), password_name: "password".into(), username_label: "New Username".into(),
        password_label: "New Password".into(), verify_label: "Verify New Password".into(),
    });
    let mut recipya = entry("recipya", "Recipya", KeyEntryState::Set, KeyFormKind::Credentials {
        username_name: "email".into(), password_name: "value".into(), username_label: "Email".into(),
        password_label: "New Password".into(), verify_label: "Verify New Password".into(),
    });
    recipya.delete = Some(KeyDeleteAction { label: "Delete".into(), confirm: Some("Delete the saved Recipya login?".into()), ..KeyDeleteAction::default() });
    let admin = entry("admin", "Admin Password", KeyEntryState::Set, KeyFormKind::PasswordChange {
        old_name: "current".into(), new_name: "new".into(), old_label: "Current Password".into(),
        new_label: "New Password".into(), verify_label: "Verify New Password".into(),
    });
    let forgejo = entry("forgejo", "Forgejo token", KeyEntryState::Unset, secret());
    let mut backup = entry("backup", "my_backup_key", KeyEntryState::Set, secret());
    backup.delete = Some(KeyDeleteAction { label: "Delete".into(), confirm: Some("Delete this key?".into()), ..KeyDeleteAction::default() });
    let add = entry("add", "Add a key", KeyEntryState::Unset, KeyFormKind::AddKey {
        name_field: "name".into(), about_field: "about".into(), value_field: "value".into(), name_pattern: None,
    });
    let modal = YourKeysModal::new(id.clone(), YourKeysBody {
        blurb: "Keep the keys your services need here. Values are never shown back to you.".into(),
        entries: vec![pia, admin, forgejo, recipya, backup], add_entry: Some(add),
        vault_auto_unlock: Some(VaultAutoUnlockSection {
            state: VaultAutoUnlockState::Enabled,
            note: Some("Example only; nothing is sent or saved.".into()),
            disable_prompt: Some("Example only: enter a sample password, not a real one. Nothing is sent or saved.".into()),
            ..VaultAutoUnlockSection::default()
        }),
        ..YourKeysBody::default()
    });
    html! { div data-keys-specimen data-catalog-specimen="anatomy" {
        (Button { crown_dialog_open: Some(id), tone: Some(ButtonTone::Secondary), ..Button::new("Open Your Keys") })
        (modal)
    } }
}

fn bubble_card_specimen() -> Markup {
    ShowcaseItem {
        title: "Bubble cards".into(),
        content: html! {
            div class="ui-bubble-stack" {
                (BubbleCard {
                    title: "Archive".into(),
                    title_id: Some("test-bubble-card-archive".into()),
                    badge: Some("Ready".into()),
                    badge_tone: Some(Tone::Success),
                    body: html! { p { "A sample card with a status badge." } },
                    ..BubbleCard::default()
                })
                (BubbleCard {
                    title: "Review".into(),
                    title_id: Some("test-bubble-card-review".into()),
                    body: html! {
                        p { "Hover over a card or focus the checkbox to see the light shift." }
                        (Checkbox { label: "Mark as reviewed".into(), ..Checkbox::default() })
                    },
                    ..BubbleCard::default()
                })
                (BubbleCard {
                    title: "".into(),
                    body: html! { p { "This card opens directly on its content." } },
                    ..BubbleCard::default()
                })
                (BubbleCard {
                    title: "CPU calibration".into(),
                    badge: Some("Processor default".into()),
                    badge_seats: vec![DataSeat::new("data-power-source", None).expect("static badge seat")],
                    body: html! {
                        p class="ui-bubble-card__meta" { "Sample processor · Default ×1.00" }
                        (InlineControlRow {
                            items: html! {
                                (Input {
                                    label: Some("Factor".into()), kind: Some("number".into()),
                                    value: Some("1.00".into()), min: Some("0.1".into()),
                                    max: Some("10.0".into()), step: Some("0.01".into()),
                                    compact: true, size: Some(Size::Small), ..Input::default()
                                })
                                (ActionRow::new(
                                    Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::new("Reset") },
                                    Button { tone: Some(ButtonTone::Primary), size: Some(Size::Small), button_type: true, ..Button::new("Save") },
                                ))
                            },
                            ..InlineControlRow::default()
                        })
                        div role="status" {}
                    },
                    ..BubbleCard::default()
                })
            }
        },
    }
    .render()
}

fn pane_frame_specimen() -> Markup {
    let button = |label, tone| Button {
        tone: Some(tone),
        size: Some(Size::Small),
        button_type: true,
        ..Button::new(label)
    };
    let tones = [
        (PaneTone::Success, "Success", "A green tint marks a successful state."),
        (PaneTone::Info, "Info", "A cool tint groups information."),
        (PaneTone::Warning, "Warning", "An amber tint calls for attention."),
        (PaneTone::Error, "Error", "A red tint marks a fault."),
    ];
    ShowcaseItem {
        title: "Pane frames".into(),
        content: html! {
            div class="ui-bubble-stack" data-catalog-specimen="anatomy" {
                p { "Compare the frame tints and hover or focus the pill buttons. The sample buttons do not take action." }
                (PaneFrame {
                    title: Some("Accent".into()),
                    head_actions: Some(ActionRow::new(
                        button("Secondary", ButtonTone::Secondary),
                        button("Primary", ButtonTone::Primary),
                    ).render()),
                    body: html! { p { "A general-purpose frame with actions in its header." } },
                    ..PaneFrame::default()
                })
                @for (tone, title, description) in tones {
                    (PaneFrame {
                        tone, title: Some(title.into()), body: html! { p { (description) } },
                        ..PaneFrame::default()
                    })
                }
                (PaneFrame {
                    title: Some("".into()),
                    body: html! { p { "A frame without a title or header actions opens directly on its content." } },
                    ..PaneFrame::default()
                })
            }
        },
    }
    .render()
}

fn editable_text_box_specimen() -> Markup {
    ShowcaseItem {
        title: "Editable text box".into(),
        content: html! {
            p { "Try editing the sample JSON. The Copy button shows where a page can add a clipboard action." }
            (EditableTextBox {
                title: Some("Sample JSON".into()),
                value: "{\n  \"enabled\": true,\n  \"label\": \"Sample\"\n}".into(),
                placeholder: Some("Enter JSON".into()),
                aria_label: Some("Sample JSON".into()),
                copy_label: Some("Copy".into()),
                copy_seats: vec![
                    DataSeat::new("data-test-editable-copy", None).expect("static copy seat name")
                ],
                ..EditableTextBox::default()
            })
        },
    }
    .render()
}

/// Render the complete Test tab from typed kit components.
pub fn test_tab() -> Markup {
    let categories: &[(&str,&str,&str,&[&str])] = &[

        ("tabs","Tabs","Tab Navigation",&["tabs"]), ("inputs","Inputs","Input Fields",&["input","textarea"]),
        ("cards","Cards","Cards",&["card"]), ("badges","Badges","Badges",&["badge"]),
        ("checkboxes","Checkboxes","Checkboxes",&["checkbox"]), ("utilities","Utilities","Utility Components",&["plus-button","editable-field"]),
        ("visibility-system","Visibility System","Visibility System",&["visibility-toggle"]), ("calendar-time","Calendar & Time","Calendar & Time Picker",&["calendar","time-picker"]),
        ("lan-ip-calendar","LAN IP Calendar","LAN IP Calendar",&["ip-calendar"]), ("upstream-resolvers","Upstream Resolvers","Upstream Resolvers",&[]),
        ("row-info-tile","Row Info Tile","Row Info Tile",&["row-info-tile"]), ("dropdowns","Dropdowns","Click-to-Open Dropdowns",&["select"]),
        ("slider","Slider","Slider Component",&["slider"]), ("field-help","Field Help","Field Help Disclosure",&["field-help"]), ("textbox","Text Box","TextBox Component",&["text-box"]),
        ("upload-components","Upload Components","Upload Components",&["breadcrumbs","file-input"]),
        ("progress-bar","Progress Bar","Progress Bar",&["progress-bar"]),
        ("skeleton-slot","Skeleton & Slot","Skeleton & Slot",&["skeleton","slot"]), ("table","Table","Table",&["table"]),
        ("collapsible","Collapsible","Collapsible",&["collapsible"]), ("modals","Modals","Modals",&["modal"]),
        ("stat-tiles","Stat Tiles","Stat Tiles",&["stat-tile"]),
        ("status-tiles","Status Tiles","Status Tiles",&["status-tile"]),
        ("device-tiles","Device Tiles","Device Tiles",&["device-tile"]),
        ("utility-rows","Utility Rows","Utility Rows",&["utility-row"]),
        ("sub-tabs","Sub-tabs","In-place Sub-tabs",&["sub-tabs"]),
        ("segmented","Segmented Choices","Segmented Choices",&["segmented"]),
        ("choice","Choice","Explained Choices",&["choice"]),
        ("switches","Switches","Switch Rows",&["switch"]), ("empty-states","Empty States","Empty States",&["empty-state"]),
        ("update-cards","Update Cards","Update Cards",&["update-card"]), ("usage-bars","Usage Bars","Usage Bars",&["usage-bar"]),
        ("block-gauge","Block Gauge","Block Gauge",&["block-gauge","role-mark"]),
        ("line-chart","Line Chart","Line Chart",&["line-chart"]),
    ];
    let chips=TabStrip{label:"Component showcase categories".into(),depth:TabDepth::Category,categories:true,tabs:categories.iter().enumerate().map(|(i,(id,name,_,_))|TabChoice{id:(*id).into(),label:(*name).into(),active:i==0}).collect()};
    let section_order=["tabs","inputs","cards","badges","checkboxes","utilities","visibility-system","lan-ip-calendar","upstream-resolvers","calendar-time","row-info-tile","dropdowns","slider","field-help","textbox","upload-components","progress-bar","skeleton-slot","table","collapsible","modals","stat-tiles","status-tiles","device-tiles","utility-rows","sub-tabs","segmented","choice","switches","empty-states","update-cards","usage-bars","block-gauge","line-chart"];
    let sections = html! {
        @for id in section_order {
            @let (_, _, heading, _) = categories.iter().find(|(key, _, _, _)| *key == id).expect("category");
            @let content = categories_a::section(id).or_else(|| categories_b::section(id))
                .or_else(|| categories_c::section(id)).expect("named showcase category");
            (ShowcaseCategory {
                id: id.into(),
                title: (*heading).into(),
                active: id == "tabs",
                content: html! {
                    (content)
                    @match id {
                        "inputs" => { (ShowcaseGrid { content: html! {
                            (ShowcaseItem {
                                title: "Password manager ignored by default".into(),
                                content: Input {
                                    label: Some("Passphrase (autofill ignored)".into()),
                                    kind: Some("password".into()),
                                    ..Input::default()
                                }.render(),
                            })
                            (ShowcaseItem {
                                title: "Password manager opt-in".into(),
                                content: Input {
                                    label: Some("Vault passphrase (autofill allowed)".into()),
                                    kind: Some("password".into()),
                                    allow_password_manager: true,
                                    ..Input::default()
                                }.render(),
                            })
                        } }) }
                        "cards" => { (bubble_card_specimen()) (pane_frame_specimen()) }
                        "stat-tiles" => { (ShowcaseItem {
                            title: "Headerless reading".into(),
                            content: StatTile {
                                label: "".into(),
                                reading: "CONNECTED".into(),
                                detail: Some("72.58.114.11".into()),
                                ..StatTile::default()
                            }.render(),
                        }) }
                        "textbox" => { (editable_text_box_specimen()) }
                        _ => {}
                    }
                },
            })
        }
    };
    let showcase=Panel{id:"showcase".into(),active:false,kind:PanelKind::Basic,catalog_specimen:None,content:html!{(Showcase{scope:"showcase".into(),identity:"og-test".into(),tabs:chips,categories:sections})}};
    let guide=room("how-it-works",true,Guide{lines:vec![
        GuideLine{lead:None,text:"This site is built from a small set of pieces that repeat from tab to tab. A tab is those pieces arranged for one job. This tab shows the pieces on their own.".into()},
        GuideLine{lead:Some("Portals".into()),text:" is a grid of portal tiles. Each tile is a door to a service on your HomeServer, or to a link you keep there. Press a tile and it opens in a new browser tab. The tile is in the Tiles room.".into()},
        GuideLine{lead:Some("Admin Mode".into()),text:" adds controls to the pieces. Press Enter Admin Mode at the top right and give your PIN: pieces that can be changed then show their controls. Press Exit Admin Mode and they are read-only again.".into()},
        GuideLine{lead:Some("Buttons and switches".into()),text:" are how you act on the site. A button is for one action; a switch shows whether one thing is on or off; key hints name the keys a page answers to. They are in the Buttons & switches room, with the icon button.".into()},
        GuideLine{lead:Some("Messages".into()),text:" are how the site answers you. A toast tells you how something went; a spinner tells you to wait; a notification tile tells you what your house wants you to know; a result line says how your last action went; an inline review asks once before something that cannot be undone. They are in the Messages room.".into()},
        GuideLine{lead:Some("Lists".into()),text:" are how the site shows what is in a folder. A listing row is one entry; the path line says where you stand and holds what you have gathered. They are in the Lists room.".into()},
        GuideLine{lead:Some("Details".into()),text:" are how the site shows one thing in full: its name, how full it is, its facts, its state and what you can do with it. In Admin Mode, press a drive on the Admin tab and its details open. The detail sheet is in the Details room.".into()},
    ]}.render());
    let portal=PortalCard{name:"Home Server".into(),description:"Primary appliance web service".into(),image:"/api/portals/images/Home Server.png".into(),state:PortalState::Up,visible:true,show_name:false,link:None,chrome:html!{(eye())},controls:actions(),seats:PortalSeats::default()};
    let tile_order = [("setting-rows", "Setting Rows"), ("secret-tiles", "Secret Tiles")];
    let selected_tile = "secret-tiles";
    let tile_showcase = Showcase {
        scope: "tiles-showcase".into(),
        identity: "tile-catalog".into(),
        tabs: TabStrip {
            label: "Tile categories".into(),
            depth: TabDepth::Category,
            categories: true,
            tabs: tile_order.iter().map(|&(id, label)| TabChoice {
                id: id.into(), label: label.into(), active: id == selected_tile,
            }).collect(),
        },
        categories: html! {
            @for (id, title) in tile_order {
                @let specimen = categories_c::section(id).expect("named tile category");
                @let content = if id == "secret-tiles" {
                    html! { div data-catalog-specimen="anatomy" {
                        p { "Examples only. Nothing is saved here." }
                        (specimen)
                    } }
                } else { specimen };
                (ShowcaseCategory { id: id.into(), title: title.into(), active: id == selected_tile, content })
            }
        },
    };
    let tiles=room("tiles",false,html! {
        (Exhibit{name:"Portal tile".into(),piece:portal.render(),admin:true,words:vec![
            "A door to a service on your HomeServer, or to a link. On the Portals tab, press a tile and it opens in a new browser tab. The one shown here is for looking at: it opens nothing and its controls change nothing.".into(),
            "The coloured edge tells you whether the service is running: green when it is up, red when it is down, amber when only part of it is up, and a muted edge when it cannot be checked, as with a plain link.".into(),
            "Guests see the portal's name and a larger picture, and no controls. In Admin Mode a service's tile shows the controls drawn here. The eye at the top left hides the tile from guests or shows it again; a hidden tile stays on your Admin Mode page, dimmed, with a dashed edge. The six keys start, stop and restart the service, turn it on or off at startup, and show its status.".into(),
            "A service run by a script shows a note in place of the keys: it is managed by its script, and a change to it needs a system restart. A plain link has no keys.".into(),
            "You will meet it on the Portals tab.".into(),
        ]})
        (tile_showcase)
    });
    let buttons_switches=room("buttons-switches",false,html! {
        (Exhibit{name:"Button".into(),admin:false,piece:html!{div class="ui-exhibit__variants" {
            @for (label,tone,disabled) in [("Save",ButtonTone::Primary,false),("Cancel",ButtonTone::Secondary,false),("Remove",ButtonTone::Danger,false),("Upload Selected Files",ButtonTone::Primary,true)] {
                (Button{text:label.into(),tone:Some(tone),disabled,button_type:true,..Button::default()})
            }
            (Button { id: Some("test-tab-accent-button".into()), tone: Some(ButtonTone::Accent), button_type: true, ..Button::new("Accent") })
            (Button { tone: Some(ButtonTone::Accent), button_type: true, aria_pressed: Some(true), ..Button::new("Accent pressed") })
            (Button { tone: Some(ButtonTone::Primary), full_width: true, button_type: true, ..Button::new("Full-width action") })
        }},words:vec![
            "A button is for one action, and its label names that action. The ones shown here are for looking at: pressing them does nothing.".into(),
            "A filled button is the main action where it stands, such as Save, Apply or Upload Selected Files. An outlined button is a lesser action, such as Cancel, Refresh or Check for updates. Red marks an action to think twice about, such as Remove this name or Unpin. Not every button that removes something is red, so read the label.".into(),
            "A dimmed button cannot be pressed for now. It may be waiting for something, such as a file to upload or a change that is still being saved.".into(),
            "You will meet it on the Upload tab, and in Admin Mode on the Backups, DHCP, Firewall, DNS and Admin tabs.".into(),
        ]})
        (Exhibit{name:"On/off switch".into(),admin:false,piece:html!{div class="ui-exhibit__variants" {
            (Toggle {
                label: Some("Ad blocking".into()),
                size: Some(Size::Medium),
                checked: true,
                seats: vec![DataSeat::new("data-test-toggle-label", None).expect("valid specimen seat")],
                input_seats: vec![DataSeat::new("data-test-toggle-input", None).expect("valid specimen seat")],
                ..Toggle::default()
            })
            (Toggle { label: Some("Anonymize".into()), size: Some(Size::Medium), ..Toggle::default() })
            (Toggle {
                label: Some("Encrypted DNS".into()),
                size: Some(Size::Medium),
                disabled: true,
                label_before: true,
                ..Toggle::default()
            })
            @for checked in [false, true] {
                (crate::composite::InformedBoolean {
                    active_tone: crate::composite::ScaleTone::Warning,
                    checked,
                    ..crate::composite::InformedBoolean::new("Overwrite", crate::explain_dot!(
                        "Overwrite", "Replaces existing files that have the same name in the selected folder.",
                        Does, "When off, new uploads are renamed automatically so existing files stay intact."
                    ))
                })
            }
            (crate::composite::InformedBoolean {
                icon: Some("🔒".into()), checked: true,
                ..crate::composite::InformedBoolean::new("PIN Required", crate::explain_dot!(
                    "PIN Required", "Asks for the household PIN before starting an upload.",
                    Does, "When off, anyone on your home network can upload to allowed folders."
                ))
            })
        }},words:vec![
            "A switch shows whether one thing is on or off. Press it to flip it. The enabled ones shown here flip and change nothing else.".into(),
            "On the DNS tab, Ad blocking takes effect as soon as you press it. Encrypted DNS, further down the same tab, takes effect when you press Save resolver. On the DHCP tab, Anonymize hides device names and part of each ID tag on your screen, for screenshots; nothing changes on your network.".into(),
            "In Admin Mode you will meet it on the DNS and DHCP tabs.".into(),
        ]})
        (Exhibit{name:"Icon button".into(),admin:false,piece:html!{div class="ui-exhibit__variants" {
            (IconButton{icon:Icon::Text("×"),size:Size::Small,shape:Shape::Circle,label:"Remove upload".into(),disabled:false,ghost:true,danger:true,hx:Default::default(),seats:Vec::new()})
            (IconButton{icon:Icon::Text("›"),size:Size::Large,shape:Shape::Square,label:"Device details".into(),disabled:false,ghost:true,danger:false,hx:Default::default(),seats:Vec::new()})
        }},words:vec![
            "An icon button is a button that shows a symbol and no words. The ones shown here do nothing.".into(),
            "On the Upload tab the × beside a file takes that upload off the list. In Admin Mode the × beside a blacklist entry takes it out of the list, and Submit saves the change. On the DHCP tab the › at the end of a device's row opens that device's details.".into(),
            "You will meet it on the Upload tab, and in Admin Mode on the DHCP tab.".into(),
        ]})
        (Exhibit {
            name: "Link button".into(),
            admin: false,
            piece: LinkButton {
                tone: Some(ButtonTone::Secondary),
                ..LinkButton::new("#test-tab-accent-button", "Jump to the Accent button")
            }.render(),
            words: vec!["A link can look like a button without submitting a form. This one jumps to the Accent button above.".into()],
        })
        (Exhibit{name:"Key hints".into(),admin:true,piece:crate::review::KeyHints {
            label: "Keys on the Linker tab".into(),
            rows: [
                &[("h", "up", true, None), ("j/k", "move", false, None),
                  ("l/Enter", "open", false, None), ("space", "gather", false, None),
                  ("d", "drop", true, Some(ButtonTone::Primary))][..],
                &[("del", "delete", true, Some(ButtonTone::Danger)), ("r", "rename", true, None),
                  ("n", "new folder", true, None), ("Esc", "close", false, None)][..],
            ].into_iter().map(|row| row.iter().map(|&(key, word, button, tone)| crate::review::KeyHint {
                key: key.into(), word: word.into(), button, tone, ..Default::default()
            }).collect()).collect(),
        }.render(),words:vec![
            "Key hints name the keys a page answers to. Some are also buttons, for a mouse or a finger. The ones shown here are for looking at; on the Linker tab the keys and the buttons act.".into(),
            "The arrow keys move and open too, as j, k, h and l do.".into(),
            "You will meet them in Admin Mode on the Linker tab, under the list of files.".into(),
        ]})
    });
    let messages=room("messages",false,html! {
        (Exhibit {
            name: "Indicator chips".into(),
            admin: false,
            piece: html! {
                div class="status-indicators" role="group" aria-label="Sample indicator states" {
                    @for (state, label) in [
                        (IndicatorState::Ok, "OK"),
                        (IndicatorState::Warn, "Warning"),
                        (IndicatorState::Error, "Error"),
                        (IndicatorState::Loading, "Loading"),
                    ] {
                        (IndicatorChip {
                            state: Some(state),
                            title: Some(label.into()),
                            aria_label: format!("Sample service: {label}"),
                            icon: html! {
                                svg class="indicator-icon indicator-icon-plug" viewBox="0 0 18 18" aria-hidden="true" {
                                    circle cx="9" cy="9" r="6";
                                }
                                svg class="indicator-icon indicator-icon-spinner" viewBox="0 0 18 18" aria-hidden="true" {
                                    path d="M9 2a7 7 0 1 0 7 7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round";
                                }
                            },
                            badge: Some(html! { span { (label) } }),
                            ..IndicatorChip::default()
                        })
                    }
                }
            },
            words: vec![
                "The buttons in the top bar show a service's status. The ring spins while the status is loading.".into(),
                "In the top bar, pressing an indicator opens its details. These examples only show the four states.".into(),
            ],
        })
        (Exhibit{name:"Toast".into(),admin:false,piece:toast_specimen(),words:vec![
            "Try a toast to see how it appears below the top bar. Hover over it or focus it to pause the timer. Click it or press Enter, Space, or Escape while focused to dismiss it.".into(),
            "Press Repeat several times to count the same message without stacking copies. Persistent stays until you dismiss it. Open the dialog to try a toast above it.".into(),
        ]})
        (Exhibit{name:"Loading spinner".into(),admin:false,piece:html!{div class="ui-exhibit__variants" {
            @for (size,label) in [(Size::Medium,"Loading network activity"),(Size::Small,"Loading")] {
                (LoadingSpinner{size,label:Some(label.into()),inline:true,hidden:false,hx:Default::default(),seats:Vec::new()})
            }
        }},words:vec![
            "A spinner is a small turning ring. It means the site is fetching or doing something and is not finished yet.".into(),
            "On the Stats tab it turns beside the words Loading network activity... for as long as that panel has no list to show. In Admin Mode it turns on the DHCP tab, beside Loading device identities…, until the device list has been read.".into(),
            "You will meet it on the Stats tab, and in Admin Mode on the DHCP tab.".into(),
        ]})
        (Exhibit { name:"Notification tile".into(), admin:true, piece:html! { (NotificationTiles {
            label:"Notification tiles".into(), tiles:vec![
                NotificationTile { tone:NoticeTone::Blue, tag:"homeserver".into(), title:"Update available".into(), body:Some("3 modules behind".into()), ..NotificationTile::default() },
                NotificationTile { tone:NoticeTone::Blue, tag:"homesi".into(), title:"Connect homesi to your house".into(), fields:Some(Input { label:Some("Portal name".into()), name:Some("names".into()), value:Some("si.home.arpa".into()), ..Input::default() }.render()), act:Some("Accept".into()), ..NotificationTile::default() },
                NotificationTile { tone:NoticeTone::Red, tag:"homeserver".into(), title:"Disk almost full".into(), body:Some("Backups cannot run until space is freed".into()), ..NotificationTile::default() },
                NotificationTile { tone:NoticeTone::Amber, tag:"hometv".into(), title:"Certificate bundle is stale".into(), body:Some("Install the household certificate again".into()), ..NotificationTile::default() },
                NotificationTile { tone:NoticeTone::Blue, tag:"homeserver".into(), title:"Update available".into(), body:Some("3 modules behind".into()), hidden:true, ..NotificationTile::default() },
            ],
        }.render()) (NotificationTiles {
            label:"Notification tile without a button".into(), tiles:vec![
                NotificationTile { tone:NoticeTone::Blue, tag:"homeserver".into(), title:"Update available".into(), body:Some("3 modules behind".into()), ..NotificationTile::default() },
            ],
        }.render_display_only()) }, words:vec![
            "A notification tile is one message from your house, shown on the bell for as long as it is still true. At the top it names the box it is about and, when the message has a colour, a dot and a word for how much it matters: red for an Alert, amber for a Warning, blue for Info. The tiles shown here are examples, for looking at: their buttons do nothing.".into(),
            "Some tiles carry a button for the one thing you can do about them. A request from a new box to join your house has an Accept button, with the names it will answer to ready to change. On the bell these buttons appear in Admin Mode, and this exhibit shows them as they look there.".into(),
            "In Admin Mode a tile also has a Hide button, which puts it away without deleting it. Hidden tiles are not counted on the bell. Press Hidden at the foot of the window to see them, set aside and drawn flat, and press Unhide to bring one back.".into(),
            "A tile can also be drawn with no button at all, for a bell that only shows what is happening: it says what it says and offers nothing to press. The tile here without a button is drawn that way.".into(),
            "You will meet it in the window the bell opens at the top of the page, on the HomeServer and on HomeSI.".into(),
        ] })
        (Exhibit { name:"Result line".into(), admin:true, piece:html! { div class="ui-exhibit__variants" {
            (crate::review::ResultLine { mark:Some(crate::review::ResultMark::Done), words:"Dropped 2 into /mnt/nas/media/tv · 2 linked · 0 failed".into(), ..Default::default() })
            (crate::review::ResultLine { mark:Some(crate::review::ResultMark::Refused), words:"linker-path-outside-root".into(), button:Some("Retry".into()), ..Default::default() })
            (crate::review::ResultLine { mark:Some(crate::review::ResultMark::Unknown), words:"Outcome unknown (linker-deploy-outcome-unknown) · the folder was read again".into(), ..Default::default() })
        } }, words:vec![
            "A result line says how the last thing you did went. The lines shown here are for looking at. A dot and a word say whether it was done, refused, or ended without a clear answer; the words after them say what happened.".into(),
            "When a folder could not be read, the line says why, and Retry asks for it again. When a change ended without a clear answer, the site reads the folder again at once, so the list shows what is really there.".into(),
            "You will meet it in Admin Mode on the Linker tab, under the list of files.".into(),
        ] })
        (Exhibit { name:"Inline review".into(), admin:true, piece:crate::review::InlineReview {
            question:"Delete 1?".into(), targets:vec![
                crate::review::ReviewTarget { name:"Show S01/".into(), note:None, seats:vec![] },
                crate::review::ReviewTarget { name:"notes.txt".into(), note:Some("kept: last copy".into()), seats:vec![] },
            ], confirm:"Delete".into(), confirm_key:"y".into(), cancel:"Keep".into(), cancel_key:"n".into(), seats:Default::default(),
        }.render(), words:vec![
            "An inline review asks once, in place, before something that cannot be undone. It names what it will touch, and which ones it will keep and why. The one shown here is for looking at; on the Linker tab its buttons act.".into(),
            "Press y or the red button to go ahead, n or the other button to stop.".into(),
            "You will meet it in Admin Mode on the Linker tab, after you press Delete.".into(),
        ] })
        (Exhibit {
            name: "Headless disconnect".into(),
            admin: false,
            piece: HeadlessDisconnect {
                logo: Some(maud::PreEscaped(crate::style::NOESIS_FAVICON_SVG.into())),
                message: "You have been disconnected due to inactivity.".into(),
                action_label: "Reload Page".into(),
                footnote: Some("Product of HOMESERVER LLC".into()),
                seats: Default::default(),
            }.render(),
            words: vec![
                "When a page sits idle, it disconnects. On a disconnected page, Reload Page opens a fresh guest session. This example does not reload the page.".into(),
            ],
        })
    });
    let facts = |items: &[(&str, &str)]| items.iter().map(|(label, value)| DetailFact { label: (*label).into(), value: (*value).into(), seats: vec![] }).collect();
    let sample_button = |text: &str| Button { text: text.into(), tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::default() };
    let details=room("details",false,html! {
        (Exhibit {
            name: "Threshold-confirmed setting".into(),
            piece: recording_detail_specimen(),
            admin: false,
            words: vec!["Open Recording detail and try a higher level. Verbose and Everything ask for confirmation; Cancel or Escape keeps the last saved choice. This example changes no appliance settings.".into()],
        })
        (Exhibit { name:"Detail sheet".into(), admin:true, piece: DetailSheet {
            glyph:Some("▣".into()), name:"homeserver-primary-nas".into(), subtitle:Some("SABRENT · USB · 3.6 TB".into()),
            role:Some(StatusMark::new(MarkTone::Good,"Your NAS")), close_label:Some("Close".into()),
            usage:true, reading:Some("1.5 TB free of 3.6 TB".into()), value:2.1, max:3.6, detail:Some("58% used".into()),
            groups:vec![
                DetailGroup { label:"Drive".into(), facts:facts(&[("Device","sdb"),("Partition","sdb1"),("Serial","DD5641988396B")]), seats:vec![] },
                DetailGroup { label:"Storage".into(), facts:facts(&[("Filesystem","xfs"),("Encryption","Unlocked"),("Mounted at","/mnt/nas")]), seats:vec![] },
            ],
            status:Some(DetailStatus { label:"Health".into(), mark:StatusMark::new(MarkTone::Idle,"Not tested yet"), action:Some(sample_button("Test drive").render()) }),
            danger: Some(DetailDanger {
                summary: "Dangerous actions".into(),
                note: Some("Reformatting erases the contents of the drive.".into()),
                actions: Some(Button {
                    tone: Some(ButtonTone::Danger),
                    ..sample_button("Reformat drive")
                }.render()),
                ..DetailDanger::default()
            }),
            actions:Some(sample_button("Eject safely").render()), ..DetailSheet::default()
        }.render(), words:vec![
            "A detail sheet shows one thing in full on a single card, so you can check it and act on it without hunting: its name at the top, how full it is, its facts in small labelled groups, its state, and the things you can do with it. The one shown here is for looking at: its buttons do nothing.".into(),
            "When the drive's space is known, the bar shows how much of it is used, and the words above it say how much is free. A small dot beside a word is only a hint: the word always says what it means.".into(),
            "Open Dangerous actions to see the sample reformat button. It stays separate from Eject safely.".into(),
            "In Admin Mode you will meet it on the Admin tab: press a drive and its details open.".into(),
        ] })
        (Exhibit {
            name: "Unified drive modal".into(), admin: true,
            piece: {
                let id = DialogId::new("test-unified-drive-modal").expect("static unified drive modal id");
                let action = |title: &str, description: &str, label: &str| ExplainedActionRow {
                    title: title.into(), description: description.into(),
                    control: Some(sample_button(label).render()), ..ExplainedActionRow::default()
                };
                let sheet = DetailSheet {
                    name: "".into(),
                    location: Some(Badge::new("In another room · on hermes").render()),
                    overview: Some(DriveOverviewCard {
                        health: Some(StatusMark::new(MarkTone::Good, "Healthy")),
                        meta: Some("Last synced: Dec 18, 3:57 AM".into()),
                        usage: Some(DriveChipletUsage { value: 2.3, max: 3.6, text: "2.3 TB used · 1.3 TB free of 3.6 TB".into() }),
                        ..DriveOverviewCard::default()
                    }),
                    action_list: Some(ExplainedActionList {
                        heading: Some("What you can do".into()),
                        rows: vec![
                            action("Send a fresh copy now", "Copies new and changed files to this drive right now instead of waiting for the next schedule.", "Copy now"),
                            action("Unplug without losing files", "Finishes saving on hermes so you can safely unplug the USB cable without corrupting files.", "Eject safely"),
                            action("Stop syncing to this box", "Takes hermes off your backup list. Files already on that drive stay untouched.", "Remove from sync list…"),
                        ],
                        ..ExplainedActionList::default()
                    }),
                    danger: Some(DetailDanger {
                        summary: "Advanced & destructive tools".into(),
                        facts: vec![
                            DetailGroup { label: "Drive".into(), facts: facts(&[("Device", "sdb"), ("Partition", "sdb1"), ("Serial", "DD5641988396B")]), seats: vec![] },
                            DetailGroup { label: "Storage".into(), facts: facts(&[("Filesystem", "xfs"), ("Encryption", "Unlocked"), ("Mounted at", "/mnt/nas")]), seats: vec![] },
                        ],
                        note: Some("Wiping erases the contents of the drive.".into()),
                        actions: Some(Button { tone: Some(ButtonTone::Danger), ..sample_button("Wipe drive") }.render()),
                        ..DetailDanger::default()
                    }),
                    ..DetailSheet::default()
                };
                let dialog = Dialog::new(id.clone(), "Backup drive", DialogSize::Medium, sheet.render())
                    .with_action_row(ActionRow::new(Button::dismiss("Close"), Button { disabled: true, ..Button::new("Done") }));
                html! { div data-catalog-specimen="anatomy" {
                    (Button { crown_dialog_open: Some(id), tone: Some(ButtonTone::Secondary), ..Button::new("Open unified drive modal") })
                    (dialog)
                } }
            },
            words: vec!["Open the window to see the drive's location, health and space, with explanations beside its actions. Advanced tools holds the hardware details. The sample actions do nothing.".into()],
        })
        (Exhibit {
            name: "Danger callout".into(), admin: true,
            piece: DangerCallout {
                title: "ALL DATA WILL BE PERMANENTLY LOST".into(),
                body: "Formatting erases EVERYTHING on this drive and cannot be undone. Back up anything you want to keep before continuing.".into(),
                meta: vec![
                    html! { p { "Drive: Samsung T7 · /dev/sdb · 2.0 TB" } },
                    html! { p { "State: Has existing files — all files will be erased" } },
                ],
                ..DangerCallout::default()
            }.render(),
            words: vec!["A warning makes the permanent loss clear before formatting a drive. This example does not change a drive.".into()],
        })
        (Exhibit {
            name: "Step strip".into(), admin: false,
            piece: StepStrip {
                items: [
                    ("plugged", 1, "Plugged in", StepState::Done),
                    ("unlocked", 2, "Unlocking", StepState::Active),
                    ("paired", 3, "Pair", StepState::Pending),
                    ("checked", 4, "Check drive", StepState::Error),
                ].into_iter().map(|(id, number, label, state)| StepItem {
                    id, number, label: label.into(), state,
                }).collect(),
                ..StepStrip::default()
            }.render(),
            words: vec![
                "A step strip shows the stages of a job in order. These examples show done, active, pending and error states together for comparison.".into(),
            ],
        })
        (Exhibit {
            name: "Step modal".into(), admin: false,
            piece: {
                let id = DialogId::new("test-step-modal").expect("static step modal id");
                let steps = StepStrip {
                    items: [
                        ("pick", 1, "Pick drive", StepState::Done),
                        ("pin", 2, "Box PIN", StepState::Active),
                        ("waiting", 3, "Waiting for Yes", StepState::Pending),
                        ("pool", 4, "In the pool", StepState::Pending),
                    ].into_iter().map(|(id, number, label, state)| StepItem {
                        id, number, label: label.into(), state,
                    }).collect(),
                    ..StepStrip::default()
                };
                let dialog = Dialog::new(id.clone(), "Connect a drive", DialogSize::Medium, html! {
                    (steps)
                    p { "Enter the box PIN to continue. This is an example; nothing is sent." }
                }).with_action_row(ActionRow::new(
                    Button::dismiss("Close"),
                    Button { disabled: true, ..Button::new("Continue") },
                ));
                html! {
                    (Button { crown_dialog_open: Some(id), tone: Some(ButtonTone::Secondary), ..Button::new("Open step modal") })
                    (dialog)
                }
            },
            words: vec![
                "Open the window to see the stages of a job above its status and actions. This example does not connect a drive.".into(),
            ],
        })
        (Exhibit {
            name: "Drive chiplet".into(), admin: true,
            piece: html! { div data-catalog-specimen="anatomy" {
                (DriveChiplet {
                    title: "Backup drive".into(),
                    subtitle: Some("Living room · USB · 4 TB".into()),
                    status: Some(StatusMark::new(MarkTone::Good, "Healthy / In pool")),
                    usage: Some(DriveChipletUsage { value: 1.5, max: 4.0, text: "1.5 TB used of 4 TB".into() }),
                    meta: Some("Last copy: today".into()),
                    actions: Some(html! { (sample_button("Copy now")) (sample_button("Eject safely")) }),
                    clickable: true,
                    ..DriveChiplet::default()
                })
            } },
            words: vec![
                "A drive chiplet puts a backup drive's state, space and last copy together with its actions. The card and buttons shown here are examples and do nothing.".into(),
            ],
        })
        (Exhibit {
            name: "Nominal backup drive modal".into(), admin: true,
            piece: {
                let id = DialogId::new("test-nominal-drive-modal").expect("static nominal drive modal id");
                let summary = DriveStatusSummary {
                    identity: "WDC WD40EFZZ-68CPAN0 · 4 TB · USB".into(),
                    status: Some(StatusMark::new(MarkTone::Good, "Synced — operating normally")),
                    connection: "Connected (ready for copies)".into(),
                    last_sync: "Dec 14, 5:42 PM · Completed".into(),
                    health: "Healthy".into(),
                    space: "1.5 TB used of 4 TB · 2.5 TB free".into(),
                    usage: Some(DriveChipletUsage { value: 1.5, max: 4.0, text: String::new() }),
                    technical_details: Some(html! {
                        dl class="ui-drive-status__facts" {
                            @for (label, value) in [("Backup label", "Verified"), ("LUKS2", "Verified"), ("Unlocked", "Yes"), ("XFS", "Verified"), ("Mounted read-write", "Yes")] {
                                div class="ui-drive-status__fact" { dt { (label) } dd { (value) } }
                            }
                        }
                    }),
                    ..DriveStatusSummary::default()
                };
                let dialog = Dialog::new(id.clone(), "Backup drive", DialogSize::Medium, html! {
                    (summary)
                    (sample_button("Eject safely"))
                }).with_action_row(ActionRow::new(
                    Button::dismiss("Close"),
                    sample_button("Check now"),
                ));
                html! { div data-catalog-specimen="anatomy" {
                    (Button { crown_dialog_open: Some(id), tone: Some(ButtonTone::Secondary), ..Button::new("Open backup drive modal") })
                    (dialog)
                } }
            },
            words: vec![
                "Open the window to see a synced backup drive. Technical details opens the five checks; the sample actions do not change a drive.".into(),
            ],
        })
        (Exhibit {
            name: "Drill-down".into(), admin: false,
            piece: drill_down_specimen(),
            words: vec![
                "A drill-down replaces one view with another in the same space. Back returns one step at a time.".into(),
                "The Provider view previews your choice and profile name on this page. It does not connect or save settings.".into(),
            ],
        })
        (Exhibit {
            name: "Tabbed manage dialog".into(),
            admin: false,
            piece: tabbed_manage_dialog_specimen(),
            words: vec![
                "The window opens on your list of tabs. Add a tab shows two ways to add one: install a repository or connect a service that's already running.".into(),
                "The visibility switch at the top of Add a tab applies whichever way you add a tab.".into(),
                "The two tabs and the helper can be opened here. The Remove, Check, Add and Copy buttons are for display only.".into(),
            ],
        })
        (Exhibit {
            name: "Settings Dialog (mixed fields + optional secret)".into(),
            admin: false,
            piece: settings_dialog_specimen(),
            words: vec![
                "A settings dialog shows the current status above the fields you can change. This example has two text fields, a checkbox and an optional password that starts blank.".into(),
                "Open the dialog and try sample values. Cancel closes it; Save is disabled because this example does not send or save anything.".into(),
            ],
        })
        (Exhibit { name: "Your Keys".into(), admin: false, piece: your_keys_specimen(),
            words: vec!["Open a key to try its write-only form and live verification. This specimen never saves or sends values.".into()] })
    });
    let readbacks=[("Capabilities",[("Component catalog","Enabled"),("Health checks","Enabled")]),("Settings",[("Default section","Component Showcase"),("Refresh interval","30 seconds")])];
    let editor=ConfigEditor{name_label:"Display name".into(),name:"Test catalog".into(),selection_label:"Default section".into(),choices:["Component Showcase","How it works"].into_iter().map(|label|ConfigChoice{label:label.into()}).collect(),toggle_label:"Automatic health checks".into(),checked:true,reset_label:"Reset".into(),save_label:"Save".into()};
    let table=SettingsTable{headings:["Setting".into(),"Value".into(),"Source".into(),"Status".into()],rows:[("Default tab","showcase","shell","Active"),("Health interval","30s","profile","Active"),("External actions","disabled","catalog","Specimen")].into_iter().map(|(setting,value,source,status)|SettingsRow{setting:setting.into(),value:value.into(),source:source.into(),status:status.into()}).collect()};
    let config=Panel{id:"config".into(),active:false,kind:PanelKind::Configuration,catalog_specimen:Some("test-configuration-patterns".into()),content:html!{
      (SubpanelHeader{kicker:"Configuration specimens".into(),title:"Configuration".into(),description:"Three appliance settings patterns.".into(),trailing:Badge::new("3 patterns").render()})
      (ViewLayout{kind:ViewLayoutKind::Configuration,content:html!{
       (ConfigPattern{pattern:"readback".into(),marker:"Pattern A".into(),title:"Sectioned Readback".into(),kind:ConfigKind::Readback,body:html!{@for (title,items) in readbacks{(ReadbackSection{title:title.into(),entries:items.into_iter().map(|(label,value)|ReadbackEntry{label:label.into(),value:value.into()}).collect()})}}})
       (ConfigPattern{pattern:"form".into(),marker:"Pattern B".into(),title:"Form Editor".into(),kind:ConfigKind::Form,body:editor.render()})
       (ConfigPattern{pattern:"grid".into(),marker:"Pattern C".into(),title:"Settings Grid".into(),kind:ConfigKind::Table,body:table.render()})
      }})
    }};
    let health = Panel {
        id: "health".into(),
        active: false,
        kind: PanelKind::Basic,
        catalog_specimen: None,
        content: HealthBoard {
            check_label: "Check again".into(),
            idle_caption: "Not checked yet".into(),
        }.render(),
    };
    let atoms=[("Fade in / out",MotionAtom::Fade,"Fade"),("Slide up / down",MotionAtom::Slide,"Slide"),("Scale presence",MotionAtom::Scale,"Scale"),("Color crossfade",MotionAtom::Color,"Color"),("Height collapse / expand",MotionAtom::Height,"Height")];
    let composed=[("Toggle slider travel",MotionDetailStage::Toggle,"Play"),("Modal fade + scale",MotionDetailStage::Modal{dialog_label:"Dialog".into()},"Play"),("Toast enter / exit",MotionDetailStage::Toast{message:"Settings saved".into()},"Play"),("Progress stripe",MotionDetailStage::Progress,"Start demo"),("Spinner / indicator",MotionDetailStage::Spinner{accessible_label:"Demo indicator".into()},"Start demo")];
    let animations=Panel{id:"animations".into(),active:false,kind:PanelKind::Animations,catalog_specimen:Some("indranet-animation-lab".into()),content:html!{
      (SubpanelHeader{kicker:"IndraNet Animation Lab".into(),title:"Animations".into(),description:"Motion primitives proven here before they reflect through crown panes.".into(),trailing:StillnessControl{label:"Stillness".into()}.render()})
      (AnimationBand{id:"atoms".into(),title:"Band A — Motion Atoms".into(),description:"Small, explicit transitions. Each specimen moves only when played.".into(),content:ViewLayout{kind:ViewLayoutKind::Animation,content:html!{@for (title,atom,label) in atoms{(MotionAtomSpecimen{title:title.into(),atom,jewel_label:label.into(),play_label:"Play".into()})}}}.render()})
      (AnimationBand{id:"composed".into(),title:"Band B — Composed Motion".into(),description:"Reusable reflections raise cards while their stage keeps hit geometry fixed.".into(),content:ViewLayout{kind:ViewLayoutKind::Animation,content:html!{
        (AnimationSpecimen{title:"Button hover / press".into(),kind:MotionKind::Plain,hover:true,catalog_id:None,description:None,stage:MotionDetailStage::Button{label:"Hover me".into()}.render(),play_label:None})
        (AnimationSpecimen{title:"Stable-stage raise — MOTION-TRANCH-01".into(),kind:MotionKind::Plain,hover:true,catalog_id:Some("MOTION-TRANCH-01".into()),description:Some("REST → ENTER (pointer/focus on stage) → HOLD → EXIT → REST. The pointer-transparent face rises 3px with calm depth/glimmer while the stage hit box and status border identity stay fixed; interruption or Stillness restores REST.".into()),stage:StableCardStage{title:"Fixed stage".into(),detail:"Raise + depth/glimmer".into()}.render(),play_label:Some("Play / Stillness".into())})
        @for (title,stage,play) in composed{(AnimationSpecimen{title:title.into(),kind:MotionKind::Plain,hover:false,catalog_id:None,description:None,stage:stage.render(),play_label:Some(play.into())})}
      }}.render()})
      (AnimationBand{id:"lifecycle".into(),title:"Band C — Yijing Lifecycle".into(),description:"REST → ENTER → HOLD → EXIT → REST".into(),content:MotionLifecycleStage{phase:MotionPhase::Rest,jewel_label:"Jewel".into(),play_label:"Run lifecycle".into()}.render()})
      (AnimationBand{id:"accessibility".into(),title:"Band D — Accessibility".into(),description:"Compare ordinary motion with the reduced-motion result.".into(),content:ReducedMotionGroup{normal_title:"Normal".into(),normal_stage:MotionStage{label:"Move".into()}.render(),normal_play_label:"Play".into(),reduced_title:"Reduced motion".into(),reduced_stage:MotionStage{label:"Settle".into()}.render(),reduced_play_label:"Play".into()}.render()})
    }};
    let lists=room("lists",false,html! {
        (Exhibit { name:"Listing row".into(), admin:true, piece:crate::listing::ListingRows {
            label:"Files in torrents".into(), seats:vec![], rows:vec![
                crate::listing::ListingRow { kind:crate::listing::ListingKind::Folder, name:"Show S01".into(), count:None, checked:false, cursor:false, input_name:None, input_value:None, seats:Default::default() },
                crate::listing::ListingRow { kind:crate::listing::ListingKind::File, name:"movie.mkv".into(), count:Some(2), checked:true, cursor:true, input_name:None, input_value:None, seats:Default::default() },
                crate::listing::ListingRow { kind:crate::listing::ListingKind::File, name:"notes.txt".into(), count:None, checked:false, cursor:false, input_name:None, input_value:None, seats:Default::default() },
            ],
        }.render(), words:vec![
            "A listing row is one entry in a folder: a box you tick to gather it, its name, and LINKED with a number when the file already has other names on the same disk. A folder's name ends with a slash. The rows shown here are for looking at; on the Linker tab, ticking a box gathers that entry.".into(),
            "The arrow at the left marks the row the keyboard is on. Move it with j and k, or the up and down arrow keys.".into(),
            "You will meet it in Admin Mode on the Linker tab.".into(),
        ] })
        (Exhibit { name:"Path line".into(), admin:true, piece:html! {
            (crate::listing::PathLine {
                label: "Where you are".into(),
                trail: [("nas", false), ("torrents", false), ("complete", true)].into_iter()
                    .map(|(text, current)| crate::listing::Crumb { text: text.into(), current, ..Default::default() }).collect(),
                pocket: ["/mnt/nas/torrents/complete/Show S01", "/mnt/nas/torrents/complete/movie.mkv"].into_iter()
                    .map(|path| crate::listing::PocketItem { path: path.into(), ..Default::default() }).collect(),
                seats: crate::listing::PathLineSeats {
                    pocket_summary: vec![DataSeat::new("data-explain-part", Some("pocket".into()))
                        .expect("static pocket summary seat name")],
                    ..Default::default()
                },
            })
            (crate::listing::PathLine { label:"Where you are".into(), trail:vec![crate::listing::Crumb{text:"nas".into(),current:true,seats:vec![]}], pocket:vec![], seats:Default::default() })
        }, words:vec![
            "A path line says where you stand, and holds the pocket. The one shown here is for looking at; on the Linker tab, pressing a folder in it goes back there.".into(),
            "The pocket holds what you have gathered, from any folder. Open it to see each item; × takes one out, and Empty pocket takes them all out. Press d to drop links to everything in the pocket into the folder you are standing in. A link is the same file under a second name, so a dropped file takes no extra space. Its × is the icon button from the Buttons & switches room.".into(),
            "You will meet it in Admin Mode on the Linker tab.".into(),
        ] })
    });
    let scale_strip = room("scale-strip",false,html! {
        (Exhibit {
            name:"Scale strip".into(), admin:false,
            piece:crate::composite::ScaleStrip {
                label:"Sample whole".into(), first:1, last:254,
                bands:[
                    ("gateway", "Gateway", 1, 1, crate::composite::ScaleTone::Primary, None, "One unit"),
                    ("reserved", "Reserved", 2, 27, crate::composite::ScaleTone::Accent, Some("10%"), "26 units"),
                    ("pool", "Lease pool", 28, 250, crate::composite::ScaleTone::Success, Some("88%"), "223 units"),
                    ("spare", "Spare", 251, 254, crate::composite::ScaleTone::Muted, None, "4 units"),
                ].into_iter().map(|(id,name,first,last,tone,inside,caption)| crate::composite::ScaleBand {
                    id:id.into(), name:name.into(), first, last, tone:Some(tone),
                    inside:inside.map(Into::into), caption:Some(caption.into()), ..Default::default()
                }).collect(),
                marks:[5,12,40].into_iter().map(|unit| crate::composite::ScaleMark { unit, label:format!("Mark {unit}") }).collect(),
                ..Default::default()
            }.render(),
            words:vec!["A whole drawn to scale, with bands and marks.".into()],
        })
    });
    let explain_cards=room("explain-cards",false,html! {
        button type="button" data-explain-cards-open="explain-cards-demo" { "Explain" }
        div class="ui-exhibit__variants" {
            button type="button" data-explain-part="sample-button" { "Save" }
            label data-explain-part="sample-switch" { input type="checkbox"; "Automatic health checks" }
            span data-explain-part="sample-spinner" { (LoadingSpinner { size:Size::Medium, label:Some("Loading".into()), inline:true, hidden:false, hx:Default::default(), seats:Vec::new() }) }
            div data-explain-part="sample-toast" { (VisibleToast { kind:ToastKind::Success, message:"Settings saved".into() }.render_inert()) }
        }
        (crate::composite::ExplainCards { name:"explain-cards-demo".into(), cards:vec![
            crate::explain_card!("sample-button", "Button", "A button is for one action, and its label names that action.", Limit, "The ones shown here are for looking at: pressing them does nothing."),
            crate::explain_card!("sample-switch", "Switch", "A switch shows whether one thing is on or off.", Limit, "The ones shown here flip and change nothing else."),
            crate::explain_card!("sample-spinner", "Loading spinner", "A spinner is a small turning ring.", Does, "It means the site is fetching or doing something and is not finished yet."),
            crate::explain_card!("sample-toast", "Toast", "A toast is a short message that appears near the top of the page after something happens.", Does, "It stays a few seconds, longer while the pointer rests on it, and then goes away.")
        ] })
    });
    let tabs=TabStrip{label:"Test sections".into(),depth:TabDepth::Panel,categories:false,tabs:[("how-it-works","How it works"),("tiles","Tiles"),("buttons-switches","Buttons & switches"),("messages","Messages"),("lists","Lists"),("details","Details"),("animations","Motion"),("showcase","Component Showcase"),("config","Configuration"),("health","Health Status"),("scale-strip","Scale strip"),("explain-cards","Explain cards")].into_iter().enumerate().map(|(i,(id,label))|TabChoice{id:id.into(),label:label.into(),active:i==0}).collect()};
    let tablet=Tablet{scope:"test".into(),tabs,panels:html!{(guide)(tiles)(buttons_switches)(messages)(lists)(details)(animations)(showcase)(config)(health)(scale_strip)(explain_cards)}};
    Fragment::new("test",html!{(tablet)}).render()
}