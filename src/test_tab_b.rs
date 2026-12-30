//! Category-B component-showcase bodies, built from xenia-kit primitives.
//!
//! This module returns category contents only: it deliberately does not add
//! the surrounding ShowcaseCategory section or its h3 heading.
use crate::composite::Exhibit;
use crate::{
    html, FolderPicker, Markup, Render, ScheduleModal,
    composite::{
        FieldHelp, FieldHelpSeats, FieldWithHelp, MarkTone, RangeField, RangeFieldSeats, StatusMark,
    },
    present::{Paragraph, ShowcaseArticle, ShowcaseRow, CatalogGrid, CatalogKind, Text, TextKind, SliderValue, List},
    specimen::{SliderLabels,AddressBoundaryReadouts,ScaffoldGrid,ProgressGroup,ProgressGroupKind,BreadcrumbReadout,FileSelectionReadout},
    layout::{ShowcaseGrid, ShowcaseItem},
    showcase,
    upload::{
        DirectoryBrowser, DirectoryCrumb, DirectoryEntry, DirectoryExpansion,
        DirectoryLocation, DirectoryTree, UploadControls, UploadPack, UploadProgress,
        UploadProgressList, UploadProgressPlacement, UploadStatus,
    },
    ux::{
        ActionRow, Badge, Button, ButtonTone, Cell, Dialog, DialogId, DialogSize, FileInput, Form, Hx, Input,
        ProgressBar, ProgressKind, ScaffoldSlot, Select, SelectOption, Size, Skeleton, SkeletonChild, SkeletonLine, Slider,
        SlotLifecycle, Table, TextBox, TextBoxKind, Toggle,
    },
};

fn flow(parts: impl IntoIterator<Item = Markup>) -> Markup {
    html! { @for part in parts { (part) } }
}

fn grid(parts: impl IntoIterator<Item = Markup>) -> Markup {
    ShowcaseGrid { content: flow(parts) }.render()
}

fn item(title: &str, builder: &str, content: Markup) -> Markup {
    ShowcaseItem { title: title.into(), builder: Some(builder.into()), content }.render()
}

fn slider(min: i64, max: i64, value: i64, step: Option<u64>, disabled: bool, dhcp: bool) -> Markup {
    Slider {
        min,
        max,
        value,
        step,
        disabled,
        dhcp_boundary: dhcp,
        hx: Hx::default(),
        seats: Vec::new(),
        ..Slider::default()
    }
    .render()
}

fn progress(
    kind: ProgressKind,
    label: &str,
    right: Option<&str>,
    aria_label: &str,
    value: Option<u8>,
    fill_text: Option<&str>,
    styled_labels: bool,
    default_fill: bool,
) -> Markup {
    ProgressBar {
        kind,
        label: label.into(),
        right: right.map(str::to_owned),
        aria_label: aria_label.into(),
        value,
        fill_text: fill_text.map(str::to_owned),
        styled_labels,
        default_fill,
        hx: Hx::default(),
        seats: Vec::new(),
    }
    .render()
}

fn upload_pack() -> Markup {
    let location = DirectoryLocation::new(
        "Specimen directory path",
        "/mnt/nas/media",
        vec![
            DirectoryCrumb::new("nas", "/mnt/nas"),
            DirectoryCrumb::new("media", "/mnt/nas/media").current(),
        ],
    );
    let tree = DirectoryTree::new(
        "Sample directories",
        vec![
            DirectoryEntry::new("/mnt/nas", "nas").expansion(DirectoryExpansion::Expanded),
            DirectoryEntry::new("/mnt/nas/media", "media")
                .selected(true)
                .expansion(DirectoryExpansion::Expanded),
            DirectoryEntry::new("/mnt/nas/backups", "backups")
                .expansion(DirectoryExpansion::Collapsed),
        ],
    );
    UploadPack::new(
        Vec::new(),
        DirectoryBrowser::new(
            location,
            tree,
            "Refresh specimen directory",
            "Admin action unavailable",
        ),
        UploadControls::new(
            "Upload specimen files",
            "Upload Selected Files",
            "No files selected",
        ),
    )
    .render()
}

fn progress_uploads() -> Markup {
    let rows = vec![
        UploadProgress::new(
            "queued-backup.tar",
            UploadStatus::Pending,
            2,
            "2 MB",
            "100 MB",
        ),
        UploadProgress::new(
            "family-video.mp4",
            UploadStatus::Uploading,
            64,
            "640 MB",
            "1 GB",
        )
        .with_speed("24 MB/s"),
        UploadProgress::new(
            "photos.zip",
            UploadStatus::Completed,
            100,
            "80 MB",
            "80 MB",
        ),
        UploadProgress::new(
            "blocked.exe",
            UploadStatus::Error,
            18,
            "18 MB",
            "100 MB",
        )
        .with_error("File type is not accepted"),
    ];
    UploadProgressList::new(rows, UploadProgressPlacement::ProgressPanel).render()
}

