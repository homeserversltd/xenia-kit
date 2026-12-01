(() => {
if ('CrownExplain' in window) return; window.CrownExplain = true;
    // A scope may arrive with an admin role skeleton after face initialization.
    const explainKey = 'coronatio.explain.v1';
    function explainMemory() {
      try { const value = JSON.parse(localStorage.getItem(explainKey) || '{}'); return value && typeof value === 'object' && !Array.isArray(value) ? value : {}; }
      catch (_) { return {}; }
    }
    function explainApply(scope, on) {
      scope.dataset.explainOn = on ? 'true' : 'false';
      scope.querySelectorAll('[data-explain-toggle]').forEach(button => button.setAttribute('aria-pressed', String(on)));
    }
    function explainInitialize(root) {
      const scopes = [];
      if (root instanceof Element && root.matches('[data-explain-scope]')) scopes.push(root);
      root.querySelectorAll?.('[data-explain-scope]').forEach(scope => scopes.push(scope));
      if (!scopes.length) return;
      const memory = explainMemory();
      scopes.forEach(scope => { if (!scope.hasAttribute('data-explain-on')) explainApply(scope, memory[scope.dataset.explainScope] === true); });
    }
    const explainDotSelector = 'button[type="button"][data-explain-dot][data-explain-hint]';
    const explainDisclosureSelector = '[data-explain-disclosure]';
    const explainTriggerSelector = 'button[type="button"][data-explain-dot][data-explain-trigger]';
    const explainWords = window.CrownExplainWords;
    const explainRules = explainWords && typeof explainWords === 'object' && Array.isArray(explainWords.rules) && explainWords.limits && typeof explainWords.limits === 'object' && !Array.isArray(explainWords.limits) ? explainWords : null;
    function explainNormalize(text) {
      return text.toLowerCase().replace(/’/g, "'").replace(/[^\p{L}\p{N}']+/gu, ' ').trim();
    }
    function explainLint(kind, text) {
      try {
      if (!explainRules || typeof text !== 'string') return null;
      const limits = explainRules.limits;
      let characters, sentenceLimit;
      if (['dot', 'line', 'refusal', 'empty'].includes(kind)) {
        const limit = limits[kind];
        if (!limit || typeof limit !== 'object') return null;
        characters = limit.characters; sentenceLimit = limit.sentences;
      } else if (kind === 'tile-title' || kind === 'tile-body') {
        if (!limits.tile || typeof limits.tile !== 'object') return null;
        characters = kind === 'tile-title' ? limits.tile.title_characters : limits.tile.body_characters;
        sentenceLimit = limits.tile.body_sentences;
      } else return null;
      if (typeof characters !== 'number' || (kind !== 'tile-title' && typeof sentenceLimit !== 'number')) return null;
      const normalized = ` ${explainNormalize(text)} `;
      const tokens = text.split(/\s+/u).map(token => token.replace(/^[.,;:()"']+|[.,;:()"']+$/g, ''));
      for (const rule of explainRules.rules) {
        if (rule.reads === 'normalized' && Array.isArray(rule.entries) && rule.entries.some(entry => {
          const value = explainNormalize(entry);
          return value && normalized.includes(` ${value} `);
        })) return rule.rule;
        if (rule.rule === 'exclamation' && text.includes('!')) return rule.rule;
        if (rule.rule === 'path' && tokens.some(token =>
          rule.file_suffixes.some(suffix => token.endsWith(suffix)) || rule.directory_prefixes.some(prefix => token.startsWith(prefix)))) return rule.rule;
        if (rule.rule === 'slug' && tokens.some(token => {
          const parts = token.split('-');
          return !/\p{Lu}/u.test(token) && parts.length >= rule.minimum_segments && parts.every(Boolean) && rule.signal_endings.includes(parts[parts.length - 1]);
        })) return rule.rule;
      }
      if (kind !== 'tile-title' && !/[.?…]$/u.test(text)) return 'unterminated';
      if (Array.from(text).length > characters) return 'too-long';
      if (kind === 'tile-title') return null;
      let sentences = 0;
      for (let i = 0; i < text.length; i++) {
        const char = text[i];
        if (!'.?…'.includes(char) || (i + 1 < text.length && text[i + 1] !== ' ')) continue;
        if (char === '.' && /\d/.test(text[i - 1] || '') && /\d/.test(text[i + 1] || '')) continue;
        if (char === '.' && /(?:e\.g|i\.e)\.$/i.test(text.slice(0, i + 1))) continue;
        sentences++;
      }
      return sentences > sentenceLimit ? 'too-many-sentences' : null;
      } catch (_) { return null; }
    }
    window.CrownExplainLint = explainLint;
    function explainCheck(root) {
      if (!explainRules) return;
      const disclosures = [];
      if (root instanceof Element && root.matches(explainDisclosureSelector)) disclosures.push(root);
      root.querySelectorAll?.(explainDisclosureSelector).forEach(item => disclosures.push(item));
      disclosures.forEach(item => {
        const rule = explainLint('dot', item.querySelector('[data-explain-words]')?.textContent || '');
        if (rule) { item.remove(); console.warn(`explain: withheld disclosure (${rule})`); }
      });
      const dots = [];
      if (root instanceof Element && root.matches(explainDotSelector)) dots.push(root);
      root.querySelectorAll?.(explainDotSelector).forEach(dot => dots.push(dot));
      dots.forEach(dot => {
        if (!dot.isConnected) return;
        const rule = explainLint('dot', dot.getAttribute('data-explain-hint'));
        if (rule) { dot.remove(); console.warn(`explain: withheld dot (${rule})`); }
      });
      const hints = [];
      if (root instanceof Element && root.matches('[data-explain-hint]')) hints.push(root);
      root.querySelectorAll?.('[data-explain-hint]').forEach(hint => hints.push(hint));
      hints.forEach(hint => {
        if (!hint.isConnected || hint.matches(explainDotSelector)) return;
        const rule = explainLint('dot', hint.getAttribute('data-explain-hint'));
        if (rule) { hint.removeAttribute('data-explain-hint'); console.warn(`explain: withheld hint (${rule})`); }
      });
    }
    explainCheck(document);
    explainInitialize(document);
    new MutationObserver(records => records.forEach(record => record.addedNodes.forEach(node => {
      if (node instanceof Element) { explainCheck(node); explainInitialize(node); }
    }))).observe(document.documentElement, {childList: true, subtree: true});
    function explainCloseDisclosures(except = null, restoreFocus = false) {
      let closed = 0;
      document.querySelectorAll(explainDisclosureSelector).forEach(wrapper => {
        if (wrapper === except) return;
        const trigger = wrapper.querySelector(explainTriggerSelector);
        const panel = wrapper.querySelector('[data-explain-panel]');
        if (!trigger || !panel || panel.hidden) return;
        const hadFocus = wrapper.contains(document.activeElement);
        panel.hidden = true;
        closed++;
        trigger.setAttribute('aria-expanded', 'false');
        if (restoreFocus && hadFocus) trigger.focus();
      });
      return closed;
    }
    function explainCloseDots(state = '[data-explain-open="true"]') {
      let closed = 0;
      document.querySelectorAll(`${explainDotSelector}${state}`).forEach(dot => {
        delete dot.dataset.explainOpen;
        dot.setAttribute('aria-expanded', 'false');
        dot.setAttribute('data-explain-dismissed', '');
        closed++;
      });
      return closed;
    }
    document.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null;
      const dot = target?.closest(explainDotSelector);
      const trigger = target?.closest(explainTriggerSelector);
      const wrapper = target?.closest(explainDisclosureSelector);
      const shouldOpen = dot && dot.dataset.explainOpen !== 'true';
      explainCloseDots();
      if (trigger && wrapper) {
        const panel = wrapper.querySelector('[data-explain-panel]');
        if (!panel) return;
        const open = panel.hidden;
        explainCloseDisclosures();
        if (open) { panel.hidden = false; trigger.setAttribute('aria-expanded', 'true'); }
        return;
      }
      explainCloseDisclosures(wrapper);
      if (dot) {
        event.preventDefault();
        if (shouldOpen) {
          dot.removeAttribute('data-explain-dismissed');
          dot.dataset.explainOpen = 'true';
          dot.setAttribute('aria-expanded', 'true');
        }
        return;
      }
      const button = target?.closest('[data-explain-toggle]');
      const scope = button?.closest('[data-explain-scope]');
      if (!scope) return;
      const on = scope.dataset.explainOn !== 'true';
      explainApply(scope, on);
      try { const memory = explainMemory(); memory[scope.dataset.explainScope] = on; localStorage.setItem(explainKey, JSON.stringify(memory)); } catch (_) { /* Storage is optional. */ }
    });
    document.addEventListener('keydown', event => {
      if (event.key === 'Escape') {
        const dots = explainCloseDots(':is([data-explain-open="true"], :hover, :focus-visible):not([data-explain-dismissed])');
        const disclosures = explainCloseDisclosures(null, true);
        if (dots + disclosures > 0) event.stopPropagation();
      }
    }, true);
    function explainPreviewAgain(event) {
      const dot = event.target instanceof Element ? event.target.closest(explainDotSelector) : null;
      if (dot && !(event.relatedTarget instanceof Node && dot.contains(event.relatedTarget))) {
        dot.removeAttribute('data-explain-dismissed');
      }
    }
    ['pointerover', 'focusin'].forEach(type => {
      document.addEventListener(type, explainPreviewAgain);
    });
})();
