/* Shared, CSP-safe projection for a LineChart's live sample seats. */
(function () {
  'use strict';
  function render(root, points, options) {
    if (!root) return;
    options = options || {};
    const get = name => root.querySelector('[data-ui-line-chart-' + name + ']');
    const text = (name, value) => { const el = get(name); if (el) el.textContent = value; };
    const visible = (el, show) => { if (el) el.toggleAttribute('hidden', !show); };
    const values = (Array.isArray(points) ? points : [])
      .map(point => point && typeof point === 'object' ? point.value : point)
      .filter(value => typeof value === 'number' && Number.isFinite(value));
    const line = get('line'), area = get('area'), dot = get('dot');
    const ready = values.length >= 2;
    visible(get('svg'), ready);
    visible(get('empty'), !ready);
    visible(dot, ready);
    for (const [key, name] of [['xStart', 'x-start'], ['xMid', 'x-mid'], ['xEnd', 'x-end']]) {
      if (options[key] != null) text(name, String(options[key]));
    }
    if (!ready) {
      if (line) line.setAttribute('d', '');
      if (area) area.setAttribute('d', '');
      text('max', '—'); text('min', '—'); text('meta', '—');
      return;
    }
    const min = values.reduce((a, b) => Math.min(a, b));
    const max = values.reduce((a, b) => Math.max(a, b));
    // Normalizing avoids overflow and a rounded-away pad at large magnitudes.
    const scale = Math.max(Math.abs(min), Math.abs(max), 1);
    const scaledMin = min / scale, scaledMax = max / scale;
    const pad = Math.max(1 / scale, (scaledMax - scaledMin) * 0.15, 1e-12);
    const low = min >= 0 ? Math.max(0, scaledMin - pad) : scaledMin - pad;
    const high = scaledMax + pad;
    const coordinates = values.map((value, i) => [
      (i * 360 / (values.length - 1)).toFixed(3),
      (120 - (value / scale - low) / (high - low) * 120).toFixed(3)
    ]);
    const path = coordinates.map(([x, y], i) => (i ? 'L ' : 'M ') + x + ',' + y).join(' ');
    if (line) line.setAttribute('d', path);
    if (area) area.setAttribute('d', path + ' L 360,120 L 0,120 Z');
    if (dot) {
      const [x, y] = coordinates[coordinates.length - 1];
      dot.setAttribute('cx', x); dot.setAttribute('cy', y);
    }
    const minLabel = min.toFixed(1), maxLabel = max.toFixed(1);
    const unit = root.getAttribute('data-unit') || '';
    text('min', minLabel); text('max', maxLabel);
    text('meta', minLabel + '–' + maxLabel + (unit ? ' ' + unit : ''));
  }
  window.CrownLineChart = { render };
}());
