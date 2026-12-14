(() => {
  if ('CrownModalDismiss' in window) return;

  const modalSelector = [
    'dialog', '.modal-backdrop', '.ui-modal-backdrop', '.ux-modal-backdrop',
    '.modal-overlay', '.portal-modal-overlay', '.backup-overlay', '.manager-modal-backdrop',
  ].join(', ');
  const valueSelector = 'input, textarea';
  const controlSelector = `${valueSelector}, [contenteditable]`;
  const nonTextTypes = new Set([
    'button', 'submit', 'reset', 'checkbox', 'radio', 'hidden', 'image', 'file', 'range', 'color',
  ]);
  const baselines = new WeakMap();
  const lifecycle = new WeakMap();
  const present = value => value !== null;
  const dialogSignals = {open: present};
  const overlaySignals = {
    hidden: present,
    'aria-hidden': value => value === 'true',
    class: value => /(?:^|[\t\n\f\r ])open(?:$|[\t\n\f\r ])/.test(value ?? ''),
  };

  function isTextControl(control) {
    if (!(control instanceof Element)) return false;
    if (control.matches('input')) return !nonTextTypes.has(control.type.toLowerCase());
    return control.matches('textarea, [contenteditable]:not([contenteditable="false" i])');
  }

  function textOf(control) {
    return control.matches(valueSelector) ? control.value : control.textContent;
  }

  function reset(modal) {
    lifecycle.get(modal)?.observer.disconnect();
    lifecycle.delete(modal);
    baselines.delete(modal);
  }

  function watchLifecycle(modal, signals) {
    function onRecords(records) {
      // Compare every old state, so even a close and reopen in one turn retires the baseline.
      if (records.some(({attributeName, oldValue}) => {
        const state = signals[attributeName];
        return state(oldValue) !== state(modal.getAttribute(attributeName));
      })) reset(modal);
    }

    const observer = new MutationObserver(onRecords);
    observer.observe(modal, {attributeFilter: Object.keys(signals), attributeOldValue: true});
    lifecycle.set(modal, {observer, onRecords});
  }

  function currentBaselines(modal) {
    // showModal() can focus a field before the mutation observer callback runs.
    const watch = lifecycle.get(modal);
    if (watch) watch.onRecords(watch.observer.takeRecords());
    return baselines.get(modal);
  }

  function track(event) {
    if (!(event.target instanceof Element)) return;
    const control = event.target.closest(controlSelector);
    if (!isTextControl(control)) return;
    const modal = event.target.closest(modalSelector);
    if (!modal?.contains(control)) return;

    let values = currentBaselines(modal);
    if (!values) {
      const native = modal.matches('dialog');
      const open = native ? modal.open : !modal.hidden &&
        modal.getAttribute('aria-hidden') !== 'true' && window.getComputedStyle(modal).display !== 'none';
      if (!open) return;
      values = new Map();
      baselines.set(modal, values);
      watchLifecycle(modal, native ? dialogSignals : overlaySignals);
    }
    if (values.has(control)) return;
    const baseline = event.type === 'focusin' ? textOf(control)
      : control.matches(valueSelector) ? (control.defaultValue ?? '') : '';
    values.set(control, baseline);
  }

  function hasTypedText(modal) {
    if (!modal) return false;
    const values = currentBaselines(modal);
    if (!values) return false;
    for (const [control, baseline] of values) {
      if (modal.contains(control) && textOf(control) !== baseline) return true;
    }
    return false;
  }

  function hasNativeSubmitter(form) {
    // form.elements omits input[type=image], so inspect associated controls in the same tree.
    return Array.from(form.getRootNode().querySelectorAll('button, input')).some(control =>
      control.form === form && (
        (control instanceof HTMLButtonElement && control.type === 'submit') ||
        (control instanceof HTMLInputElement && (control.type === 'submit' || control.type === 'image'))
      ));
  }

  document.addEventListener('focusin', track, true);
  document.addEventListener('input', track, true);
  document.addEventListener('keydown', event => {
    if (event.key !== 'Enter' || event.defaultPrevented || event.repeat || event.isComposing ||
        event.keyCode === 229 || event.shiftKey || event.ctrlKey || event.altKey || event.metaKey) return;
    const target = event.target;
    if (!(target instanceof Element) || !target.matches('input') || !isTextControl(target)) return;
    const modal = target.closest('dialog.crown-dialog[open]');
    if (!modal) return;
    if (target.value.trim() === '') {
      event.preventDefault();
      return;
    }
    if (target.form && hasNativeSubmitter(target.form)) return;

    const visibleConfirm = selector => Array.from(modal.querySelectorAll(selector)).find(btn =>
      !btn.hidden && btn.offsetParent !== null && window.getComputedStyle(btn).visibility === 'visible' &&
      !btn.matches(':disabled') && !btn.hasAttribute('data-modal-dismiss'));
    const button = visibleConfirm('button[data-modal-confirm]') ||
      visibleConfirm('.crown-dialog__actions button.ui-button--primary:not([data-modal-dismiss])');
    event.preventDefault();
    if (button) button.click();
  });
  document.addEventListener('close', event => {
    // A queued native close may arrive after the same dialog has reopened.
    const dialog = event.target;
    if (dialog instanceof HTMLDialogElement && !dialog.open) reset(dialog);
  }, true);
  window.CrownModalDismiss = {hasTypedText, reset, isTextControl};
})();
