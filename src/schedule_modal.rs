use maud::{html, Markup, Render};

use crate::fragment::{seat, DataSeat};
use crate::ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSize};

/// A native picker for a minute-resolution systemd OnCalendar schedule.
/// The host serves `library/_schedule-modal.css` and
/// [`crate::style::SCHEDULE_MODAL_SCRIPT`]. Place a `data-schedule-modal-open`
/// control carrying this dialog's id in the same pane as the dialog and target.
/// Saving dispatches `schedule:change`; it does not persist a schedule itself.
#[derive(Clone, Debug)]
pub struct ScheduleModal {
    pub id: DialogId,
    pub title: String,
    /// Initial OnCalendar expression, used when there is no nonempty target value.
    pub value: Option<String>,
    /// Id of the optional input that supplies and receives the calendar value.
    pub target_input: Option<String>,
    pub confirm_label: String,
}

impl ScheduleModal {
    pub fn new(id: DialogId) -> Self {
        Self {
            id,
            title: "Update schedule".into(),
            value: None,
            target_input: None,
            confirm_label: "Save schedule".into(),
        }
    }
}

fn data(name: &str, value: Option<String>) -> DataSeat {
    DataSeat::new(name, value).expect("schedule modal data attribute")
}

impl Render for ScheduleModal {
    fn render(&self) -> Markup {
        let weekdays = [
            ("Mon", "Monday"),
            ("Tue", "Tuesday"),
            ("Wed", "Wednesday"),
            ("Thu", "Thursday"),
            ("Fri", "Friday"),
            ("Sat", "Saturday"),
            ("Sun", "Sunday"),
        ];
        let body = html! {
            div class="ui-schedule-modal__fields" {
                label class="ui-schedule-modal__field" {
                    span class="ui-select-label" { "Frequency" }
                    select class="ui-select" data-schedule-frequency data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true" {
                        option value="hourly" { "Every hour" }
                        option value="daily" { "Every day" }
                        option value="weekly" { "Once a week" }
                        option value="monthly" { "Once a month" }
                    }
                }
                label class="ui-schedule-modal__field" data-schedule-weekday-row hidden {
                    span class="ui-select-label" { "Day of the week" }
                    select class="ui-select" data-schedule-weekday data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true" {
                        @for (day, name) in weekdays {
                            option value=(day) selected[day == "Sun"] { (name) }
                        }
                    }
                }
                label class="ui-schedule-modal__field" data-schedule-monthday-row hidden {
                    span class="ui-select-label" { "Day of the month" }
                    select class="ui-select" data-schedule-monthday data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true" {
                        @for day in 1..=28 {
                            option value=(day) { (day) }
                        }
                    }
                }
                label class="ui-schedule-modal__field" data-schedule-time-row hidden {
                    span class="ui-input-label" { "Time" }
                    input class="ui-input" type="time" value="03:00" data-schedule-time data-bwignore data-1p-ignore data-lpignore="true" data-protonpass-ignore="true";
                }
                p class="ui-schedule-modal__summary" data-schedule-summary aria-live="polite" {}
            }
        };
        let mut actions = ActionRow::new(
            Button {
                tone: Some(ButtonTone::Secondary),
                ..Button::dismiss("Cancel")
            },
            Button {
                button_type: true,
                ..Button::new(&self.confirm_label)
            },
        );
        actions
            .seats
            .confirm
            .push(data("data-schedule-modal-confirm", None));
        let dialog = Dialog::new(self.id.clone(), &self.title, DialogSize::Small, body)
            .with_action_row(actions);
        let mut seats = vec![data("data-schedule-modal", None)];
        if let Some(value) = &self.value {
            seats.push(data("data-value", Some(value.clone())));
        }
        if let Some(target) = &self.target_input {
            seats.push(data("data-target", Some(target.clone())));
        }
        seat(dialog.render(), &seats)
    }
}
