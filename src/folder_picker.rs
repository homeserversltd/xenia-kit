use maud::{html, Markup, Render};

use crate::fragment::{seat, DataSeat};
use crate::ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSize};

/// A path field and native folder chooser. The host serves the shared folder
/// picker stylesheet and `crate::style::FOLDER_PICKER_SCRIPT`; the fragment
/// itself contains no script. Choosing a new subfolder name selects a path,
/// but does not create a directory.
#[derive(Clone, Debug)]
pub struct FolderPicker {
    pub id: DialogId,
    pub title: String,
    pub label: String,
    pub input_name: String,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    /// Absolute POSIX path bounding navigation in the picker, not server authorization.
    pub root: String,
    /// Same-origin GET endpoint receiving `?path=...`. It returns `folders`
    /// (or `payload.folders` / `payload.destinations`) as an array of child
    /// names or paths, and must enforce its own access and path rules.
    pub list_url: Option<String>,
    /// Inline JSON mapping absolute paths to children. Takes precedence over `list_url`.
    pub sample_tree: Option<String>,
    pub allow_new_folder: bool,
    pub button_label: String,
}

impl FolderPicker {
    pub fn new(
        id: DialogId,
        label: impl Into<String>,
        input_name: impl Into<String>,
        root: impl Into<String>,
    ) -> Self {
        Self {
            id,
            title: "Choose a folder".into(),
            label: label.into(),
            input_name: input_name.into(),
            value: None,
            placeholder: None,
            root: root.into(),
            list_url: None,
            sample_tree: None,
            allow_new_folder: false,
            button_label: "Choose folder…".into(),
        }
    }
}

fn data(name: &str, value: Option<String>) -> DataSeat {
    DataSeat::new(name, value).expect("folder picker data attribute")
}

impl Render for FolderPicker {
    fn render(&self) -> Markup {
        let id = self.id.as_str();
        let input_id = format!("{id}-input");
        let status_id = format!("{id}-status");
        let field = html! {
            div class="ui-folder-picker-field" {
                label class="ui-input-label" for=(&input_id) { (&self.label) }
                input class="ui-input" type="text" name=(&self.input_name) id=(&input_id)
                    data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
                    value=[self.value.as_deref()] placeholder=[self.placeholder.as_deref()];
                button class="ui-button ui-button--secondary" type="button"
                    data-folder-picker-open=(id) aria-haspopup="dialog" aria-controls=(id) {
                    (&self.button_label)
                }
            }
        };
        let body = html! {
            nav class="ui-folder-picker__crumbs" aria-label="Folder path" {}
            p class="ui-folder-picker__status" id=(&status_id) role="status" hidden {}
            ul class="ui-folder-picker__list" role="list" aria-label="Subfolders" {}
            @if self.allow_new_folder {
                label class="ui-folder-picker__new" {
                    span class="ui-input-label" { "New subfolder name (optional)" }
                    input class="ui-input" type="text" data-folder-picker-new
                        data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true"
                        autocomplete="off" aria-describedby=(&status_id);
                }
            }
        };
        let mut actions = ActionRow::new(
            Button {
                tone: Some(ButtonTone::Secondary),
                ..Button::dismiss("Cancel")
            },
            Button {
                button_type: true,
                disabled: true,
                ..Button::new("Use this folder")
            },
        );
        actions
            .seats
            .confirm
            .push(data("data-folder-picker-confirm", None));

        let mut dialog = Dialog::new(self.id.clone(), &self.title, DialogSize::Medium, body);
        dialog.actions = Some(html! {
            p class="ui-folder-picker__selected" aria-live="polite" aria-atomic="true" {
                "Selected: " span data-folder-picker-selected {}
            }
            (actions)
        });
        let mut seats = vec![
            data("data-folder-picker", None),
            data("data-root", Some(self.root.clone())),
            data("data-target", Some(input_id)),
            data("data-allow-new-folder", Some(self.allow_new_folder.to_string())),
        ];
        if let Some(url) = &self.list_url {
            seats.push(data("data-list-url", Some(url.clone())));
        }
        if let Some(tree) = &self.sample_tree {
            seats.push(data("data-sample-tree", Some(tree.clone())));
        }
        html! { (field) (seat(dialog.render(), &seats)) }
    }
}
