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
      if (['dot', 'card', 'line', 'refusal', 'empty'].includes(kind)) {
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
    const narrowExplain = window.matchMedia('(max-width: 640px)');
    const activeDots = `${explainDotSelector}:is([data-explain-open="true"], :hover, :focus-visible):not([data-explain-dismissed])`;
    function explainPlace(owner, anchor, width, end) {
      if (!(width > 0)) return;
      const gutter = 4;
      let min = gutter, max = document.documentElement.clientWidth - gutter;
      const scrollport = anchor.closest('.crown-dialog__body');
      if (scrollport) {
        const start = scrollport.getBoundingClientRect().left + scrollport.clientLeft;
        const innerMin = Math.max(min, start), innerMax = Math.min(max, start + scrollport.clientWidth);
        if (innerMax - innerMin >= width) { min = innerMin; max = innerMax; }
      }
      const rect = anchor.getBoundingClientRect();
      const left = end ? rect.left + anchor.clientLeft + anchor.clientWidth - width : rect.left + anchor.clientLeft;
      const shift = String(Math.max(min, Math.min(max - width, left)) - left);
      if (owner.dataset.explainShift !== shift) owner.dataset.explainShift = shift;
    }
    let explainFrame = 0;
    function explainPlaceSoon() {
      if (!narrowExplain.matches || explainFrame) return;
      explainFrame = window.requestAnimationFrame(() => {
        explainFrame = 0;
        if (!narrowExplain.matches) return;
        document.querySelectorAll(activeDots).forEach(dot => {
          // Portals' plain hints already fill the form group, not the dot.
          if (getComputedStyle(dot).position === 'static') return;
          const hint = getComputedStyle(dot, '::after');
          if (hint.content !== 'none') explainPlace(dot, dot, parseFloat(hint.width), dot.dataset.explainHintAlign === 'end');
        });
        document.querySelectorAll('[data-explain-panel]:not([hidden])').forEach(panel => {
          const wrapper = panel.closest(explainDisclosureSelector);
          if (wrapper) explainPlace(panel, wrapper, panel.getBoundingClientRect().width, wrapper.dataset.explainAlign === 'end');
        });
      });
    }
    window.addEventListener('resize', explainPlaceSoon);
    window.addEventListener('scroll', explainPlaceSoon, true);

    let cardsState = null;
    function cardsPosition() {
      if (!cardsState || !cardsState.dialog.open) return;
      const {dialog, scope} = cardsState;
      dialog.querySelectorAll('.explain-card__marker, .explain-card__ring').forEach(node => node.remove());
      const width = document.documentElement.clientWidth, height = window.innerHeight, gap = 8;
      const overlap = (a, b) => Math.max(0, Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)) * Math.max(0, Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y));
      const cards = Array.from(dialog.querySelectorAll('[data-explain-card]:not([hidden])'));
      const tied = cards.map((card, index) => {
        const number = String(index + 1);
        const badge = card.querySelector('.explain-card__number');
        if (badge) badge.textContent = number;
        const part = Array.from(scope.querySelectorAll('[data-explain-part]')).find(node => node.dataset.explainPart === card.dataset.explainCard && node.getClientRects().length && getComputedStyle(node).visibility !== 'hidden');
        card.style.removeProperty('left'); card.style.removeProperty('top');
        const rect = part?.getBoundingClientRect();
        const visible = rect && rect.right > 0 && rect.bottom > 0 && rect.left < width && rect.top < height;
        if (!visible) return null;
        const ring = document.createElement('span');
        ring.className = 'explain-card__ring'; ring.setAttribute('aria-hidden', 'true');
        ring.style.left = `${rect.left - 3}px`; ring.style.top = `${rect.top - 3}px`; ring.style.width = `${rect.width + 6}px`; ring.style.height = `${rect.height + 6}px`;
        const mark = document.createElement('span');
        mark.className = 'explain-card__marker'; mark.setAttribute('aria-hidden', 'true'); mark.textContent = number;
        mark.style.left = `${Math.max(0, Math.min(width - 24, rect.left - 12))}px`;
        mark.style.top = `${Math.max(0, Math.min(height - 24, rect.top - 12))}px`;
        dialog.append(ring, mark);
        return {x: rect.left, y: rect.top, w: rect.width, h: rect.height};
      });
      if (width < 768) return;
      // Every part is kept clear, then every card already placed; nearness to its own part breaks a tie.
      const close = dialog.querySelector('[data-explain-cards-close]')?.getBoundingClientRect();
      const keepClear = tied.filter(Boolean);
      if (close) keepClear.push({x: close.left, y: close.top, w: close.width, h: close.height});
      const placed = [];
      let untied = 0;
      cards.forEach((card, index) => {
        const box = card.getBoundingClientRect(), w = box.width, h = box.height, target = tied[index];
        const fit = (x, y) => ({x: Math.max(gap, Math.min(Math.max(gap, width - w - gap), x)), y: Math.max(gap, Math.min(Math.max(gap, height - h - gap), y)), w, h});
        const candidates = [];
        if (target) {
          const columns = [target.x, target.x + target.w - w, target.x + (target.w - w) / 2];
          for (let x = target.x; x + w <= target.x + target.w; x += w + gap) columns.push(x);
          for (let row = 0; row < 4; row++) columns.forEach(x => {
            candidates.push(fit(x, target.y + target.h + gap + row * (h + gap)));
            candidates.push(fit(x, target.y - h - gap - row * (h + gap)));
          });
          candidates.push(fit(target.x + target.w + gap, target.y), fit(target.x - w - gap, target.y));
        } else {
          for (let row = 0; row < 8; row++) candidates.push(fit(width - w - gap, 56 + (untied + row) * (h + gap)));
          untied++;
        }
        const score = p => keepClear.reduce((sum, part) => sum + overlap(p, part), 0) * 100
          + placed.reduce((sum, other) => sum + overlap(p, other), 0) * 100
          + (target ? Math.abs(p.x + w / 2 - (target.x + target.w / 2)) / 8 + Math.abs(p.y + h / 2 - (target.y + target.h / 2)) : 0);
        const pos = candidates.reduce((best, p) => score(p) < score(best) ? p : best);
        placed.push(pos);
        card.style.left = `${pos.x}px`; card.style.top = `${pos.y}px`;
      });
    }
    function cardsClose() {
      if (!cardsState) return;
      const {dialog, opener} = cardsState;
      cardsState = null;
      dialog.querySelectorAll('.explain-card__marker, .explain-card__ring').forEach(node => node.remove());
      if (dialog.open) dialog.close();
      if (opener.isConnected) opener.focus();
    }
    window.addEventListener('resize', cardsPosition);
    window.addEventListener('scroll', cardsPosition, true);
    document.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null;
      if (cardsState?.dialog.open) {
        if (target?.closest('[data-explain-card] a[href]')) return;
        event.preventDefault(); event.stopPropagation(); cardsClose(); return;
      }
      const cardsOpener = target?.closest('button[data-explain-cards-open]');
      if (cardsOpener) {
        const scope = cardsOpener.closest('[data-tab-panel], [role="tabpanel"], [data-pane-panel]') || document;
        const sets = Array.from(scope.querySelectorAll('dialog[data-explain-cards]')).filter(item => item.dataset.explainCards === cardsOpener.dataset.explainCardsOpen);
        // Views that share one opener give their sets one name; the set of the view that is showing opens.
        const dialog = sets.find(item => item.parentElement?.getClientRects().length) || sets[0];
        if (!dialog || dialog.open) return;
        dialog.querySelectorAll('[data-explain-card]').forEach(card => {
          const rule = explainLint('card', card.querySelector('p')?.textContent || '');
          if (rule) { card.remove(); console.warn(`explain: withheld card (${rule})`); }
        });
        cardsState = {dialog, scope, opener:cardsOpener};
        dialog.addEventListener('cancel', event => { event.preventDefault(); cardsClose(); }, {once:true});
        dialog.showModal(); cardsPosition();
        event.preventDefault(); return;
      }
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
        if (open) { panel.hidden = false; trigger.setAttribute('aria-expanded', 'true'); explainPlaceSoon(); }
        return;
      }
      explainCloseDisclosures(wrapper);
      if (dot) {
        event.preventDefault();
        if (shouldOpen) {
          dot.removeAttribute('data-explain-dismissed');
          dot.dataset.explainOpen = 'true';
          dot.setAttribute('aria-expanded', 'true');
          explainPlaceSoon();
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
        if (dots + disclosures > 0) {
          event.preventDefault();
          event.stopPropagation();
        }
      }
    }, true);
    function explainPreviewAgain(event) {
      const dot = event.target instanceof Element ? event.target.closest(explainDotSelector) : null;
      if (dot && !(event.relatedTarget instanceof Node && dot.contains(event.relatedTarget))) {
        dot.removeAttribute('data-explain-dismissed');
        explainPlaceSoon();
      }
    }
    ['pointerover', 'focusin'].forEach(type => {
      document.addEventListener(type, explainPreviewAgain);
    });
})();