fn lifecycle_slot(name: &str, placeholder: &str, fill: &str, state: SlotLifecycle) -> ScaffoldSlot {
    let mut slot = ScaffoldSlot::new("test", name, state).expect("valid showcase slot");
    slot.placeholder = Some(placeholder.into());
    slot.fill = Some(fill.into());
    slot
}

fn skeleton_pending() -> Markup {
    let slot = lifecycle_slot(
        "showcase-skeleton-pending",
        "summary",
        "summary",
        SlotLifecycle::Pending {
            children: vec![SkeletonChild::Stack(vec![
                SkeletonChild::Line(SkeletonLine::Full),
                SkeletonChild::Line(SkeletonLine::Medium),
            ])],
            message: "Waiting for the summary…".into(),
        },
    );
    Skeleton::new("test", "1")
        .expect("valid showcase guest")
        .with_label("Pending summary skeleton")
        .with_children(vec![
            SkeletonChild::Row(vec![
                SkeletonChild::Avatar,
                SkeletonChild::Stack(vec![
                    SkeletonChild::Line(SkeletonLine::Medium),
                    SkeletonChild::Line(SkeletonLine::Short),
                ]),
            ]),
            SkeletonChild::LifecycleSlot(slot),
        ])
        .render()
}

fn skeleton_ready() -> Markup {
    let slot = lifecycle_slot(
        "showcase-skeleton-ready",
        "summary",
        "summary",
        SlotLifecycle::Ready {
            updated_at: Some(1_791_993_183_924),
            content: html! {(Text{kind:TextKind::Strong,content:html!{"Summary ready"}})(Paragraph{text:"Three regions arrived independently.".into()})},
        },
    );
    Skeleton::new("test", "1")
        .expect("valid showcase guest")
        .with_label("Ready summary frame")
        .with_children(vec![SkeletonChild::LifecycleSlot(slot)])
        .render()
}

fn skeleton_fault() -> Markup {
    let slot = lifecycle_slot(
        "showcase-skeleton-fault",
        "summary",
        "summary",
        SlotLifecycle::Fault {
            error: "Read timed out".into(),
            children: vec![SkeletonChild::Stack(vec![SkeletonChild::Line(
                SkeletonLine::Short,
            )])],
            message: "Read timed out.".into(),
            retry_guest: "test".into(),
            retry_key: "showcase-skeleton-fault".into(),
        },
    );
    Skeleton::new("test", "1")
        .expect("valid showcase guest")
        .with_label("Summary frame with local fault")
        .with_children(vec![SkeletonChild::LifecycleSlot(slot)])
        .render()
}

fn slot_pending() -> Markup {
    lifecycle_slot(
        "showcase-slot-pending",
        "portal details",
        "details",
        SlotLifecycle::Pending {
            children: vec![SkeletonChild::Stack(vec![
                SkeletonChild::Line(SkeletonLine::Full),
                SkeletonChild::Line(SkeletonLine::Medium),
            ])],
            message: "Loading portal details…".into(),
        },
    )
    .render()
}

fn slot_ready() -> Markup {
    lifecycle_slot(
        "showcase-slot-ready",
        "portal details",
        "details",
        SlotLifecycle::Ready {
            updated_at: Some(1_791_993_183_924),
            content: html! {(Text{kind:TextKind::Strong,content:html!{"Portal details loaded."}})(Paragraph{text:"Ready content occupies the same slot frame.".into()})},
        },
    )
    .render()
}

fn slot_fault() -> Markup {
    lifecycle_slot(
        "showcase-slot-fault",
        "portal details",
        "details",
        SlotLifecycle::Fault {
            error: "Read failed (HTTP 503)".into(),
            children: Vec::new(),
            message: "Read failed (HTTP 503).".into(),
            retry_guest: "test".into(),
            retry_key: "showcase-slot-fault".into(),
        },
    )
    .render()
}

pub(super) fn row_info_tile() -> Markup {
    flow([Paragraph{text:"A flexible row information tile component for displaying structured data with icons, badges, metadata, and actions.".into()}.render(), grid([showcase::row_info_tile()])])
}

pub(super) fn dropdowns() -> Markup {
    flow([
        Paragraph{text:"Dropdown menus that open on press, providing a list of selectable options.".into()}.render(),
        grid([showcase::select()]),
        item("Usage Notes", "xenia_kit::present::List", List{ordered:false,entries:vec![html!{"Press anywhere on the dropdown trigger to open the options list"},html!{"Keyboard accessible"}]}.render()),
    ])
}

