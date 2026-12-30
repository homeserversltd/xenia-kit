//! Category A showcase content composed only from typed xenia-kit builders.
//!
//! The caller owns the enclosing ShowcaseCategory; these functions return only
//! its content.
//! No HTML element tags or class values are authored here.
use crate::{
    html, Markup, Render, fragment::DataSeat,
    composite::{SubTab, SubTabs},
    specimen::{DeviceChoices, DriveChoice, CalendarReadout, TimeReadout, AddressCalendarItem, MonthlyCalendarItem, VisibilityCard,VisibilityTab,VisibilityTabSet,VisibilityNote,VisibilityNoteKind},
    present::{Text, TextKind,Paragraph,CatalogGrid,CatalogKind,ShowcaseArticle,ShowcaseRow,ShowcaseBox},
    layout::{ResolverOption, ResolverSpecimen, ShowcaseGrid, ShowcaseItem, StatusDot},
    ux::{
        Badge, Button, ButtonTone, Calendar, CalendarMode, Card, CardBody, CardState,
        Checkbox, EditableField, EditableSize, Input, IpCalendar, Size,
        Tab, Tabs, Textarea, TimePicker, Tone, VisibilityToggle,
    },
};

fn compose(parts: Vec<Markup>) -> Markup {
    html! { @for part in parts { (part) } }
}

fn item(title: &str, builder: &str, parts: Vec<Markup>) -> Markup {
    ShowcaseItem { title: title.into(), builder: Some(builder.into()), content: compose(parts) }.render()
}

fn grid(items: Vec<Markup>) -> Markup {
    ShowcaseGrid { content: compose(items) }.render()
}

fn badge(text: &str, tone: Option<Tone>, size: Option<Size>) -> Markup {
    Badge { text: text.into(), tone, size, ..Badge::default() }.render()
}

fn checkbox(label: &str, size: Option<Size>, checked: bool, disabled: bool, delegated: bool) -> Markup {
    Checkbox {
        label: label.into(),
        size,
        checked,
        disabled,
        delegated,
        ..Checkbox::default()
    }
    .render()
}

fn tab(label: &str) -> Tab {
    Tab { label: label.into(), ..Tab::default() }
}

