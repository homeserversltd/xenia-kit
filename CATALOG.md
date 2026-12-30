# Test tab component catalog

> Use typed `xenia-kit` builders for every widget.
> Do not write raw HTML, CSS, or JavaScript.
> Prefer `explain_*!` macros for literal UI copy.
> Read this catalog before opening `src/*.rs`.

The imports expand each short path to its public `xenia_kit::*` path. Use them with each function-body example.

```rust
use xenia_kit::{composite as c, layout as l, listing as f, motion as m, review as r, ux as u};
use xenia_kit::{Render, Markup, explain_card};
```

## How it works

**Guide**
```rust
let _ =
    c::Guide {lines: vec![c::GuideLine {text: "Choose a room.".into(), ..Default::default()}], ..Default::default()};
```

## Tiles & lists

**Portal tile**
```rust
let _ =
    l::PortalCard {name:"Files".into(), description:"Browse".into(), image:"/files.svg".into(), state:l::PortalState::Up, visible:true, show_name:true, link:None, chrome:Markup::default(), controls:Markup::default(), seats:Default::default()};
```

**Secret tiles**
```rust
let _ =
    c::SecretTiles {tiles:vec![c::SecretTile {label:"Token".into(), ..Default::default()}], ..Default::default()};
```

**Listing row**
```rust
let _ =
    f::ListingRows {label:"Files".into(), ..Default::default()};
```

**Path line**
```rust
let _ =
    f::PathLine {label:"Location".into(), ..Default::default()};
```

**Setting rows (Connected, Unset, Error, Saving, Secrets)**
```rust
let _ =
    c::SettingRows {rows:vec![c::SettingRow {label:"Service".into(), ..Default::default()}], ..Default::default()};
```

## Buttons & switches

**Button**
```rust
let _ =
    u::Button {text:"Save".into(), ..Default::default()};
```

**On/off switch**
```rust
let _ =
    u::Toggle {checked:true, ..Default::default()};
```

**Icon button**
```rust
let _ =
    u::IconButton {icon:u::Icon::Text("×"), size:u::Size::Small, shape:u::Shape::Circle, label:"Remove".into(), disabled:false, ghost:true, danger:false, hx:Default::default(), seats:vec![]};
```

**Link button**
```rust
let _ =
    u::LinkButton {href:"/help".into(), text:"Help".into(), ..Default::default()};
```

**Key hints**
```rust
let _ =
    r::KeyHints {label:"Shortcuts".into(), ..Default::default()};
```

## Messages

**Indicator chips**
```rust
let _ =
    u::IndicatorChip {state:Some(u::IndicatorState::Ok), aria_label:"Ready".into(), ..Default::default()};
```

**Toast (specimen)**
```rust
let _ =
    l::ToastSpawn {label:"Try".into(), message:"Saved".into(), kind:l::ToastSpawnKind::Success};
```

**Toast (guest request; attach to `xenia_kit::Fragment::with_toast`)**
```rust
let _ =
    u::Toast::new(u::ToastKind::Success,"Saved");
```

**Loading spinner**
```rust
let _ =
    u::LoadingSpinner {size:u::Size::Small, label:Some("Loading".into()), inline:true, hidden:false, hx:Default::default(), seats:vec![]};
```

**Notification tile**
```rust
let _ =
    c::NotificationTiles {tiles:vec![c::NotificationTile {..Default::default()}], ..Default::default()};
```

**Result line**
```rust
let _ =
    r::ResultLine {words:"Saved 2 files".into(), ..Default::default()};
```

**Inline review**
```rust
let _ =
    r::InlineReview {question:"Delete this file?".into(), confirm:"Delete".into(), cancel:"Keep".into(), ..Default::default()};
```

**Headless disconnect**
```rust
let _ =
    c::HeadlessDisconnect {message:"Connection lost.".into(), action_label:"Reconnect".into(), ..Default::default()};
```

**Danger callout**
```rust
let _ =
    c::DangerCallout {title:"Erase disk".into(), body:"This deletes all files.".into(), ..Default::default()};
```

