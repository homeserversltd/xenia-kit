(() => {
  if ('CrownTestDrilldown' in window) return;
  window.CrownTestDrilldown = true;

  const rootSelector = '[data-test-drilldown]';
  const viewSelector = 'section[data-test-drilldown-view]';
  const backSelector = 'button[data-test-drilldown-back]';
  const openSelector = 'button[data-test-drilldown-open]';
  const paths = new WeakMap();

  function show(from, to, focus) {
    from.hidden = true;
    to.hidden = false;
    focus?.focus();
  }

  document.addEventListener('click', event => {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest(`${openSelector}, ${backSelector}`);
    const root = button?.closest(rootSelector);
    const current = button?.closest(viewSelector);
    if (!root || current?.parentElement !== root || current.hidden) return;

    const path = paths.get(root) ?? [];
    if (button.matches(backSelector)) {
      const parent = path.pop();
      if (parent) show(current, parent.view, parent.opener);
      return;
    }

    const next = Array.from(root.children).find(view =>
      view.matches(viewSelector) && view.dataset.testDrilldownView === button.dataset.testDrilldownOpen
    );
    const nextBack = next?.querySelector(backSelector);
    if (!next?.hidden || !nextBack) return;
    path.push({view: current, opener: button});
    paths.set(root, path);
    show(current, next, nextBack);
  });

  document.addEventListener('submit', event => {
    const form = event.target;
    if (!(form instanceof HTMLFormElement) || !form.matches(`${rootSelector} form[data-test-drilldown-form]`)) return;
    event.preventDefault();
    const provider = form.querySelector('select[data-test-drilldown-provider]');
    const profile = form.querySelector('input[data-test-drilldown-profile]');
    const preview = form.querySelector('output[data-test-drilldown-preview]');
    if (!provider || !profile || !preview) return;
    const name = profile.value.trim();
    preview.textContent = name ? `${provider.value} — ${name}` : provider.value;
  });

  const recordingRoot = '[data-test-recording-detail]';
  const recordingSelect = 'select[data-test-recording-select]';
  const recordingDialog = 'dialog#test-threshold-confirm';
  const committedLevels = new WeakMap();

  function describeLevel(root, level) {
    const description = root.querySelector('#test-recording-consequence');
    description.textContent = description.dataset[`level${level}`];
  }

  function levelName(option) {
    return option.text.split(' (')[0];
  }

  function commitLevel(root, select) {
    const option = select.selectedOptions[0];
    const high = Number(option.value) >= 4;
    const bubble = root.querySelector('details[data-test-recording-bubble]');
    const name = levelName(option);
    committedLevels.set(select, option.value);
    describeLevel(root, option.value);
    bubble.querySelector('.ui-collapsible__line').textContent = high ? `${name} — high disk writes` : option.text;
    if (high) bubble.open = true;
    root.querySelector('[data-test-recording-status]').textContent =
      `Saved (specimen). New activity is now recorded at ${name} detail.`;
  }

  document.addEventListener('change', event => {
    const select = event.target;
    if (!(select instanceof HTMLSelectElement) || !select.matches(recordingSelect)) return;
    const root = select.closest(recordingRoot);
    const dialog = root?.querySelector(recordingDialog);
    if (!dialog || dialog.open || !select.selectedOptions.length) return;
    if (Number(select.value) < 4) {
      commitLevel(root, select);
      return;
    }
    describeLevel(root, select.value);
    dialog.querySelector('#test-threshold-confirm-title').textContent =
      `Turn on ${levelName(select.selectedOptions[0])} recording?`;
    select.focus({preventScroll: true});
    dialog.showModal();
  });

  document.addEventListener('click', event => {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest('button[data-test-recording-confirm], button[data-modal-dismiss]');
    const dialog = button?.closest(recordingDialog);
    const root = dialog?.closest(recordingRoot);
    if (!root || !dialog.open) return;
    if (button.hasAttribute('data-test-recording-confirm')) {
      commitLevel(root, root.querySelector(recordingSelect));
    }
    dialog.close();
  });

  document.addEventListener('close', event => {
    const dialog = event.target;
    if (!(dialog instanceof HTMLDialogElement) || !dialog.matches(recordingDialog) || dialog.open) return;
    const root = dialog.closest(recordingRoot);
    const select = root?.querySelector(recordingSelect);
    if (!select) return;
    // A confirm updates the committed level before closing; every other close rolls back.
    select.value = committedLevels.get(select) ?? select.querySelector('option[selected]').value;
    describeLevel(root, select.value);
  }, true);
})();