pub(super) fn category_tabs(depth: u8) -> Markup {
    let tabs = |tabs: Vec<Tab>| Tabs {
        tabs,
        seats: vec![DataSeat::new("data-tab-depth", Some(depth.to_string())).expect("static tab depth seat")],
        ..Tabs::default()
    }.render();
    let inner_depth = depth + 1;
    let article=|title:&str, parts:Vec<Markup>| ShowcaseArticle{title:title.into(),content:html!{@for p in parts {(p)}}}.render();
    let intro = Paragraph { text: "One tab control powers the main tab bar, pane sections, and category chips — with shared depth, icon, visibility, and star support.".into() };
    let rows=grid(vec![
        article("Sizes", vec![ShowcaseRow{modal_controls:false,content:html!{
            (tabs(vec![Tab { label: "Small".into(), active: true, size: Some(Size::Small), ..Tab::default() }]))
            (tabs(vec![Tab { label: "Medium".into(), active: true, size: Some(Size::Medium), ..Tab::default() }]))
            (tabs(vec![Tab { label: "Large".into(), active: true, size: Some(Size::Large), ..Tab::default() }]))
        }}.render()]),
        article("States", vec![tabs(vec![
            Tab { label: "Active".into(), active: true, ..Tab::default() },
            tab("Inactive"),
            Tab { label: "Disabled".into(), disabled: true, ..Tab::default() },
            Tab { label: "Hidden".into(), hidden: true, ..Tab::default() },
            Tab { label: "Admin-only".into(), admin_only: true, ..Tab::default() },
        ])]),
        article("With icon", vec![tabs(vec![
            Tab { label: "Home".into(), icon: Some("⌘".into()), active: true, ..Tab::default() },
            Tab { label: "Profile".into(), icon: Some("👤".into()), ..Tab::default() },
            Tab { label: "Settings".into(), icon: Some("⚙".into()), ..Tab::default() },
        ])]),
        article("Visibility column", vec![Paragraph{text:"The same eye toggle every live tab bar carries — press to compare.".into()}.render(),tabs(vec![
            Tab {
                label: "Stats".into(), active: true,
                visibility: Some(VisibilityToggle { visible: true, label: "Hide Stats tab".into(), tab_column: true, ..VisibilityToggle::default() }),
                ..Tab::default()
            },
            Tab {
                label: "DHCP".into(),
                visibility: Some(VisibilityToggle { visible: false, label: "Show DHCP tab".into(), tab_column: true, ..VisibilityToggle::default() }),
                ..Tab::default()
            },
        ])]),
        article("Star column", vec![tabs(vec![
            Tab { label: "backBlaze".into(), active: true, starred: Some(true), star_label: Some("backBlaze tab is starred".into()), ..Tab::default() },
            Tab { label: "Upload".into(), starred: Some(false), star_label: Some("Star Upload tab".into()), ..Tab::default() },
        ])]),
        article("Eye and star together", vec![Paragraph{text:"When both columns are present the label centers between them.".into()}.render(),tabs(vec![Tab {
            label: "testing".into(), active: true,
            visibility: Some(VisibilityToggle { visible: true, label: "Hide testing tab".into(), tab_column: true, ..VisibilityToggle::default() }),
            starred: Some(true), star_label: Some("testing tab is starred".into()),
            ..Tab::default()
        }])]),
    ]);
    let inner = SubTabs {
        scope: "tabs-depth-inner".into(), label: "Nested sections".into(), depth: inner_depth, selected: None,
        tabs: vec![
            SubTab { id: "first".into(), label: "First".into(), content: html! { "First nested panel" }, ..SubTab::default() },
            SubTab { id: "second".into(), label: "Second".into(), content: html! { "Second nested panel" }, ..SubTab::default() },
        ],
        ..SubTabs::default()
    };
    let nested=ShowcaseBox{content:SubTabs {
        scope: "tabs-depth-outer".into(), label: "Outer sections".into(), depth, selected: None,
        tabs: vec![
            SubTab { id: "nested".into(), label: "Nested".into(), content: inner.render(), ..SubTab::default() },
            SubTab { id: "other".into(), label: "Other".into(), content: html! { "Other panel" }, ..SubTab::default() },
        ],
        ..SubTabs::default()
    }.render()};
    let overflow=ShowcaseBox{content:tabs([
        "Upload", "Stats", "backBlaze", "DHCP", "Firewall", "Wake on LAN", "Linker", "Test", "testing",
    ].into_iter().enumerate().map(|(index, label)| Tab { label: label.into(), active: index == 0, ..Tab::default() }).collect())};
    html!{(intro)(rows)(Text{kind:TextKind::Heading4,content:html!{"Nested depth"}})
        (Paragraph{text:"Each group sits one level deeper than the group that contains it. The category strip above shows wrapping chips.".into()})(nested)
        (Text{kind:TextKind::Heading4,content:html!{"Overflow"}})(Paragraph{text:"On a phone, scroll sideways to reach the rest of the row.".into()})(overflow)}
}