**Scale strip**
```rust
let _ =
    c::ScaleStrip {label:"Capacity".into(), first:0, last:100, ..Default::default()};
```

**Explain cards**
```rust
let _ =
    c::ExplainCards {name:"backup".into(), cards:vec![explain_card!("time", "Backup time", "Choose when the daily copy starts.", Does, "The copy runs on this device.")]};
```

## Details

**Threshold-confirmed setting (pair with `u::Dialog` and `u::Select`)**
```rust
let _ =
    c::CollapsibleBubble {title:"Recording detail".into(), ..Default::default()};
```

**Detail sheet**
```rust
let _ =
    c::DetailSheet {name:"Backup disk".into(), ..Default::default()};
```

**Step strip**
```rust
let _ =
    c::StepStrip {items:vec![c::StepItem {id:"pick", number:1, label:"Choose".into(), state:c::StepState::Active}], ..Default::default()};
```

**Drive chiplet**
```rust
let _ =
    c::DriveChiplet {title:"Backup drive".into(), ..Default::default()};
```

**Drill-down**
```rust
let _ =
    c::DrillDown {rows_label:"Settings".into(), rows:vec![c::DrillDownRow {label:"Network".into(), ..Default::default()}], ..Default::default()};
```

## Dialogs & modals

**Unified drive modal; Step modal; Nominal backup drive modal; Tabbed manage dialog; Settings Dialog (mixed fields + optional secret); Dialog sizes & stacked confirmation; Services Status modal**
```rust
let _ =
    u::Dialog::new(u::DialogId::new("details").unwrap(), "Details", u::DialogSize::Medium, Markup::default());
```

**Your Keys**
```rust
let _ =
    xenia_kit::YourKeysModal::new(u::DialogId::new("keys").unwrap(), xenia_kit::YourKeysBody {..Default::default()});
```

**Folder picker modal**
```rust
let _ =
    xenia_kit::FolderPicker::new(u::DialogId::new("folder").unwrap(), "Destination", "dest", "/data");
```

**Schedule modal**
```rust
let _ =
    xenia_kit::ScheduleModal::new(u::DialogId::new("schedule").unwrap());
```

**Action row**
```rust
let _ =
    u::ActionRow::new(u::Button::dismiss("Cancel"), u::Button::new("Save"));
```

## Motion

**Small movements (Fade in / out, Slide up / down, Scale presence, Color crossfade, Height collapse / expand)**
```rust
let _ =
    m::MotionAtomSpecimen {title:"Fade".into(), atom:m::MotionAtom::Fade, jewel_label:"Fade".into(), play_label:"Play".into()};
```

**Controls in motion (Button hover / press, Card lift on hover, Toggle slider travel, Modal fade + scale, Toast enter / exit, Progress stripe, Spinner / indicator)**
```rust
let _ =
    m::MotionDetailStage::Button {label:"Save".into()};
```

**Stages of a movement**
```rust
let _ =
    m::MotionLifecycleStage {phase:m::MotionPhase::Rest, jewel_label:"Ready".into(), play_label:"Play".into()};
```

**Reduced motion**
```rust
let _ =
    m::ReducedMotionGroup {normal_title:"Default".into(), normal_stage:Markup::default(), normal_play_label:"Play".into(), reduced_title:"Reduced".into(), reduced_stage:Markup::default(), reduced_play_label:"Play".into()};
```

## Spare pieces

**Tabs**
```rust
let _ =
    u::Tabs {tabs:vec![u::Tab {label:"Home".into(), ..Default::default()}], ..Default::default()};
```

**Inputs (Text Input, Input with Error, Password Input, Required Field, Disabled Input, Display Variant, Input Sizes; Password manager ignored by default / opt-in)**
```rust
let _ =
    u::Input {label:Some("Name".into()), ..Default::default()};
```

**Textarea**
```rust
let _ =
    u::Textarea {label:Some("Notes".into()), ..Default::default()};
```