pub(super) fn slider_category() -> Markup {
    let readout=|n: &str| SliderValue{label:"Value:".into(),value:n.into()}.render();
    flow([Paragraph{text:"Range slider component for selecting numeric values within a min/max range.".into()}.render(),grid([
        item("Basic Slider", "xenia_kit::ux::Slider", html!{(slider(0,100,50,None,false,false))(readout("50"))}),
        item("Slider with Labels", "xenia_kit::ux::Slider", html!{(SliderLabels{start:"More Leases".into(),end:"More Reservations".into()})(slider(0,100,25,None,false,false))(readout("25"))}),
        item("Slider with Step", "xenia_kit::ux::Slider", html!{(slider(0,100,75,Some(5),false,false))(readout("75"))}),
        item("Disabled Slider", "xenia_kit::ux::Slider", html!{(slider(0,100,75,None,true,false))(readout("75"))}),
        item("DHCP Reservation Example", "xenia_kit::ux::Slider", html!{(slider(8,247,50,None,false,true))(readout("50"))(AddressBoundaryReadouts{reserved_prefix:"192.168.123.2 - 192.168.123.".into(),reserved_end:"51".into(),pool_prefix:"192.168.123.".into(),pool_start:"52".into(),pool_suffix:" - 192.168.123.250".into()})}),
        item("Range slider", "xenia_kit::ux::Slider", Slider { id: Some("test-range-slider".into()), aria_label: Some("Range slider".into()), min: 0, max: 100, value: 50, input_seats: vec![crate::fragment::DataSeat::new("data-test-range-input", None).expect("valid specimen seat")], ..Slider::default() }.render()),
        item("Range field", "xenia_kit::composite::RangeField", RangeField {
            label: "Context window (tokens)".into(),
            slider: Slider {
                id: Some("test-range-field-slider".into()),
                min: 2048,
                max: 32768,
                value: 8192,
                step: Some(1024),
                ..Slider::default()
            },
            input: Input {
                id: Some("test-range-field-input".into()),
                kind: Some("number".into()),
                min: Some("2048".into()),
                max: Some("32768".into()),
                step: Some("1".into()),
                value: Some("8192".into()),
                compact: true,
                ..Input::default()
            },
            min_label: Some("2,048".into()),
            max_label: Some("32,768".into()),
            ceiling_pct: Some(55.0),
            ceiling_label: Some("Fits here".into()),
            reset_label: Some("Model default (8,192)".into()),
            hint: Some("Drag past the marker to preview memory overflow.".into()),
            seats: RangeFieldSeats {
                root: vec![crate::fragment::DataSeat::new("data-test-range-field", None).expect("valid specimen seat")],
                slider: vec![crate::fragment::DataSeat::new("data-test-range-field-slider", None).expect("valid specimen seat")],
                input: vec![crate::fragment::DataSeat::new("data-test-range-field-input", None).expect("valid specimen seat")],
                reset: vec![crate::fragment::DataSeat::new("data-test-range-field-reset", None).expect("valid specimen seat")],
                ..RangeFieldSeats::default()
            },
            ..RangeField::default()
        }.render()),
    ])])
}

