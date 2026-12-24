(() => {
  if ('CrownScheduleModal' in window) return;

  const defaults = {preset: 'hourly', time: '03:00', weekday: 'Sun', monthday: '1'};
  const weekdays = {
    Mon: 'Monday', Tue: 'Tuesday', Wed: 'Wednesday', Thu: 'Thursday',
    Fri: 'Friday', Sat: 'Saturday', Sun: 'Sunday',
  };
  const timeValue = /^(?:[01]\d|2[0-3]):[0-5]\d$/;
  const monthdayValue = /^(?:0?[1-9]|1\d|2[0-8])$/;

  function readCalendar(calendar) {
    if (typeof calendar !== 'string') return null;
    const expression = calendar.trim();
    if (expression === 'hourly') return {...defaults};
    if (['daily', 'weekly', 'monthly'].includes(expression)) {
      // systemd's named aliases mean midnight (Monday for weekly).
      return {...defaults, preset: expression, time: '00:00', weekday: expression === 'weekly' ? 'Mon' : defaults.weekday};
    }
    const match = /^(?:(Mon|Tue|Wed|Thu|Fri|Sat|Sun)\s+)?\*-\*-(\*|\d{1,2})\s+(\d{2}:\d{2})(?::[0-5]\d)?$/.exec(expression);
    if (!match) return null;
    const [, weekday, day, time] = match;
    if (!timeValue.test(time)) return null;
    if (day === '*') {
      return {...defaults, preset: weekday ? 'weekly' : 'daily', time, weekday: weekday ?? defaults.weekday};
    }
    if (weekday || !monthdayValue.test(day)) return null;
    return {...defaults, preset: 'monthly', time, monthday: String(Number(day))};
  }

  function parse(calendar) {
    return readCalendar(calendar) ?? {...defaults};
  }

  function build({preset, time, weekday, monthday} = defaults) {
    const clock = `${timeValue.test(time) ? time : defaults.time}:00`;
    switch (preset) {
      case 'daily': return `*-*-* ${clock}`;
      case 'weekly': return `${Object.hasOwn(weekdays, weekday) ? weekday : defaults.weekday} *-*-* ${clock}`;
      case 'monthly': return `*-*-${String(monthdayValue.test(monthday) ? monthday : defaults.monthday).padStart(2, '0')} ${clock}`;
      default: return 'hourly';
    }
  }

  function format(calendar) {
    const values = readCalendar(calendar);
    if (!values) return typeof calendar === 'string' ? calendar : '';
    const {preset, time, weekday, monthday} = values;
    switch (preset) {
      case 'daily': return `Every day at ${time}`;
      case 'weekly': return `Every ${weekdays[weekday]} at ${time}`;
      case 'monthly': return `Monthly on day ${monthday} at ${time}`;
      default: return 'Every hour';
    }
  }

  window.CrownScheduleModal = {parse, build, format};

  const modal = 'dialog.crown-dialog[data-schedule-modal]';
  const open = '[data-schedule-modal-open]';
  const confirm = '[data-schedule-modal-confirm]';
  const dismiss = '[data-modal-dismiss]';
  const fields = {
    preset: '[data-schedule-frequency]',
    time: '[data-schedule-time]',
    weekday: '[data-schedule-weekday]',
    monthday: '[data-schedule-monthday]',
  };
  const fieldSelector = Object.values(fields).join(', ');
  const pane = '[data-pane-panel]';

  function controls(dialog) {
    const entries = Object.entries(fields).map(([key, selector]) => [key, dialog.querySelector(selector)]);
    return entries.every(([, input]) => input) ? Object.fromEntries(entries) : null;
  }

  function valuesOf(inputs) {
    return Object.fromEntries(Object.entries(inputs).map(([key, input]) => [key, input.value]));
  }

  function targetInput(dialog) {
    if (!dialog.dataset.target) return null;
    const input = document.getElementById(dialog.dataset.target);
    return input instanceof HTMLInputElement && input.closest(pane) === dialog.closest(pane) ? input : null;
  }

  function canSave({preset, time}) {
    return preset === 'hourly' || timeValue.test(time);
  }

  function refresh(dialog, values) {
    const {preset} = values;
    for (const [field, hidden] of [
      ['weekday', preset !== 'weekly'], ['monthday', preset !== 'monthly'], ['time', preset === 'hourly'],
    ]) {
      dialog.querySelector(`[data-schedule-${field}-row]`)?.toggleAttribute('hidden', hidden);
    }
    const ready = canSave(values);
    const save = dialog.querySelector(confirm);
    if (save) save.disabled = !ready;
    const summary = dialog.querySelector('[data-schedule-summary]');
    const label = ready ? format(build(values)) : 'Choose a time.';
    if (summary) {
      summary.hidden = ready && preset === 'hourly';
      if (summary.textContent !== label) summary.textContent = label;
    }
  }

  document.addEventListener('click', event => {
    const control = event.target instanceof Element && event.target.closest(`${open}, ${confirm}, ${dismiss}`);
    if (!control) return;
    if (control.matches(open)) {
      const dialog = document.getElementById(control.dataset.scheduleModalOpen);
      if (!dialog?.matches(modal) || dialog.open || control.closest(pane) !== dialog.closest(pane)) return;
      const inputs = controls(dialog);
      if (!inputs) return;
      event.preventDefault();
      const values = parse(targetInput(dialog)?.value || dialog.dataset.value);
      for (const [key, input] of Object.entries(inputs)) input.value = values[key];
      refresh(dialog, values);
      dialog.showModal();
      return;
    }

    const dialog = control.closest(modal);
    if (!dialog?.open) return;
    if (control.matches(dismiss)) {
      dialog.close();
      return;
    }
    const inputs = controls(dialog);
    if (!inputs) return;
    const values = valuesOf(inputs);
    if (!canSave(values)) return;
    if (!values.time) values.time = defaults.time;
    const calendar = build(values);
    dialog.dataset.value = calendar;
    const target = targetInput(dialog);
    if (target) {
      target.value = calendar;
      target.dispatchEvent(new Event('input', {bubbles: true}));
      target.dispatchEvent(new Event('change', {bubbles: true}));
    }
    dialog.dispatchEvent(new CustomEvent('schedule:change', {
      bubbles: true, detail: {calendar, ...values, label: format(calendar)},
    }));
    dialog.close();
  });

  function onEdit(event) {
    const field = event.target;
    if (!(field instanceof Element) || !field.matches(fieldSelector)) return;
    const dialog = field.closest(modal);
    if (!dialog?.open) return;
    const inputs = controls(dialog);
    if (inputs) refresh(dialog, valuesOf(inputs));
  }

  document.addEventListener('change', onEdit);
  document.addEventListener('input', onEdit);

  // Editing the time must not implicitly submit a containing form.
  document.addEventListener('keydown', event => {
    const field = event.target;
    if (event.key === 'Enter' && field instanceof HTMLInputElement && field.form &&
        field.matches(fields.time) && field.closest(modal)?.open) event.preventDefault();
  });
})();
