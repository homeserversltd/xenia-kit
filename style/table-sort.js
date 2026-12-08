(() => {
  if ('CrownTableSort' in window) return;
  window.CrownTableSort = true;

  const ipv4Pattern = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/;
  const numberPattern = /^[+-]?\d+(\.\d+)?$/;

  function ipv4(value) {
    const octets = ipv4Pattern.exec(value)?.slice(1).map(Number);
    return octets?.every(octet => octet <= 255) ? octets : null;
  }

  function compare(a, b) {
    const ipA = ipv4(a);
    const ipB = ipv4(b);
    if (ipA && ipB) {
      for (let i = 0; i < ipA.length; i++) {
        const delta = ipA[i] - ipB[i];
        if (delta) return delta;
      }
      return 0;
    }
    if (numberPattern.test(a) && numberPattern.test(b)) {
      const numA = Number(a);
      const numB = Number(b);
      if (Number.isFinite(numA) && Number.isFinite(numB)) return numA - numB;
    }
    return a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' });
  }

  document.addEventListener('click', event => {
    const button = event.target instanceof Element && event.target.closest('button[data-ui-table-sort]');
    if (!button) return;
    const table = button.closest('table');
    if (!table?.hasAttribute('data-ui-sortable-table')) return;
    const th = button.closest('th');
    const head = table.tHead;
    const tbody = table.tBodies[0];
    if (!head || !tbody || th?.closest('thead') !== head) return;

    const key = button.dataset.uiTableSort;
    const col = Number(key);
    if (!key || !Number.isSafeInteger(col) || col < 0) return;
    const descending = th.getAttribute('aria-sort') === 'ascending';
    const dir = descending ? -1 : 1;
    const rows = Array.from(tbody.rows, (row, index) => ({
      row, index, value: (row.cells[col]?.textContent || '').trim(),
    }));
    rows.sort((a, b) => {
      // Blanks stay last even when the comparison direction is reversed.
      if (!a.value || !b.value) return Number(!a.value) - Number(!b.value) || a.index - b.index;
      return dir * compare(a.value, b.value) || a.index - b.index;
    });

    const fragment = document.createDocumentFragment();
    for (const {row} of rows) fragment.appendChild(row);
    tbody.appendChild(fragment);
    for (const header of head.querySelectorAll('th[aria-sort]')) {
      if (header !== th && header.closest('table') === table) header.removeAttribute('aria-sort');
    }
    th.setAttribute('aria-sort', descending ? 'descending' : 'ascending');
  });
})();
