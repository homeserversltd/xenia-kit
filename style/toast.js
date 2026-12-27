(() => {
  if (window.showCrownToast?.crownToastEngine) return;

  const stackSelector = '[data-coronatio-toast-stack][popover="manual"]';
  const modalSelector = 'dialog:modal';
  const variants = new Set(['info', 'success', 'warning', 'error']);
  const states = new WeakMap();
  const maxVisible = 5;
  let modals = [...document.querySelectorAll(modalSelector)];
  const focusedModal = document.activeElement?.closest(modalSelector);
  if (focusedModal) modals = modals.filter(modal => modal !== focusedModal).concat(focusedModal);
  let host;

  function stackHost() {
    if (host?.home.isConnected) return host;
    const stack = document.querySelector(stackSelector);
    host = stack ? {stack, home: stack.parentNode, next: stack.nextSibling} : undefined;
    return host;
  }

  function recordModals(records) {
    let opened;
    for (const record of records) {
      if (record.type === 'attributes') {
        const dialog = record.target;
        if (record.oldValue === null && dialog.matches(modalSelector)) {
          modals = modals.filter(modal => modal !== dialog);
          modals.push(dialog);
          opened = dialog;
        }
      } else {
        for (const node of record.addedNodes) {
          if (node.nodeType !== 1) continue;
          const added = node.matches(modalSelector) ? [node] : [];
          added.push(...node.querySelectorAll(modalSelector));
          for (const dialog of added) if (!modals.includes(dialog)) modals.push(dialog);
        }
      }
    }
    modals = modals.filter(modal => modal.isConnected && modal.matches(modalSelector));
    return opened !== undefined && opened === modals.at(-1);
  }

  function placeStack({stack, home, next}, entering, modalRaised = false) {
    const cards = [...stack.children].filter(node => states.has(node));
    const modal = cards.length ? modals.at(-1) : undefined;
    const parent = modal ?? home;
    const canPopover = typeof stack.showPopover === 'function';
    const open = canPopover && stack.matches(':popover-open');
    if (stack.parentNode !== parent || (modal && modalRaised && open)) {
      // A top-layer sibling of a native modal is still inert. Move the same
      // stack inside the active modal, and re-open it before the next paint.
      // A close/reopen in one turn can raise that same modal above its popover.
      const focus = stack.contains(document.activeElement) ? document.activeElement : null;
      for (const card of cards) if (card !== entering) card.setAttribute('data-toast-settled', '');
      if (open) stack.hidePopover();
      if (stack.parentNode !== parent) {
        parent.insertBefore(stack, !modal && next?.parentNode === home ? next : null);
      }
      if (cards.length && canPopover) stack.showPopover();
      focus?.focus({preventScroll: true});
      for (const card of cards) {
        const state = states.get(card);
        state.hovered = card.matches(':hover');
        state.focused = card.contains(document.activeElement);
        updatePause(card, state);
      }
    } else if (canPopover && Boolean(cards.length) !== open) {
      if (cards.length) stack.showPopover();
      else stack.hidePopover();
    }
  }

  const observer = new MutationObserver(records => {
    const previous = modals.at(-1);
    const modalRaised = recordModals(records);
    if ((modalRaised || previous !== modals.at(-1)) && host?.home.isConnected && host.stack.childElementCount) {
      placeStack(host, undefined, modalRaised);
    }
  });
  observer.observe(document, {subtree: true, childList: true, attributes: true,
    attributeFilter: ['open'], attributeOldValue: true});

  function clearCountdown(state) {
    clearTimeout(state.timer);
    state.timer = undefined;
  }

  function startCountdown(card, state) {
    if (state.remaining === null) return;
    if (state.remaining <= 0) {
      dismiss(card, state);
      return;
    }
    state.startedAt = Date.now();
    state.timer = setTimeout(() => dismiss(card, state), state.remaining);
  }

  function updatePause(card, state) {
    const paused = state.hovered || state.focused;
    if (state.exiting || paused === state.paused) return;
    state.paused = paused;
    if (paused) {
      if (state.timer !== undefined) state.remaining -= Math.max(0, Date.now() - state.startedAt);
      clearCountdown(state);
    } else {
      startCountdown(card, state);
    }
  }

  function refresh(card, state, duration) {
    clearCountdown(state);
    state.remaining = duration;
    state.startedAt = Date.now();
    card.toggleAttribute('data-toast-persistent', duration === null);
    if (!state.paused) startCountdown(card, state);
  }

  function dismiss(card, state, immediate = false) {
    if (state.exiting) {
      if (immediate) state.finish();
      return;
    }
    state.exiting = true;
    clearCountdown(state);
    card.classList.add('toast-exit');
    card.removeAttribute('tabindex');
    let fallback;
    const onEnd = event => {
      if (event.target === card && event.animationName === 'toast-slide-out') state.finish();
    };
    state.finish = () => {
      clearTimeout(fallback);
      card.removeEventListener('animationend', onEnd);
      card.remove();
      if (!state.host.stack.children.length && state.host.home.isConnected) placeStack(state.host);
    };
    if (immediate) state.finish();
    else {
      card.addEventListener('animationend', onEnd);
      fallback = setTimeout(state.finish, 260);
    }
  }

  function bindCard(card, state) {
    card.addEventListener('animationend', event => {
      if (event.target === card && event.animationName === 'toast-slide-in') {
        card.setAttribute('data-toast-settled', '');
      }
    });
    card.addEventListener('mouseenter', () => {
      state.hovered = true;
      updatePause(card, state);
    });
    card.addEventListener('mouseleave', () => {
      state.hovered = false;
      updatePause(card, state);
    });
    card.addEventListener('focusin', () => {
      state.focused = true;
      updatePause(card, state);
    });
    card.addEventListener('focusout', event => {
      if (card.contains(event.relatedTarget)) return;
      state.focused = false;
      updatePause(card, state);
    });
    card.addEventListener('click', () => dismiss(card, state));
    card.addEventListener('keydown', event => {
      if (!['Enter', ' ', 'Escape'].includes(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      dismiss(card, state);
    });
  }

  function showCrownToast(message, variant = 'info', timeout = 3000) {
    const rawMessage = String(message ?? '').trim();
    if (!rawMessage) return;
    const seat = stackHost();
    if (!seat) return;
    const modalRaised = recordModals(observer.takeRecords());
    const resolvedVariant = variants.has(variant) ? variant : 'info';
    const duration = timeout === null ? null :
      Number.isInteger(timeout) && timeout >= 1 && timeout <= 2147483647 ? timeout : 3000;
    const cards = [...seat.stack.children].filter(node => states.has(node));
    const existing = cards.find(card => {
      const state = states.get(card);
      return !state.exiting && state.message === rawMessage && state.variant === resolvedVariant;
    });
    if (existing) {
      const state = states.get(existing);
      existing.dataset.toastCount = String(++state.count);
      if (!state.counter) {
        state.counter = document.createElement('span');
        state.counter.className = 'toast-extension-count';
        existing.querySelector('.toast-message').prepend(state.counter);
      }
      state.counter.textContent = `(×${state.count}) `;
      refresh(existing, state, duration);
      placeStack(seat, undefined, modalRaised);
      return;
    }

    const template = document.querySelector(`template[data-coronatio-toast-template="${resolvedVariant}"]`);
    const card = template?.content.firstElementChild?.cloneNode(true);
    const copy = card?.querySelector('.toast-message');
    if (!copy) return;
    copy.textContent = rawMessage;
    // Reclaim already-exiting slots first so even animated cards never exceed the cap.
    while (cards.length >= maxVisible) {
      const victim = cards.find(node => states.get(node).exiting) ??
        cards.find(node => states.get(node).remaining !== null) ?? cards[0];
      dismiss(victim, states.get(victim), true);
      cards.splice(cards.indexOf(victim), 1);
    }
    const state = {host: seat, message: rawMessage, variant: resolvedVariant, count: 1,
      remaining: duration, hovered: false, focused: false, paused: false, exiting: false};
    states.set(card, state);
    card.dataset.toastCount = '1';
    bindCard(card, state);
    seat.stack.append(card);
    placeStack(seat, card, modalRaised);
    refresh(card, state, duration);
  }

  function requestTimeout(node) {
    if (node.hasAttribute('data-toast-persistent')) return null;
    const value = node.dataset.toastTimeoutMs;
    return /^\d+$/.test(value ?? '') ? Number(value) : undefined;
  }

  document.addEventListener('htmx:afterSettle', () => {
    const seat = stackHost();
    for (const request of seat?.stack.querySelectorAll('span[data-coronatio-toast-request]') ?? []) {
      const message = request.textContent.trim();
      const variant = request.dataset.toastKind;
      const timeout = requestTimeout(request);
      request.remove();
      showCrownToast(message, variant, timeout);
    }
    if (seat && !seat.stack.children.length) placeStack(seat);
  });
  document.addEventListener('click', event => {
    const button = event.target.closest?.('button[data-coronatio-toast-spawn]');
    if (!button || button.disabled) return;
    showCrownToast(button.dataset.toastMessage, button.dataset.toastVariant, requestTimeout(button));
  });
  window.addEventListener('message', event => {
    if (event.origin !== window.location.origin || event.origin === 'null') return;
    if (event.data?.type === 'crown:toast') {
      const {message, variant, timeout} = event.data;
      showCrownToast(message, variant, timeout);
    }
  });

  showCrownToast.crownToastEngine = true;
  window.showCoronatioToast = window.showNoesisToast = window.showCrownToast = showCrownToast;
})();