pub(super) fn field_help_category() -> Markup {
    let seat_of = |name: &str| {
        vec![crate::fragment::DataSeat::new(name, None).expect("valid specimen seat")]
    };
    let select_choices = |options: &[(&str, &str, bool)]| {
        options
            .iter()
            .map(|(value, label, selected)| SelectOption {
                value: (*value).into(),
                label: (*label).into(),
                selected: *selected,
                disabled: false,
            })
            .collect()
    };
    flow([
        Paragraph {
            text: "Compact keyboard-accessible field help disclosures seated beside form labels, with optional always-visible warnings.".into(),
        }
        .render(),
        grid([
            item(
                "Collapsed help on Select",
                "xenia_kit::composite::FieldWithHelp",
                FieldWithHelp {
                    label: "Memory cache precision".into(),
                    label_for: Some("test-field-help-cache-select".into()),
                    help: FieldHelp {
                        id: Some("test-field-help-cache-info".into()),
                        aria_label: Some("More information about Memory cache precision".into()),
                        description: Some("Chooses how tightly recent conversation memory is stored.".into()),
                        declared: Some("Declared by model: q8_0".into()),
                        primitive_meaning: Some("Higher precision keeps exact recall at the cost of extra graphics memory.".into()),
                        change_cost: Some("Applies after restarting this slot.".into()),
                        ..FieldHelp::default()
                    },
                    control: Select {
                        id: Some("test-field-help-cache-select".into()),
                        aria_describedby: Some("test-field-help-cache-info".into()),
                        choices: select_choices(&[
                            ("f16", "Full (f16)", false),
                            ("q8_0", "Balanced (q8_0)", true),
                            ("q4_0", "Compact (q4_0)", false),
                        ]),
                        ..Select::default()
                    }
                    .render(),
                    ..FieldWithHelp::default()
                }
                .render(),
            ),
            item(
                "Expanded help disclosure",
                "xenia_kit::composite::FieldWithHelp",
                FieldWithHelp {
                    label: "Keep memory cache on graphics card".into(),
                    label_for: Some("test-field-help-offload-select".into()),
                    help: FieldHelp {
                        id: Some("test-field-help-offload-info".into()),
                        open: true,
                        aria_label: Some("More information about Keep memory cache on graphics card".into()),
                        description: Some("Controls whether conversation memory stays in graphics memory or moves to system memory.".into()),
                        declared: Some("Default: On".into()),
                        primitive_meaning: Some("Keeping conversation memory on the graphics card answers faster while using more card blocks.".into()),
                        change_cost: Some("Applies after restarting this slot.".into()),
                        ..FieldHelp::default()
                    },
                    control: Select {
                        id: Some("test-field-help-offload-select".into()),
                        aria_describedby: Some("test-field-help-offload-info".into()),
                        choices: select_choices(&[
                            ("true", "On (faster responses)", true),
                            ("false", "Off (saves card blocks)", false),
                        ]),
                        ..Select::default()
                    }
                    .render(),
                    ..FieldWithHelp::default()
                }
                .render(),
            ),
            item(
                "Collapsed help with always-visible warning",
                "xenia_kit::composite::FieldWithHelp",
                FieldWithHelp {
                    label: "Search pooling".into(),
                    label_for: Some("test-field-help-pooling-select".into()),
                    help: FieldHelp {
                        id: Some("test-field-help-pooling-info".into()),
                        aria_label: Some("More information about Search pooling".into()),
                        description: Some("Selects how each sentence is summarized into a single search vector.".into()),
                        declared: Some("Declared by model: mean".into()),
                        primitive_meaning: Some("Saved search records must match the summary method that created them.".into()),
                        change_cost: Some("Requires rebuilding saved search records.".into()),
                        warning: Some("Changing search pooling makes existing saved vectors incompatible until re-indexed.".into()),
                        seats: FieldHelpSeats {
                            root: seat_of("data-test-field-help-root"),
                            warning: seat_of("data-test-field-help-warning"),
                            ..FieldHelpSeats::default()
                        },
                        ..FieldHelp::default()
                    },
                    control: Select {
                        id: Some("test-field-help-pooling-select".into()),
                        aria_describedby: Some("test-field-help-pooling-info".into()),
                        choices: select_choices(&[
                            ("mean", "Mean", true),
                            ("cls", "CLS token", false),
                            ("last", "Last token", false),
                        ]),
                        ..Select::default()
                    }
                    .render(),
                    ..FieldWithHelp::default()
                }
                .render(),
            ),
            item(
                "Range field with help and hint",
                "xenia_kit::composite::RangeField",
                RangeField {
                    label: "Context window (tokens)".into(),
                    slider: Slider {
                        id: Some("test-field-help-range-slider".into()),
                        min: 2048,
                        max: 32768,
                        value: 8192,
                        step: Some(1024),
                        ..Slider::default()
                    },
                    input: Input {
                        id: Some("test-field-help-range-input".into()),
                        kind: Some("number".into()),
                        min: Some("2048".into()),
                        max: Some("32768".into()),
                        step: Some("1".into()),
                        value: Some("8192".into()),
                        aria_describedby: Some("test-field-help-range-info".into()),
                        compact: true,
                        ..Input::default()
                    },
                    min_label: Some("2,048".into()),
                    max_label: Some("32,768".into()),
                    ceiling_pct: Some(55.0),
                    ceiling_label: Some("Fits here".into()),
                    reset_label: Some("Model default (8,192)".into()),
                    hint: Some("Drag past the marker to preview memory overflow.".into()),
                    help: Some(FieldHelp {
                        id: Some("test-field-help-range-info".into()),
                        aria_label: Some("More information about Context window".into()),
                        description: Some("Sets how much recent conversation the model remembers at once.".into()),
                        declared: Some("Model maximum: 32,768".into()),
                        primitive_meaning: Some("Larger windows hold longer chats and use more memory blocks.".into()),
                        change_cost: Some("Applies after restarting this slot.".into()),
                        ..FieldHelp::default()
                    }),
                    ..RangeField::default()
                }
                .render(),
            ),
        ]),
    ])
}