pub(super) fn category_inputs() -> Markup {
    grid(vec![
        item("Text Input", "xenia_kit::ux::Input", vec![Input { label: Some("Username".into()), kind: Some("text".into()), placeholder: Some("Enter username".into()), delegated: true, ..Input::default() }.render()]),
        item("Textarea", "xenia_kit::ux::Textarea", vec![Textarea {
            label: Some("Notes".into()),
            value: Some("Check backup status.\nRecord the result here.".into()),
            rows: Some(3),
            maxlength: Some(200),
            ..Textarea::default()
        }.render()]),
        item("Input with Error", "xenia_kit::ux::Input", vec![Input { label: Some("Email".into()), kind: Some("text".into()), value: Some("ab".into()), error: Some("Input must be at least 3 characters".into()), delegated: true, ..Input::default() }.render()]),
        item("Password Input", "xenia_kit::ux::Input", vec![Input { kind: Some("password".into()), placeholder: Some("Enter password".into()), ..Input::default() }.render()]),
        item("Required Field", "xenia_kit::ux::Input", vec![Input { required: true, placeholder: Some("This field is required".into()), ..Input::default() }.render()]),
        item("Disabled Input", "xenia_kit::ux::Input", vec![Input { value: Some("Cannot edit".into()), disabled: true, ..Input::default() }.render()]),
        item("Display Variant", "xenia_kit::ux::Input", vec![Input { value: Some("homeserver".into()), display: true, readonly: true, ..Input::default() }.render()]),
        item("Input Sizes", "xenia_kit::ux::Input", vec![
            Input { size: Some(Size::Small), placeholder: Some("Small input".into()), ..Input::default() }.render(),
            Input { size: Some(Size::Medium), placeholder: Some("Medium input".into()), ..Input::default() }.render(),
            Input { size: Some(Size::Large), placeholder: Some("Large input".into()), ..Input::default() }.render(),
        ]),
    ])
}

pub(super) fn category_cards() -> Markup {
    let action = Button { text: "Action".into(), tone: Some(ButtonTone::Primary), size: Some(Size::Small), ..Button::default() };
    grid(vec![
        item("Default Card", "xenia_kit::ux::Card", vec![Card { body: CardBody::Paragraph("This is a default card with some content.".into()), ..Card::default() }.render()]),
        item("Card with Header", "xenia_kit::ux::Card", vec![Card { body: CardBody::Paragraph("Card body content goes here.".into()), header: Some("Card Header".into()), ..Card::default() }.render()]),
        item("Card with Footer", "xenia_kit::ux::Card", vec![Card { body: CardBody::Text("Card with footer actions.".into()), footer: vec![action], body_wrapper: true, ..Card::default() }.render()]),
        item("Clickable Card", "xenia_kit::ux::Card", vec![Card { body: CardBody::Text("Press this card to interact.".into()), state: Some(CardState::Clickable), ..Card::default() }.render()]),
        item("Active Card", "xenia_kit::ux::Card", vec![Card { body: CardBody::Text("This card indicates an active state.".into()), state: Some(CardState::Active), ..Card::default() }.render()]),
        item("Error Card", "xenia_kit::ux::Card", vec![Card { body: CardBody::Text("This card indicates an error state.".into()), state: Some(CardState::Error), ..Card::default() }.render()]),
    ])
}

pub(super) fn category_badges() -> Markup {
    grid(vec![
        item("Badge Variants", "xenia_kit::ux::Badge", vec![ShowcaseRow{modal_controls:false,content:html!{
            (badge("Primary", Some(Tone::Primary), None)) (badge("Secondary", Some(Tone::Secondary), None))
            (badge("Success", Some(Tone::Success), None)) (badge("Warning", Some(Tone::Warning), None))
            (badge("Danger", Some(Tone::Danger), None)) (badge("Info", Some(Tone::Info), None))
        }}.render()]),
        item("Badge Sizes", "xenia_kit::ux::Badge", vec![badge("Small", None, Some(Size::Small)), badge("Medium", None, Some(Size::Medium)), badge("Large", None, Some(Size::Large))]),
        item("Badge Usage Examples", "xenia_kit::ux::Badge", vec![
            Text{kind:TextKind::Div,content:html! { "Status: " (badge("Online", Some(Tone::Success), None)) }}.render(),
            Text{kind:TextKind::Div,content:html! { "Count: " (badge("42", Some(Tone::Primary), None)) }}.render(),
            Text{kind:TextKind::Div,content:html! { "Alert: " (badge("Critical", Some(Tone::Danger), None)) }}.render(),
        ]),
    ])
}

