/* Shared, CSP-safe fill synchronization for ux::Slider and composite::RangeField. */
(function () {
  'use strict';
  if ('CrownSlider' in window) return;

  const selector = 'input[data-ui-slider]';

  function sync(input) {
    if (!(input instanceof Element) || !input.matches(selector)) return;
    const min = input.min !== '' ? Number(input.min) : 0;
    const max = input.max !== '' ? Number(input.max) : 100;
    const value = Number(input.value);
    const pct = (!Number.isFinite(min) || !Number.isFinite(max) || !Number.isFinite(value) || max <= min)
      ? 0
      : Math.min(100, Math.max(0, ((value - min) / (max - min)) * 100));
    const host = input.closest('.ui-slider__container') || input.parentElement;
    const fill = host ? host.querySelector('[data-slider-fill]') : null;
    if (fill) fill.style.width = Number(pct.toFixed(4)) + '%';
  }

  function syncAll(root) {
    const scope = (root instanceof Element || root instanceof Document) ? root : document;
    if (scope instanceof Element && scope.matches(selector)) sync(scope);
    scope.querySelectorAll(selector).forEach(sync);
  }

  function onUpdate(event) {
    if (event.target instanceof Element && event.target.matches(selector)) {
      sync(event.target);
    }
  }

  window.CrownSlider = { sync, syncAll };

  document.addEventListener('input', onUpdate);
  document.addEventListener('change', onUpdate);

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => syncAll(document), { once: true });
  } else {
    syncAll(document);
  }
}());