pub(super) fn textbox() -> Markup {
    flow([Paragraph{text:"Reliable text display component for logs, code, terminal output, and other text content.".into()}.render(),grid([
        item(
            "Log Variant",
            "xenia_kit::ux::TextBox",
            TextBox {
                kind: TextBoxKind::Log,
                title: Some("System Logs".into()),
                content: "[2025-12-08 18:53:57] [INFO] Starting reinstallation of legacy installer tab: testTab\n[2025-12-08 18:55:28] [INFO] Legacy installer tab 'testTab' reinstalled successfully".into(),
                empty: false,
                copy_label: Some("Copy".into()),
                refresh_label: Some("Refresh".into()),
                delegated: true,
                hx: Hx::default(),
                seats: Vec::new(),
                copy_seats: Vec::new(),
            }
            .render(),
        ),
        item(
            "Code Variant",
            "xenia_kit::ux::TextBox",
            TextBox {
                kind: TextBoxKind::Code,
                title: None,
                content: "function calculateTotal(items) { return items.reduce((sum, item) => sum + (item.price * item.quantity), 0); }".into(),
                empty: false,
                copy_label: Some("Copy".into()),
                refresh_label: None,
                delegated: false,
                hx: Hx::default(),
                seats: Vec::new(),
                copy_seats: vec![crate::fragment::DataSeat::new("data-example-copy", None).expect("valid specimen seat")],
            }
            .render(),
        ),
        item(
            "Terminal Variant",
            "xenia_kit::ux::TextBox",
            TextBox {
                kind: TextBoxKind::Terminal,
                title: None,
                content: "$ npm install -g serve\n$ serve -s build".into(),
                empty: false,
                copy_label: None,
                refresh_label: None,
                delegated: false,
                hx: Hx::default(),
                seats: Vec::new(),
                copy_seats: Vec::new(),
            }
            .render(),
        ),
        item(
            "With Placeholder",
            "xenia_kit::ux::TextBox",
            TextBox {
                kind: TextBoxKind::Log,
                title: None,
                content: "No log entries yet. Logs will appear here when available.".into(),
                empty: true,
                copy_label: None,
                refresh_label: None,
                delegated: false,
                hx: Hx::default(),
                seats: Vec::new(),
                copy_seats: Vec::new(),
            }
            .render(),
        ),
    ])])
}

pub(super) fn upload_components() -> Markup {
    let file=html!{
        (FileInput{label:"Select files".into(),button:"Choose Files".into(),display:"No files selected".into(),input_label:"Select test files".into(),display_label:"Selected test files".into(),multiple:true,delegated:true,input_seats:vec![crate::fragment::DataSeat::new("data-example-file-input",None).expect("valid specimen seat")],button_seats:vec![crate::fragment::DataSeat::new("data-example-file-button",None).expect("valid specimen seat")],display_seats:vec![crate::fragment::DataSeat::new("data-example-file-display",None).expect("valid specimen seat")],..FileInput::default()})
        (FileSelectionReadout{message:"No files selected".into(),submit_label:"Use selected files".into()})
        (FileInput{label:"Disabled".into(),button:"Choose File".into(),display:"Selection unavailable".into(),display_label:"Disabled file selection".into(),disabled:true,..FileInput::default()})
        (FileInput{label:"File error".into(),button:"Choose File".into(),display:"Rejected file".into(),display_label:"Rejected file selection".into(),error:Some("File type is not accepted".into()),..FileInput::default()})
    };
    html!{(Paragraph{text:"Working library controls and an Upload domain-pack specimen share the production vocabulary.".into()})
      (CatalogGrid{kind:CatalogKind::UploadLibrary,content:html!{
        (ShowcaseArticle{title:"Breadcrumbs".into(),content:html!{(showcase::breadcrumbs())(BreadcrumbReadout{path:"/mnt/nas/media/kids".into(),reset_label:"Reset to Root".into()})}})

        (ShowcaseArticle{title:"FileInput".into(),content:file})
      }})
      (Text{kind:TextKind::Heading3,content:html!{"Upload domain-pack specimen"}})(upload_pack())
    }
}

