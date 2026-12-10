(() => {
  'use strict';
  if ('CrownDrilldown' in window) return;

  const rootSelector = '[data-ui-drilldown]';
  const viewSelector = 'section[data-ui-drilldown-view]';
  const openSelector = 'button[data-ui-drilldown-open]';
  const backSelector = 'button[data-ui-drilldown-back]';
  const paths = new WeakMap();

  function views(root) {
    return Array.from(root.children).filter(view => view.matches(viewSelector));
  }

  // The first direct view is the overview. Do not reset any nested root.
  function reset(root) {
    if (!(root instanceof Element) || !root.matches(rootSelector)) return;
    paths.delete(root);
    views(root).forEach((view, index) => { view.hidden = index !== 0; });
  }

  function show(from, to, focus) {
    from.hidden = true;
    to.hidden = false;
    focus?.focus();
  }

  window.CrownDrilldown = { reset };

  document.addEventListener('click', event => {
    if (event.defaultPrevented || !(event.target instanceof Element)) return;
    const button = event.target.closest(`${openSelector}, ${backSelector}`);
    const root = button?.closest(rootSelector);
    const current = button?.closest(viewSelector);
    if (!root || current?.parentElement !== root || current.hidden || button.matches(':disabled')) return;
    event.preventDefault();

    if (button.matches(backSelector)) {
      const path = paths.get(root);
      const parent = path?.pop();
      if (!parent) return;
      if (!path.length) paths.delete(root);
      if (parent.view.parentElement !== root || !parent.view.matches(viewSelector)) {
        reset(root);
        return;
      }
      show(current, parent.view, parent.view.contains(parent.opener) ? parent.opener : null);
      return;
    }

    const next = views(root).find(view => view.dataset.uiDrilldownView === button.dataset.uiDrilldownOpen);
    if (!next?.hidden) return;
    const nextBack = Array.from(next.querySelectorAll(backSelector)).find(back =>
      back.closest(rootSelector) === root && back.closest(viewSelector) === next && !back.matches(':disabled')
    );
    if (!nextBack) return;

    const path = paths.get(root) ?? [];
    path.push({ view: current, opener: button });
    paths.set(root, path);
    show(current, next, nextBack);
  });
})();