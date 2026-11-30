  // ---- A release's details and credits, drawn the same way on every platform ----

  // "a|b|c; d|e" as [[a, b, c], [d, e]]: the entries a details prop holds.
  function detailEntries(text) {
    return String(text || '').split(';').map(function (e) { return e.split('|').map(function (x) { return x.trim(); }); }).filter(function (e) { return e[0]; });
  }

  // A name that opens a page: the row's own text colour, underlined under the pointer (`hover` names the link drawn under it). A name bae has no page for (`plain`, comma-separated) is plain text.
  function creditLink(props, text) {
    if (list(props.plain).indexOf(text) >= 0) return text;
    return h('a', { className: cx('bae-cr-link', props.hover === text && 'bae-cr-hover'), role: 'link', tabIndex: 0 }, text);
  }

  // A row of a credits list: the name, the role, and the tracks the credit covers when it covers fewer than every track.
  function creditRow(key, name, role, tracks, extra) {
    return h('div', { key: key, className: cx('bae-cr-row', extra && extra.part && 'bae-cr-part') },
      h('span', { className: 'bae-cr-name' }, name), h('span', { className: 'bae-cr-role' }, role), tracks ? h('span', { className: 'bae-cr-tracks' }, tracks) : null);
  }

  // A section of a details list: its heading over its rows. A section with no row is left out.
  function creditSection(title, rows) {
    if (!rows.length) return null;
    return h('section', { key: title, className: 'bae-cr-sec', 'aria-label': title }, h('h3', { className: 'bae-cr-head' }, title), rows);
  }

  // The credits of a release or of one track, in the order the spec gives: Musicians, Works, Production, then Other. Each of `musicians`, `production` and `other` is "name|role|tracks" entries separated by semicolons (no tracks: the credit covers every track). `works` is "title|composers|tracks" entries: composers are names joined by " and ", and an entry that starts with "+" is a part of the work above it. `track` is a track's own list: its work under Work, and no Other and no tracks column.
  function CreditSections(props) {
    var plainRows = function (text) {
      return detailEntries(text).map(function (e, i) { return creditRow(i, creditLink(props, e[0]), e[1], props.track ? null : e[2]); });
    };
    var works = detailEntries(props.works).map(function (e, i) {
      var part = e[0].charAt(0) === '+';
      var title = part ? e[0].slice(1).trim() : e[0];
      var composers = String(e[1] || '').split(' and ').filter(Boolean).map(function (n, j) { return [j ? ' and ' : null, h(React.Fragment, { key: j }, creditLink(props, n))]; });
      return creditRow(i, creditLink(props, title), composers, props.track ? null : e[2], { part: part });
    });
    return h('div', { className: cx('bae-cr', 'bae-cr-' + props.platform, props.narrow && 'bae-cr-narrow') },
      props.track ? creditSection('Work', works) : null,
      creditSection('Musicians', plainRows(props.musicians)),
      props.track ? null : creditSection('Works', works),
      creditSection('Production', plainRows(props.production)),
      props.track ? null : creditSection('Other', plainRows(props.other)));
  }

  // The release's facts, its catalogs and its files: the left of the Details sheet, and the top of the Details page. `release` is "label|value" entries separated by semicolons (Label, Catalog number, Country, Released, Medium, Length, Audio); `catalogs` names the catalogs that describe the release, comma-separated, each a link to its page; `files` is "name|kind|size" entries, the files no track plays from, each a link to the document viewer. A section with nothing in it is left out.
  function ReleaseFacts(props) {
    var facts = detailEntries(props.release).map(function (e, i) {
      return h('div', { key: i, className: 'bae-cr-row bae-cr-fact' }, h('span', { className: 'bae-cr-label' }, e[0]), h('span', { className: 'bae-cr-name' }, e[1]));
    });
    var catalogs = list(props.catalogs).map(function (c) {
      return h('div', { key: c, className: 'bae-cr-row bae-cr-fact' }, h('span', { className: 'bae-cr-name' }, creditLink({ hover: props.hover }, 'Open on ' + c)));
    });
    var files = detailEntries(props.files).map(function (e, i) { return creditRow(i, creditLink(props, e[0]), e[1], e[2]); });
    return h('div', { className: cx('bae-cr', 'bae-cr-' + props.platform) },
      creditSection('Release', facts), creditSection('Catalogs', catalogs), creditSection('Files', files));
  }