pub(super) fn progress_bar() -> Markup {
    let basic = ProgressGroup{kind:ProgressGroupKind::Basic,title:"Basic determinate".into(),content:
        grid([
            progress(ProgressKind::Medium, "Starting", Some("8%"), "Starting progress", Some(8), None, true, true),
            progress(ProgressKind::Medium, "Halfway", Some("50%"), "Halfway progress", Some(50), Some("50%"), true, true),
            progress(ProgressKind::Medium, "Complete", Some("100%"), "Complete progress", Some(100), Some("100%"), true, true),
            progress(ProgressKind::Medium, "Percentage hidden", None, "Progress without visible percentage", Some(72), None, true, true),
        ])}.render();
    let sizes = ProgressGroup{kind:ProgressGroupKind::Sizes,title:"Sizes".into(),content:
        grid([
            progress(ProgressKind::Small, "Small", Some("32%"), "Small progress", Some(32), None, false, false),
            progress(ProgressKind::Medium, "Medium", Some("58%"), "Medium progress", Some(58), None, false, false),
            progress(ProgressKind::Large, "Large", Some("84%"), "Large progress", Some(84), Some("84%"), false, false),
        ])}.render();
    let capacities = ProgressGroup{kind:ProgressGroupKind::Variants,title:"Capacity variants".into(),content:
        grid([
            progress(ProgressKind::Memory, "Memory", Some("68%"), "Memory used", Some(68), Some("68%"), false, false),
            progress(ProgressKind::Swap, "Swap", Some("24%"), "Swap used", Some(24), None, false, false),
            progress(ProgressKind::Process, "Process", Some("46%"), "Process capacity", Some(46), Some("46%"), false, false),
            progress(ProgressKind::Disk, "Disk", Some("82%"), "Disk used", Some(82), Some("82%"), false, false),
        ])}.render();
    let indeterminate = ProgressGroup{kind:ProgressGroupKind::Indeterminate,title:"Indeterminate activity".into(),content:
        progress(
            ProgressKind::Medium,
            "Preparing appliance update",
            Some("Working"),
            "Preparing appliance update",
            None,
            Some("Working"),
            true,
            false,
        )}.render();
    html!{(Paragraph{text:"General library primitives and their Upload domain-pack reflection. Progress reports job completion; capacity examples use meter semantics.".into()})(basic)(sizes)(capacities)(indeterminate)(Text{kind:TextKind::Heading4,content:html!{"Upload domain-pack states"}})(progress_uploads())}
}

pub(super) fn skeleton_slot() -> Markup {
    let intro = Paragraph { text: "Skeleton is the request-free first frame. Each slot moves from pending to ready, or reports a fault with retry while waiting for its own view data to load.".into() };
    html!{(intro)(ScaffoldGrid{guest:"test".into(),version:"1".into(),content:html!{
        (ShowcaseArticle{title:"Skeleton — pending".into(),content:skeleton_pending()})
        (ShowcaseArticle{title:"Skeleton — ready".into(),content:skeleton_ready()})
        (ShowcaseArticle{title:"Skeleton — fault with retry".into(),content:skeleton_fault()})
    }})(Text{kind:TextKind::Heading4,content:html!{"Slot states"}})(ScaffoldGrid{guest:"test".into(),version:"1".into(),content:html!{(slot_pending())(slot_ready())(slot_fault())}})}
}

pub(super) fn table() -> Markup {
    let stack_list = Table {
        headers: ["Service", "Status", "Note"].map(str::to_owned).to_vec(),
        rows: vec![
            vec![
                Cell::Text("Health Monitor".into()),
                Cell::Markup(Badge::new("Running").render()),
                Cell::Text("Ready to report".into()),
            ],
            vec![
                Cell::Text("Backup Sync".into()),
                Cell::Markup(Badge::new("Idle").render()),
                Cell::Text("Waiting for its next run".into()),
            ],
        ],
        ruled: true,
        stack_list: true,
        region_label: Some("Service status list".into()),
        unsortable_columns: vec![0, 1, 2],
        ..Table::default()
    };
    let scroll_grid = Table {
        headers: ["Date", "Backup", "Status", "Size"].map(str::to_owned).to_vec(),
        rows: (1..=10)
            .map(|day| vec![
                Cell::Text(format!("December {day}")),
                Cell::Text("Daily backup".into()),
                Cell::Text("Complete".into()),
                Cell::Text("1 GB".into()),
            ])
            .collect(),
        ruled: true,
        stack_grid: true,
        scroll_y: true,
        region_label: Some("Backup history example".into()),
        unsortable_columns: vec![0, 1, 2, 3],
        ..Table::default()
    };
    html! {
        (item("Service Table", "xenia_kit::ux::Table", showcase::table()))
        (item("Ruled stack-list table", "xenia_kit::ux::Table", stack_list.render()))
        (item("Scrollable ruled stack-grid table", "xenia_kit::ux::Table", scroll_grid.render()))
    }
}

pub(super) fn collapsible() -> Markup {
    grid([showcase::collapsible()])
}

