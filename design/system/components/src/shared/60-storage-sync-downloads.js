  // ==== part: storage ====

  function list(s) { return String(s || '').split(',').map(function (x) { return x.trim(); }).filter(Boolean); }

  // A grey bar where text or a picture will be while it loads: `width` and `height` in points, `radius` for a picture's corners (a bar's corners otherwise).
  // A grey bar where text or a picture will be: both platforms draw it alike, in their own units.
  function placeholderLine(props) {
    var st = { width: Number(props.width), height: Number(props.height) };
    if (props.radius != null) st.borderRadius = measure(props.radius);
    if (props.fixed) st.flex = 'none';
    return h('div', { className: 'bae-ph', style: st });
  }

  // ---- Storage Manager (macOS) ----
  // Entries: one row a ";"-separated entry, one cell a "|"-separated field.
  function entries(s) { return String(s || '').split(';').map(function (x) { return x.trim(); }).filter(Boolean).map(function (r) { return r.split('|').map(function (x) { return x.trim(); }); }); }

  // ---- Android: sync activity and Downloads ----

  // What bae keeps on this device, as Settings → Storage heads it: the total, one bar split by kind, and a legend line per kind with its size. `parts` is "Label:size:share,…" in the kinds' fixed order; each kind keeps its colour whatever its size or whichever kinds are shown: Pinned blue, Cache gold, Library orchid, From before the reset mint, anything else the neutral; in that order no two neighbours are hard to tell apart. The legend names every kind, so no colour stands alone.
  var USAGE_KIND = { 'Pinned': 1, 'Cache': 2, 'Library': 3, 'From before the reset': 4 };
  function storageParts(props) {
    return list(props.parts || 'Pinned:6.1 GB:0.72,Cache:1.8 GB:0.21,Images:420 MB:0.05,Library:180 MB:0.02').map(function (r) { var a = r.split(':'); return { label: a[0], size: a[1], share: Number(a[2]) }; });
  }
  // One kind in the storage legend: its colour's dot, its name (`label`, which picks the colour) and its size.
  function usageKey(p) {
    return function (props) {
      return h('span', { className: 'bae-usage-key bae-usage-key-' + p }, h('span', { className: 'bae-usage-dot bae-usage-seg-' + (USAGE_KIND[props.label] || 5), 'aria-hidden': true }), h('span', null, props.label), h('span', { className: 'bae-usage-size' }, props.size));
    };
  }
  function storageUsage(props, p) {
    var parts = storageParts(props);
    // The segments fill the whole bar in the shares' proportions, as the app splits the width left after the gaps.
    var sum = parts.reduce(function (n, x) { return n + x.share; }, 0) || 1;
    var Key = { m: MacUsageKey, a: AndroidUsageKey, i: IosUsageKey }[p];
    return h('div', { className: 'bae-usage bae-usage-' + p },
      h('div', { className: 'bae-usage-total' }, h('span', { className: 'bae-usage-num' }, props.total || '8.5 GB'), h('span', { className: 'bae-usage-of' }, props.of || { m: 'on this Mac', a: 'on this phone', i: 'on this iPhone' }[p])),
      h('div', { className: 'bae-usage-bar', role: 'img', 'aria-label': parts.map(function (x) { return x.label + ' ' + x.size; }).join(', ') },
        parts.map(function (x, i) { return h('span', { key: i, className: 'bae-usage-seg bae-usage-seg-' + (USAGE_KIND[x.label] || 5), style: { flex: (x.share / sum) + ' 0 0' } }); })),
      h('div', { className: 'bae-usage-legend' }, parts.map(function (x, i) { return h(Key, { key: i, label: x.label, size: x.size }); })));
  }
