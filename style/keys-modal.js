(() => {
  'use strict';
  if ('CrownKeysModal' in window) return;
  const rootSelector = '[data-keys-modal-root]';
  const formSelector = 'form[data-keys-modal-form]';

  function syncForm(form) {
    if (!(form instanceof HTMLFormElement)) return false;
    const primary = form.querySelector('[data-keys-secret-primary]');
    const verify = form.querySelector('[data-keys-secret-verify]');
    const feedback = form.querySelector('[data-keys-match]');
    const submit = form.querySelector('[data-keys-submit]');
    const valid = !!primary && !!verify && primary.value !== '' && primary.value === verify.value;
    if (submit) submit.disabled = !valid;
    if (feedback) {
      feedback.textContent = !verify?.value ? '' : valid ? 'Values match' : 'Values do not match';
      if (feedback.textContent) feedback.dataset.state = valid ? 'match' : 'mismatch';
      else delete feedback.dataset.state;
    }
    return valid;
  }
  function clear(root) {
    root.querySelectorAll('input[type="password"], [data-keys-clear-on-reset]').forEach(input => { input.value = ''; });
    root.querySelectorAll(formSelector).forEach(syncForm);
  }
  function reset(root) {
    if (!(root instanceof Element)) return;
    clear(root);
    window.CrownDrilldown?.reset(root);
  }
  window.CrownKeysModal = { reset, syncForm };
  // Native close events are queued; clear before a programmatic close returns.
  const closeDialog = HTMLDialogElement.prototype.close;
  HTMLDialogElement.prototype.close = function (...args) {
    if (this instanceof HTMLDialogElement) this.querySelectorAll(rootSelector).forEach(reset);
    return closeDialog.apply(this, args);
  };

  document.addEventListener('input', event => {
    if (!(event.target instanceof Element)) return;
    const form = event.target.closest(formSelector);
    if (form) syncForm(form);
  });
  // Capture before the drilldown controller changes its view.
  document.addEventListener('click', event => {
    if (!(event.target instanceof Element)) return;
    const back = event.target.closest('[data-ui-drilldown-back]');
    const root = back?.closest(rootSelector);
    if (root) {
      const current = back.closest('section[data-ui-drilldown-view]');
      const id = current?.dataset.uiDrilldownView;
      const opener = Array.from(root.querySelectorAll('[data-ui-drilldown-open]')).find(button => button.dataset.uiDrilldownOpen === id);
      reset(root);
      event.preventDefault();
      opener?.focus();
    }
    const dismiss = event.target.closest('[data-modal-dismiss]');
    dismiss?.closest('dialog')?.querySelectorAll(rootSelector).forEach(reset);
  }, true);
  document.addEventListener('cancel', event => {
    if (event.target instanceof HTMLDialogElement) event.target.querySelectorAll(rootSelector).forEach(reset);
  }, true);
  document.addEventListener('close', event => {
    if (!(event.target instanceof HTMLDialogElement)) return;
    event.target.querySelectorAll(rootSelector).forEach(reset);
  }, true);
  document.addEventListener('submit', event => {
    const form = event.target;
    if (!(form instanceof HTMLFormElement)) return;
    if (form.matches(formSelector)) {
      if (!syncForm(form)) { event.preventDefault(); event.stopImmediatePropagation(); return; }
      if (form.closest('[data-keys-specimen]')) { event.preventDefault(); reset(form.closest(rootSelector)); }
    } else if (form.matches('.ui-keys-danger-zone form[data-confirm]') && !form.hasAttribute('hx-post') && !form.hasAttribute('hx-get')) {
      if (!window.confirm(form.dataset.confirm)) event.preventDefault();
      else if (form.closest('[data-keys-specimen]')) event.preventDefault();
    }
  }, true);
  // Native FormData and HTMX's configRequest fire synchronously after the browser
  // or HTMX has collected the request and before it is sent. Clearing earlier
  // would erase the submitted values. The kit never reads or logs the payload.
  document.addEventListener('formdata', event => {
    if (event.target instanceof HTMLFormElement && event.target.matches(formSelector)) clear(event.target.closest(rootSelector));
  }, true);
  document.addEventListener('htmx:configRequest', event => {
    const form = event.target.closest?.(formSelector);
    if (form) clear(form.closest(rootSelector));
  });
  const resetAll = () => document.querySelectorAll(rootSelector).forEach(reset);
  document.addEventListener('admin-mode:exit', resetAll);
  document.addEventListener('admin:exit', resetAll);
  // Hosts may flip the existing admin-mode attribute without dispatching an event.
  new MutationObserver(records => {
    if (records.some(record => record.target.getAttribute('data-admin-mode') === 'false')) resetAll();
  }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-admin-mode'], subtree: true });
})();