fn services_status_specimen() -> Markup {
    let id = DialogId::new("test-services-status-modal").expect("valid specimen dialog id");
    let grid = || html! {
        div class="services-status-modal" {
            ul class="service-status-list" {
                @for (state, tone, description, name, enabled, href) in [
                    ("up", MarkTone::Good, "Media server", "Jellyfin", Some(true), Some("https://jellyfin.home.arpa")),
                    ("up", MarkTone::Good, "E-Book manager", "Calibre Web", Some(false), Some("https://calibre.home.arpa")),
                    ("down", MarkTone::Stopped, "Download manager", "Downloads", Some(false), Some("https://downloads.home.arpa")),
                    ("down", MarkTone::Stopped, "BitTorrent client", "Transmission", Some(true), Some("https://transmission.home.arpa")),
                    ("up", MarkTone::Good, "Assistant dashboard", "assistant", None, None),
                    ("up", MarkTone::Good, "Web interface", "home-ai", None, None),
                    ("up", MarkTone::Good, "Local chat model", "brain", None, None),
                    ("partial", MarkTone::Moving, "Photo library", "Photos", None, None),
                    ("unknown", MarkTone::Idle, "Music library", "Music", None, None),
                ] {
                    @let label = format!("{name}, {description}, {state}{}", enabled.map(|value| if value { ", enabled" } else { ", disabled" }).unwrap_or(""));
                    @let content = html! {
                        div class="service-item-info" {
                            @if let Some(enabled) = enabled {
                                span class="service-ed-badge" data-enabled=(if enabled { "true" } else { "false" }) aria-hidden="true" { (if enabled { "E" } else { "D" }) }
                            }
                            span class="service-description" { (StatusMark::new(tone, description)) }
                        }
                        div class="service-item-anchor" {
                            span class="service-name" { (name) }
                            @if href.is_some() { span class="service-link-arrow" aria-hidden="true" { "↗" } }
                        }
                    };
                    li class=(format!("service-status-item {state}")) data-enabled=[enabled.map(|value| if value { "true" } else { "false" })] aria-label=(&label) {
                        @if let Some(href) = href {
                            a class="service-item-content" href=(href) target="_blank" rel="noopener noreferrer" aria-label=(&label) { (content) }
                        } @else {
                            div class="service-item-content" { (content) }
                        }
                    }
                }
            }
        }
    };
    let mut dialog = Dialog::new(id.clone(), "Services Status", DialogSize::Large, grid());
    dialog.actions = Some(Button::dismiss("Close").render());
    dialog_exhibit("Services Status modal", "xenia_kit::ux::Dialog", "Open the window to see which sample services are running. A service with a link opens in a new tab.", html! {
        (Button { tone: Some(ButtonTone::Secondary), crown_dialog_open: Some(id), ..Button::new("Open Services Status") })
        (grid())
        (dialog)
    })
}

fn dialog_exhibit(name: &str, builder: &str, words: &str, piece: Markup) -> Markup {
    Exhibit { name: name.into(), builder: Some(builder.into()), admin: false, piece, words: vec![words.into()] }.render()
}

