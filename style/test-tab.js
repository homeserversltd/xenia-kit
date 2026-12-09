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
})();