**Cards (Default Card, Card with Header / Footer, Clickable Card, Active Card, Error Card)**
```rust
let _ =
    u::Card {body:u::CardBody::Paragraph("Ready".into()), ..Default::default()};
```

**Bubble cards**
```rust
let _ =
    c::BubbleCard {title:"Archive".into(), ..Default::default()};
```

**Pane frames**
```rust
let _ =
    c::PaneFrame {title:Some("Settings".into()), ..Default::default()};
```

**Badges (Badge Variants, Badge Sizes, Badge Usage Examples)**
```rust
let _ =
    u::Badge {text:"Ready".into(), ..Default::default()};
```

**Checkboxes (Basic Checkboxes, Checkbox Sizes, Disabled Checkboxes)**
```rust
let _ =
    u::Checkbox {checked:true, ..Default::default()};
```

**Stats Tab Style (Grouped)**
```rust
let _ =
    xenia_kit::specimen::DeviceChoices {device:"Disk".into(), choices:vec![xenia_kit::specimen::DriveChoice {label:"Read".into(), checked:true}]};
```

**Utilities / Plus Button**
```rust
let _ =
    u::PlusButton {size:Some(u::Size::Small), ..Default::default()};
```

**Editable Field**
```rust
let _ =
    u::EditableField {value:"Rename me".into(), ..Default::default()};
```

**Status Dot**
```rust
let _ =
    l::StatusDot::Up;
```

**Visibility System**
```rust
let _ =
    u::VisibilityToggle {..Default::default()};
```

**LAN IP Calendar**
```rust
let _ =
    u::IpCalendar {prefix:"192.168.1.".into(), ..Default::default()};
```

**Upstream Resolvers**
```rust
let _ =
    l::UpstreamResolvers {providers:vec![], custom_label:"Custom".into(), custom_placeholder:"Address".into(), encrypted_label:"Encrypted DNS".into(), readout:String::new()};
```

**Calendar & Time**
```rust
let _ =
    u::Calendar {mode:u::CalendarMode::Disabled("Monday".into()), hx:Default::default()};
```

**Time Picker**
```rust
let _ =
    u::TimePicker {value:"09:00".into(), ..Default::default()};
```

**Row Info Tile**
```rust
let _ =
    u::RowInfoTile {kind:u::RowKind::Clickable {text:"Open".into(), hint:"Details".into()}, hx:Default::default()};
```

**Dropdowns**
```rust
let _ =
    u::Select {label:"Device".into(), options:vec!["Disk".into()], ..Default::default()};
```

**Usage Notes**
```rust
let _ =
    xenia_kit::present::List {ordered:false, entries:vec![]};
```

**Slider (Basic Slider, Slider with Labels / Step, Disabled Slider, DHCP Reservation Example, Range slider)**
```rust
let _ =
    u::Slider {min:0, max:100, value:50, ..Default::default()};
```

**Field Help (Collapsed help on Select, Expanded help disclosure, Collapsed help with always-visible warning)**
```rust
let _ =
    c::FieldWithHelp {..Default::default()};
```

**Range field (also Range field with help and hint)**
```rust
let _ =
    c::RangeField {label:"Volume".into(), ..Default::default()};
```

**Text Box (Log Variant, Code Variant, Terminal Variant, With Placeholder)**
```rust
let _ =
    u::TextBox {title:Some("Logs".into()), ..Default::default()};
```

**Editable text box**
```rust
let _ =
    u::EditableTextBox {title:Some("Notes".into()), ..Default::default()};
```

**Upload Components**
```rust
let _ =
    u::FileInput {label:"Choose files".into(), multiple:true, ..Default::default()};
```

**Progress Bar**
```rust
let _ =
    u::ProgressBar {kind:u::ProgressKind::Medium, label:"Copy".into(), right:None, aria_label:"Copy progress".into(), value:Some(50), fill_text:None, styled_labels:false, default_fill:true, hx:Default::default(), seats:vec![]};
```

