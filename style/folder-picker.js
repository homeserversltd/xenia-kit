(() => {
  if ('CrownFolderPicker' in window) return;
  window.CrownFolderPicker = true;

  const picker = 'dialog.crown-dialog[data-folder-picker]';
  const states = new WeakMap();
  const invalidPathChars = /[\\\p{Cc}]/u;
  const below = path => path === '/' ? path : `${path}/`;

  function absolutePath(path) {
    if (typeof path !== 'string' || !path.startsWith('/') || invalidPathChars.test(path)) return null;
    const parts = [];
    for (const part of path.split('/')) {
      if (part === '..') parts.pop();
      else if (part && part !== '.') parts.push(part);
    }
    return `/${parts.join('/')}`;
  }

  function inside(root, path) {
    return path !== null && (path === root || path.startsWith(below(root)));
  }

  function selectedPath(state) {
    if (!state.current) return null;
    const name = state.newFolder?.value ?? '';
    if (name === '.' || name === '..' || name.includes('/') || invalidPathChars.test(name)) return null;
    return name ? below(state.current) + name : state.current;
  }

  function updateSelection(state) {
    const path = selectedPath(state);
    const invalidName = Boolean(state.current && path === null);
    const message = invalidName
      ? 'Enter a single folder name, not “.” or “..”, with no slashes or control characters.'
      : state.message;
    state.newFolder?.setAttribute('aria-invalid', String(invalidName));
    state.selected.textContent = path ?? '—';
    state.confirm.disabled = path === null;
    state.status.textContent = message;
    state.status.toggleAttribute('data-error', invalidName || state.loadError);
    state.status.hidden = !message;
  }

  function pathButton(className, path, label) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = className;
    button.dataset.folderPickerPath = path;
    button.textContent = label;
    return button;
  }

  function renderCrumbs(state, focus) {
    let path = state.root;
    const buttons = [pathButton('ui-folder-picker__crumb', path, path)];
    if (state.current !== path) {
      for (const part of state.current.slice(below(path).length).split('/')) {
        path = below(path) + part;
        buttons.push(pathButton('ui-folder-picker__crumb', path, part));
      }
    }
    const current = buttons[buttons.length - 1];
    current.setAttribute('aria-current', 'location');
    state.crumbs.replaceChildren(...buttons);
    if (focus) current.focus();
  }

  function renderFolders(state, folders) {
    const prefix = below(state.current);
    const seen = new Set();
    for (const entry of folders) {
      if (typeof entry !== 'string' || !entry) continue;
      const path = absolutePath(entry.startsWith('/') ? entry : prefix + entry);
      if (!path || path === state.current || !path.startsWith(prefix) || seen.has(path)) continue;
      seen.add(path);
      const row = document.createElement('li');
      row.append(pathButton('ui-folder-picker__row', path, path.slice(prefix.length)));
      state.list.append(row);
    }
    if (!seen.size) {
      const empty = document.createElement('li');
      empty.className = 'ui-folder-picker__empty';
      empty.textContent = 'No subfolders.';
      state.list.append(empty);
    }
  }

  async function listFolders(dialog, path, signal) {
    const {listUrl, sampleTree} = dialog.dataset;
    if (sampleTree !== undefined) {
      const tree = JSON.parse(sampleTree);
      const children = tree?.[path];
      if (children === undefined) return [];
      if (Array.isArray(children)) return children;
      throw new Error('Invalid sample folder list');
    }
    if (!listUrl) return [];
    const url = new URL(listUrl, document.baseURI);
    url.searchParams.set('path', path);
    const reply = await fetch(url, {method: 'GET', mode: 'same-origin', redirect: 'error', signal});
    if (!reply.ok) throw new Error('Folder listing request failed');
    const body = await reply.json();
    const folders = [body?.folders, body?.payload?.folders, body?.payload?.destinations].find(Array.isArray);
    if (!folders) throw new Error('Invalid folder listing response');
    return folders;
  }

  async function browse(state, path, focus = false) {
    state.request?.abort();
    const request = new AbortController();
    state.request = request;
    state.current = path;
    if (state.newFolder) state.newFolder.value = '';
    const {dialog, list} = state;
    state.message = dialog.dataset.listUrl && dialog.dataset.sampleTree === undefined ? 'Loading folders…' : '';
    state.loadError = false;
    list.replaceChildren();
    renderCrumbs(state, focus);
    updateSelection(state);

    let folders;
    try {
      folders = await listFolders(dialog, path, request.signal);
    } catch {
      // A failed listing does not invalidate a path the user can select.
    }
    if (!dialog.open || !dialog.isConnected || states.get(dialog) !== state || request.signal.aborted) return;
    state.request = null;
    state.loadError = !folders;
    state.message = folders ? '' : 'Could not load subfolders.';
    if (folders) renderFolders(state, folders);
    updateSelection(state);
  }

  function openPicker(opener) {
    const dialog = document.getElementById(opener.dataset.folderPickerOpen);
    if (!dialog?.matches(picker) || dialog.open) return;
    const field = opener.closest('.ui-folder-picker-field');
    const target = document.getElementById(dialog.dataset.target);
    // A delegated opener can only reach its own rendered field and adjacent dialog.
    if (!field || field.nextElementSibling !== dialog || !(target instanceof HTMLInputElement) || !field.contains(target)) return;
    const state = {
      dialog,
      target,
      root: absolutePath(dialog.dataset.root),
      current: null,
      crumbs: dialog.querySelector('.ui-folder-picker__crumbs'),
      list: dialog.querySelector('.ui-folder-picker__list'),
      status: dialog.querySelector('.ui-folder-picker__status'),
      selected: dialog.querySelector('[data-folder-picker-selected]'),
      confirm: dialog.querySelector('[data-folder-picker-confirm]'),
      newFolder: dialog.dataset.allowNewFolder === 'true' ? dialog.querySelector('[data-folder-picker-new]') : null,
      request: null,
      message: '',
      loadError: false,
    };
    if (!state.crumbs || !state.list || !state.status || !state.selected || !state.confirm) return;
    states.set(dialog, state);
    dialog.showModal();
    if (!state.root) {
      state.message = 'No valid folder root is configured.';
      state.loadError = true;
      state.crumbs.replaceChildren();
      state.list.replaceChildren();
      updateSelection(state);
      return;
    }
    const start = absolutePath(target.value);
    browse(state, inside(state.root, start) ? start : state.root);
  }

  document.addEventListener('click', event => {
    const control = event.target instanceof Element && event.target.closest(
      '[data-folder-picker-open], [data-folder-picker-path], [data-folder-picker-confirm], [data-modal-dismiss]'
    );
    if (!control) return;
    if (control.hasAttribute('data-folder-picker-open')) {
      openPicker(control);
      return;
    }
    const dialog = control.closest(picker);
    const state = states.get(dialog);
    if (!dialog?.open || !state) return;
    if (control.hasAttribute('data-modal-dismiss')) {
      dialog.close();
    } else if (control === state.confirm) {
      const path = selectedPath(state);
      if (path === null || !state.target.isConnected) return;
      state.target.value = path;
      state.target.dispatchEvent(new Event('input', {bubbles: true}));
      state.target.dispatchEvent(new Event('change', {bubbles: true}));
      dialog.close();
    } else if (state.crumbs.contains(control) || state.list.contains(control)) {
      const path = absolutePath(control.dataset.folderPickerPath);
      if (state.root && inside(state.root, path)) browse(state, path, true);
    }
  });

  document.addEventListener('input', event => {
    if (!(event.target instanceof HTMLInputElement) || !event.target.matches('[data-folder-picker-new]')) return;
    const dialog = event.target.closest(picker);
    const state = states.get(dialog);
    if (dialog?.open && state?.newFolder === event.target) updateSelection(state);
  });

  // A picker can sit in a form. Enter in the name field must not submit that form.
  document.addEventListener('keydown', event => {
    if (event.key !== 'Enter' || !(event.target instanceof HTMLInputElement)) return;
    const dialog = event.target.closest(picker);
    if (dialog?.open && states.get(dialog)?.newFolder === event.target) event.preventDefault();
  });

  // Native Escape and host dismissal both close the dialog without committing.
  document.addEventListener('close', event => {
    const state = states.get(event.target);
    if (!state || state.dialog.open) return;
    state.request?.abort();
    states.delete(state.dialog);
  }, true);
})();