pub(super) fn category_checkboxes() -> Markup {
    grid(vec![
        item("Basic Checkboxes", "xenia_kit::ux::Checkbox", vec![
            checkbox("Checked checkbox", None, true, false, true),
            checkbox("Unchecked checkbox", None, false, false, true),
            checkbox("Another checked", None, true, false, true),
        ]),
        item("Checkbox Sizes", "xenia_kit::ux::Checkbox", vec![
            checkbox("Small checkbox", Some(Size::Small), true, false, false),
            checkbox("Medium checkbox", Some(Size::Medium), false, false, false),
            checkbox("Large checkbox", Some(Size::Large), true, false, false),
        ]),
        item("Disabled Checkboxes", "xenia_kit::ux::Checkbox", vec![
            checkbox("Disabled unchecked", None, false, true, false),
            checkbox("Disabled checked", None, true, true, false),
        ]),
        item("Stats Tab Style (Grouped)", "xenia_kit::specimen::DeviceChoices",vec![DeviceChoices{device:"nas".into(),choices:vec![DriveChoice{label:"Read".into(),checked:true},DriveChoice{label:"Write".into(),checked:false}]}.render()]),
    ])
}

pub(super) fn category_utilities() -> Markup {
    grid(vec![
        item("Plus Button", "xenia_kit::ux::PlusButton", vec![
            crate::ux::PlusButton { size: Some(Size::Small), ..Default::default() }.render(),
            crate::ux::PlusButton { size: Some(Size::Medium), ..Default::default() }.render(),
            crate::ux::PlusButton { size: Some(Size::Large), ..Default::default() }.render(),
            crate::ux::PlusButton { secondary: true, ..Default::default() }.render(),
            crate::ux::PlusButton { disabled: true, ..Default::default() }.render(),
        ]),
        item("Editable Field", "xenia_kit::ux::EditableField", vec![
            EditableField { value: "Select to edit this text".into(), size: Some(EditableSize::Medium), aria_label: Some("Editable example".into()), seats: vec![crate::fragment::DataSeat::new("data-example-editable", None).expect("valid specimen seat")], ..EditableField::default() }.render(),
            EditableField { value: "Empty field — select to edit".into(), size: Some(EditableSize::Small), placeholder: true, ..EditableField::default() }.render(),
            EditableField { value: "Disabled field".into(), disabled: true, ..EditableField::default() }.render(),
        ]),
        item("Status Dot", "xenia_kit::layout::StatusDot", vec![
            Text{kind:TextKind::Div,content:html! { "Status: " (StatusDot::Up) " Online" }}.render(),
            Text{kind:TextKind::Div,content:html! { "Status: " (StatusDot::Down) " Offline" }}.render(),
            Text{kind:TextKind::Div,content:html! { "Status: " (StatusDot::Unknown) " Unknown" }}.render(),
        ]),
    ])
}

pub(super) fn category_visibility_system() -> Markup {
    let size=ShowcaseArticle{title:"Toggle sizes".into(),content:ShowcaseRow{modal_controls:false,content:html!{
        (VisibilityToggle { visible: true, size: Some(Size::Small), label: "Hide small specimen".into(), ..VisibilityToggle::default() })
        (VisibilityToggle { visible: false, size: Some(Size::Medium), label: "Show medium specimen".into(), ..VisibilityToggle::default() })
        (VisibilityToggle { visible: true, size: Some(Size::Large), label: "Hide large specimen".into(), ..VisibilityToggle::default() })
    }}.render()};
    let tab=ShowcaseArticle{title:"Tab states".into(),content:VisibilityTabSet{tabs:vec![
        VisibilityTab{label:"Visible tab".into(),visible:true,active:true,control_label:"Hide visible tab specimen".into()},
        VisibilityTab{label:"Hidden tab".into(),visible:false,active:false,control_label:"Show hidden tab specimen".into()},
    ],admin_label:"Admin-only tab".into()}.render()};
    let notes=html!{
        (VisibilityNote{kind:VisibilityNoteKind::ElementsChanged,title:"ElementsChanged Pull".into(),content:html!{"One data-free " (Text{kind:TextKind::Code,content:html!{"elements.changed"}}) " poke asks each held pane to refresh only its own session-projected element fragment; the active pane remains unchanged."}})
        (VisibilityNote{kind:VisibilityNoteKind::LiveMorph,title:"In-place view updates".into(),content:html!{"Live panes update in place without rebuilding the whole view. Matching elements stay untouched so active charts and controls do not flicker on refresh."}})
    };
    html!{(Paragraph{text:"Press each eye to compare the visible and hidden presentation.".into()})(CatalogGrid{kind:CatalogKind::Visibility,content:html!{
        (size)(tab)
        (VisibilityCard{title:"Element visible".into(),visible:true,control_label:"Hide element specimen".into(),state_label:"Visible".into()})
        (VisibilityCard{title:"Element dimmed hidden".into(),visible:false,control_label:"Show element specimen".into(),state_label:"Dimmed hidden".into()})
        (notes)
    }})}
}

