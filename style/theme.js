// Shared theme control, lifted from Coronatio's shell theme functions.
(() => {
  'use strict';

  if ('CrownTheme' in window) return;

  const headerStateKey = 'coronatio.flask-react-header.v1';
  const preferredThemeKey = 'preferred-theme';
  const themeDataKey = 'themeData';
  const themeButton = document.querySelector('[data-theme-button]');
  const savedHeaderState = (() => { try { return JSON.parse(localStorage.getItem(headerStateKey) || '{}'); } catch (_) { return {}; } })();
  const savedPreferredTheme = localStorage.getItem(preferredThemeKey);
  let themeCatalog;
  let themes = [];
  let appliedTheme = null;
  const headerState = { theme: savedPreferredTheme || savedHeaderState?.theme };

  window.CrownTheme = {
    current: () => appliedTheme,
    names: () => themes.slice(),
    set: name => {
      if (!themes.includes(name)) return false;
      headerState.theme = name;
      applyTheme();
      return true;
    },
  };

  function saveHeaderState() {
    localStorage.setItem(headerStateKey, JSON.stringify({ theme: headerState.theme }));
    localStorage.setItem(preferredThemeKey, headerState.theme);
    localStorage.setItem(themeDataKey, JSON.stringify({ name: headerState.theme, values: themeCatalog.themes[headerState.theme] || {} }));
  }

  function themeToCss(theme) {
    if (!theme) return '';
    const lines = [];
    Object.entries(theme).forEach(([key, value]) => {
      lines.push('  --theme-' + key + ': ' + value + ';');
    });
    const hexToRgb = value => {
      const match = /^#([0-9a-f]{6})$/i.exec(String(value || '').trim());
      if (!match) return null;
      const number = Number.parseInt(match[1], 16);
      return [(number >> 16) & 255, (number >> 8) & 255, number & 255].join(', ');
    };
    const primaryRgb = hexToRgb(theme.primary);
    const backgroundRgb = hexToRgb(theme.background);
    lines.push('  --theme-accent-soft: color-mix(in srgb, var(--theme-accent) 16%, transparent);');
    if (primaryRgb) lines.push('  --theme-primary-rgb: ' + primaryRgb + ';');
    if (backgroundRgb) lines.push('  --theme-background-rgb: ' + backgroundRgb + ';');
    return ':root {\n' + lines.join('\n') + '\n}';
  }

  function ensureThemeStyleElement() {
    let style = document.querySelector('style[data-theme-styles]');
    if (!style) {
      style = document.createElement('style');
      style.setAttribute('data-theme-styles', '');
      document.head.appendChild(style);
    }
    return style;
  }

  let themeSheet;

  function applyThemeStyles(css) {
    if (themeSheet === undefined) {
      themeSheet = null;
      if (typeof CSSStyleSheet === 'function' && 'adoptedStyleSheets' in document &&
          typeof CSSStyleSheet.prototype.replaceSync === 'function') {
        try {
          const sheet = new CSSStyleSheet();
          document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
          themeSheet = sheet;
        } catch (_) {
          // Fall back when constructable stylesheets cannot be adopted.
        }
      }
    }
    if (themeSheet) themeSheet.replaceSync(css);
    else ensureThemeStyleElement().textContent = css;
  }

  function applyTheme() {
    if (!themes.includes(headerState.theme)) headerState.theme = themeCatalog.default || themes[0];
    const theme = themeCatalog.themes[headerState.theme];
    document.documentElement.dataset.theme = headerState.theme;
    applyThemeStyles(themeToCss(theme));
    saveHeaderState();
    if (themeButton) {
      const label = headerState.theme.replace(/(^|\s)(\S)/g, (_, space, first) => space + first.toUpperCase());
      const span = themeButton.querySelector('span:not(.ui-button__icon)');
      if (span) {
        span.textContent = label;
      } else {
        const text = Array.from(themeButton.childNodes).find(node => node.nodeType === Node.TEXT_NODE && node.textContent.trim());
        if (text) text.textContent = label;
        else themeButton.appendChild(document.createTextNode(label));
      }
      themeButton.title = 'Current theme: ' + label + '. Click to switch theme.';
    }
    appliedTheme = headerState.theme;
    document.dispatchEvent(new CustomEvent('crown-theme-change', {
      detail: { name: appliedTheme, names: themes.slice() },
    }));
  }

  function cycleTheme() {
    if (!themes.length) return;
    const currentIndex = Math.max(0, themes.indexOf(headerState.theme));
    headerState.theme = themes[(currentIndex + 1) % themes.length];
    saveHeaderState();
    applyTheme();
  }
  themeButton?.addEventListener('click', cycleTheme);

  function readEmbeddedThemeCatalog() {
    const script = document.querySelector('script[type="application/json"][data-theme-catalog]');
    if (!script) return null;
    try {
      const catalog = JSON.parse(script.textContent);
      const entries = catalog?.themes;
      if (entries && typeof entries === 'object' && !Array.isArray(entries) &&
          Object.keys(entries).includes(catalog.default)) return catalog;
    } catch (_) {
      // Malformed embedded data is equivalent to no embedded catalog.
    }
    return null;
  }

  async function loadThemeCatalog() {
    try {
      let catalog = readEmbeddedThemeCatalog();
      if (!catalog) {
        const response = await fetch('/api/themes');
        if (!response.ok) throw new Error('HTTP ' + response.status);
        catalog = await response.json();
      }
      if (!catalog.themes || Object.keys(catalog.themes).length === 0) throw new Error('empty theme catalog');
      themeCatalog = catalog;
      themes = Object.keys(catalog.themes);
      if (!themes.includes(themeCatalog.default)) throw new Error('invalid default theme');
      headerState.theme = headerState.theme || themeCatalog.default;
      applyTheme();
    } catch (error) {
      themes = [];
      if (themeButton) themeButton.title = 'Theme catalog unavailable: ' + error;
    }
  }
  loadThemeCatalog();
})();