pub(super) fn dialog_exhibits() -> Markup {
    let [small, medium, large, full, form, stacked_parent_id, stacked_confirm_id] = [
        "test-small-modal",
        "ux-modal-demo-title-dialog", // `showcase::modal()` uses `ux-modal-demo-title`.
        "test-large-modal",
        "test-full-modal",
        "test-form-modal",
        "test-stacked-parent-modal",
        "test-stacked-confirm-modal",
    ]
    .map(|id| DialogId::new(id).expect("valid specimen dialog id"));
    let controls = ShowcaseRow {
        content: flow(
            [
                (&small, "Open small modal", Some(Size::Small)),
                (&medium, "Open medium modal", None),
                (&large, "Open large modal", None),
                (&full, "Open fullscreen modal", Some(Size::Large)),
                (&form, "Open form modal", None),
                (&stacked_parent_id, "Open stacked modal", None),
            ]
            .into_iter()
            .map(|(id, text, size)| {
                Button { size, crown_dialog_open: Some(id.clone()), ..Button::new(text) }.render()
            }),
        ),
        modal_controls: false,
    };
    let specimen = |id, title, size| {
        Dialog::new(id, title, size, html! { p { "Regular dialog body." } })
            .with_action_row(ActionRow::new(
                Button {
                    tone: Some(ButtonTone::Secondary),
                    ..Button::dismiss("Cancel")
                },
                Button::dismiss("Confirm"),
            ))
    };
    let readout = Dialog::new(
        large,
        "Large readout",
        DialogSize::Large,
        TextBox {
            kind: TextBoxKind::Code,
            title: None,
            content: "{\n  \"profile\": \"Example\",\n  \"status\": \"ready\"\n}".into(),
            empty: false,
            copy_label: None,
            copy_seats: Vec::new(),
            refresh_label: None,
            delegated: false,
            hx: Hx::default(),
            seats: Vec::new(),
        }.render(),
    ).with_action_row(ActionRow::new(
        Button::dismiss("Close"),
        // The readout shows the footer layout without a host clipboard action.
        Button { button_type: true, disabled: true, ..Button::new("Copy") },
    ));
    let form_id = "test-form-modal-form";
    let form_dialog = Dialog::new(
        form,
        "Footer-submit form",
        DialogSize::Medium,
        Form::render_dialog(form_id, html! {
            div data-dialog-form-fields {
                (Paragraph { text: "Press Enter in a field with text to save; Enter in a blank field does not save. Nothing is sent or stored.".into() })
                (Input {
                    label: Some("Name".into()),
                    name: Some("name".into()),
                    autofocus: true,
                    ..Input::default()
                })
                (Input {
                    label: Some("Note".into()),
                    name: Some("note".into()),
                    ..Input::default()
                })
            }
        }),
    ).with_action_row(ActionRow::new(
        Button::dismiss("Cancel"),
        Button { form: Some(form_id.into()), ..Button::new("Save") },
    ));
    let stacked_parent = Dialog::new(
        stacked_parent_id,
        "Stacked dialog",
        DialogSize::Medium,
        html! {
            (Paragraph { text: "Change the sample setting, then open the PIN confirmation. Nothing is saved.".into() })
            (Form {
                class: Some("test-form-specimen".into()),
                body: html! { (Toggle { label: Some("Include optional folders".into()), ..Toggle::default() }) },
                ..Form::default()
            })
        },
    ).with_action_row(ActionRow::new(
        Button::dismiss("Close"),
        Button {
            crown_dialog_open: Some(stacked_confirm_id.clone()),
            ..Button::new("Open PIN confirmation")
        },
    ));
    let stacked_confirm = Dialog::new(
        stacked_confirm_id,
        "Confirm with a PIN",
        DialogSize::Small,
        html! {
            (Paragraph { text: "Use sample digits, not a real PIN.".into() })
            (Input {
                label: Some("Sample PIN".into()),
                kind: Some("password".into()),
                autocomplete: Some("off".into()),
                autofocus: true,
                ..Input::default()
            })
        },
    ).with_action_row(ActionRow::new(
        Button::dismiss("Cancel"),
        Button::dismiss("Confirm"),
    ));
    let actions = ActionRow::new(Button::dismiss("Cancel"), Button::new("Confirm"));
    let sizes = html! {
        (controls)
        (specimen(small, "Small modal", DialogSize::Small))
        (showcase::modal())
        (readout)
        (specimen(full, "Fullscreen modal", DialogSize::Full))
        (form_dialog)
        (stacked_parent)
        (stacked_confirm)
    };
    let folders = FolderPicker {
        value: Some("/mnt/nas/vid-cap".into()),
        allow_new_folder: true,
        sample_tree: Some(r#"{
            "/mnt/nas": ["vid-cap", "movies", "music", "photos", "backups"],
            "/mnt/nas/vid-cap": ["podcasts", "tutorials", "clips"],
            "/mnt/nas/movies": ["sci-fi", "documentaries"],
            "/mnt/nas/music": ["albums", "live"],
            "/mnt/nas/photos": ["2025", "2026"],
            "/mnt/nas/backups": ["homeserver", "sample-laptop"]
        }"#.into()),
        ..FolderPicker::new(
            DialogId::new("test-folder-picker").expect("valid specimen dialog id"),
            "Destination",
            "destination",
            "/mnt/nas",
        )
    };
    let schedule_input = "test-schedule-modal-value";
    let schedule_start = "hourly";
    let schedule = ScheduleModal {
        value: Some(schedule_start.into()),
        target_input: Some(schedule_input.into()),
        ..ScheduleModal::new(DialogId::new("test-schedule-modal").expect("valid specimen dialog id"))
    };
    let schedule_specimen = html! {
        div class="ui-schedule-modal__fields" {
            label class="ui-input-wrapper" {
                span class="ui-input-label" { "Calendar expression" }
                (Input {
                    id: Some(schedule_input.into()),
                    kind: Some("text".into()),
                    value: Some(schedule_start.into()),
                    readonly: true,
                    ..Input::default()
                })
            }
            div {
                (Button {
                    tone: Some(ButtonTone::Secondary),
                    schedule_modal_open: Some(schedule.id.clone()),
                    ..Button::new("Change schedule")
                })
            }
        }
        (schedule)
    };
    html! {
        (dialog_exhibit("Dialog sizes & stacked confirmation", "xenia_kit::ux::Dialog", "Open windows in different sizes, try the sample form, or open a second window to confirm a choice. Nothing is sent or saved.", sizes))
        (services_status_specimen())
        (dialog_exhibit("Folder picker modal", "xenia_kit::folder_picker::FolderPicker", "Browse the sample folders and choose a destination. This does not change your real folders.", folders.render()))
        (dialog_exhibit("Schedule modal", "xenia_kit::schedule_modal::ScheduleModal", "Change how often the job would run. The choice fills the sample field but does not schedule a job.", schedule_specimen))
        (dialog_exhibit("Action row", "xenia_kit::ux::ActionRow", "A dialog footer puts Cancel and Confirm together. These buttons show the layout without changing anything.", actions.render()))
    }
}