pub(super) fn category_calendar_time() -> Markup {
    let weekdays = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
        .into_iter().map(str::to_owned).collect();
    let month_days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        .into_iter().map(str::to_owned).collect();
    grid(vec![
        item("Calendar - Weekly Mode", "xenia_kit::ux::Calendar", vec![Calendar { mode: CalendarMode::Weekdays(weekdays), hx: Default::default() }.render(),CalendarReadout{value:String::new()}.render()]),
        MonthlyCalendarItem{title:"Calendar - Monthly Mode".into(),content:Calendar {
            mode: CalendarMode::Monthly {
                previous: "Previous".into(), next: "Next".into(),
                previous_label: "Previous month".into(), next_label: "Next month".into(),
                month: String::new(), weekdays: month_days, output: String::new(),
            },
            hx: Default::default(),
        }.render()}.render(),
        item("Time Picker", "xenia_kit::ux::TimePicker", vec![
            TimePicker { value: "03:00".into(), delegated: true, ..TimePicker::default() }.render(),
            TimeReadout{before:"Selected: ".into(),value:"03:00".into(),after:" (24-hour format)".into()}.render(),
        ]),
        item("Disabled States", "xenia_kit::ux::Calendar", vec![Calendar { mode: CalendarMode::Disabled("Monday".into()), hx: Default::default() }.render(),TimePicker{value:"09:00".into(),disabled:true,..TimePicker::default()}.render()]),
    ])
}

pub(super) fn category_lan_ip_calendar() -> Markup {
    AddressCalendarItem{title:"LAN IP octet calendar".into(),description:html!{(Text{kind:TextKind::Code,content:html!{"192.168.123."}}) " Select an available reservation octet. Taken addresses are named and unavailable."},content:IpCalendar {
        prefix: "192.168.123.".into(), range: "100 - 131".into(),
        previous: "Previous".into(), next: "Next".into(),
        previous_label: "Previous address range".into(), next_label: "Next address range".into(),
        grid_label: "LAN reservation addresses".into(),
        readout: "Selected address: 192.168.123.100".into(),
        ..IpCalendar::default()
    }.render()}.render()
}

pub(super) fn category_upstream_resolvers() -> Markup {
    ResolverSpecimen {
        title: "Upstream resolver checkbox set".into(),
        description: "Choose one or more public upstreams. This specimen composes addresses and encrypted-DNS state without changing resolver settings.".into(),
        controls: crate::layout::UpstreamResolvers {
            providers: vec![
                ResolverOption { value: "quad9".into(), label: "Quad9".into(), addresses: "9.9.9.9, 149.112.112.112".into() },
                ResolverOption { value: "cloudflare".into(), label: "Cloudflare".into(), addresses: "1.1.1.1, 1.0.0.1".into() },
                ResolverOption { value: "google".into(), label: "Google".into(), addresses: "8.8.8.8, 8.8.4.4".into() },
            ],
            custom_label: "External addresses (comma-separated)".into(),
            custom_placeholder: "208.67.222.222, 208.67.220.220".into(),
            encrypted_label: "Use encrypted DNS (DoT)".into(),
            readout: "Upstreams: [] - DoT: off".into(),
        },
    }.render()
}