**Skeleton & Slot**
```rust
let _ =
    u::Skeleton::new("sample", "1").unwrap().with_children(vec![u::SkeletonChild::Line(u::SkeletonLine::Medium)]);
```

**Table (Service Table, ruled list and scrollable grid)**
```rust
let _ =
    u::Table {headers:vec!["Service".into()], ruled:true, ..Default::default()};
```

**Collapsible**
```rust
let _ =
    u::Collapsible {..Default::default()};
```

**Stat Tiles (System readings, States, Raised readings, Readings in a row, Toggleable tiles, Semantic tiles)**
```rust
let _ =
    c::StatTiles {label:"System".into(), tiles:vec![c::StatTile {reading:"18%".into(), ..Default::default()}], ..Default::default()};
```

**Headerless reading**
```rust
let _ =
    c::StatTile {reading:"Connected".into(), ..Default::default()};
```

**Status Tiles**
```rust
let _ =
    c::StatusTiles {tiles:vec![c::StatusTile {title:"Network".into(), ..Default::default()}], ..Default::default()};
```

**Device Tiles**
```rust
let _ =
    c::DeviceTiles {tiles:vec![c::DeviceTile::new("Disk", "1")], ..Default::default()};
```

**Utility Rows**
```rust
let _ =
    c::UtilityRows {rows:vec![c::UtilityRow {label:"Wi-Fi".into(), ..Default::default()}], ..Default::default()};
```

**Sub-tabs (In-place sub-views, Shared control)**
```rust
let _ =
    c::SubTabs {scope:"sample".into(), label:"Views".into(), depth:1, ..Default::default()};
```

**Segmented Choices (Two, Three, Four)**
```rust
let _ =
    c::Segmented {options:vec![c::SegmentedOption {word:"Near".into(), ..Default::default()}], ..Default::default()};
```

**Choice (Sample update schedule, Upstream resolver)**
```rust
let _ =
    c::Choice {label:"Schedule".into(), ..Default::default()};
```

**Switches (On, Off, Disabled)**
```rust
let _ =
    c::Switch {label:"Wi-Fi".into(), checked:true, ..Default::default()};
```

**Empty States (With a next step, With an action, Nothing waiting)**
```rust
let _ =
    c::EmptyState {title:"No files".into(), ..Default::default()};
```

**Update Cards (Waiting, No diff, Kept Mine, File list)**
```rust
let _ =
    c::UpdateCards {label:"Updates".into(), ..Default::default()};
```

**Recent run outcomes**
```rust
let _ =
    c::UpdateOutcomeStrip {label:"Runs".into(), ..Default::default()};
```

**Update history & activity**
```rust
let _ =
    c::UpdateHistoryList {items:vec![c::UpdateRunItem {time:"09:42".into(), ..Default::default()}.render()], ..Default::default()};
```

**Module bubbles & Safe mode breaker**
```rust
let _ =
    c::UpdateSafeBreaker {bubbles:vec![c::UpdateModuleBubble {title:"Updates".into(), ..Default::default()}], ..Default::default()};
```

**Safe mode vs Developer mode**
```rust
let _ =
    c::UpdateModeDelta {manual_url:Some("/help".into()), ..Default::default()};
```

**Usage Bars**
```rust
let _ =
    c::UsageBars {label:"Memory".into(), ..Default::default()};
```

**Block Gauge (Graphics card · 15 blocks / 11-block BRAIN preview, 8-block card)**
```rust
let _ =
    c::BlockGauge {name:"Memory".into(), ..Default::default()};
```

**Role marks**
```rust
let _ =
    c::RoleMark::new(c::ScaleTone::Accent,"Primary");
```

**Line Chart (Power · 60s, Waiting for samples)**
```rust
let _ =
    c::LineChart {label:"Power".into(), ..Default::default()};
```

## Health Status

**Health Status**
```rust
let _ =
    xenia_kit::status::HealthBoard {check_label:"Check again".into(), idle_caption:"Not checked yet".into()};
```
