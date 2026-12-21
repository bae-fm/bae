  // The person's pictures sheet, 1100pt wide in a large `MacSheet`: Pictures with Add picture… and Done, then a section for the kept pictures and one for each linked source (`sources`, `Wikimedia Commons:3,Discogs:4`, each with how many pictures it offers), which bae fetches as the sheet opens and never stores. Beside the list, the picked picture large with where it is from and its actions: a kept picture offers Remove and Use as main (off on the main picture), a source's picture offers Keep (off, as Kept, once the library holds a copy). `kept`: how many pictures are kept (2 unless given), `main` the one that is main (1), `selected`: `Kept:2` or `Discogs:1`, the picture picked (the first of Discogs unless given). `copied`: the source picture the library already keeps (`Discogs:3`), which carries the Kept chip. `added`: the picture picked with Add picture…, `From this Mac`, last among the kept. `remote`: `fetching` shows a spinner where the sources' sections go, `offline` says bae can't reach the sources and shows the kept pictures alone.
  function MacPictureGallery(props) {
    var title = props.title || 'Juno Vale';
    var kept = Number(props.kept || 2), main = Number(props.main || 1);
    var sources = String(props.sources || 'Wikimedia Commons:3,Discogs:4').split(',').map(function (s) { var p = s.split(':'); return { name: p[0], count: Number(p[1]) }; });
    var sel = String(props.selected || 'Discogs:1').split(':');
    var copied = props.copied ? String(props.copied).split(':') : null;
    var VARIANTS = [null, '2', '9', '4', '5', '6', '7', '3', '8'];
    function tiles(secName, n, offset) {
      var out = [];
      for (var i = 1; i <= n; i++) {
        var v = VARIANTS[(offset + i - 1) % VARIANTS.length];
        var isKept = secName === 'Kept';
        out.push(h(PictureTile, { key: i, title: title, label: isKept ? 'Kept in your library' : secName, variant: isKept && i === 1 ? null : (v || '2'), size: 112, main: isKept && i === main, chip: !isKept && copied && copied[0] === secName && Number(copied[1]) === i ? 'Kept' : (isKept && i === kept && props.added ? 'From this Mac' : null), selected: sel[0] === secName && Number(sel[1]) === i }));
      }
      return out;
    }
    // The picture beside the list is the picked tile's, drawn large.
    function variantOf(secName, i) {
      var v = VARIANTS[([ 'Kept' ].concat(sources.map(function (s) { return s.name; })).indexOf(secName) * 3 + i - 1) % VARIANTS.length];
      return secName === 'Kept' && i === 1 ? null : (v || '2');
    }
    var sections = [{ name: 'Kept', n: kept }].concat(!props.remote ? sources.map(function (s) { return { name: s.name, n: s.count }; }) : []);
    var isKeptSel = sel[0] === 'Kept';
    var already = copied && sel[0] === copied[0] && sel[1] === copied[1];
    var isMain = isKeptSel && Number(sel[1]) === main;
    var where = isKeptSel ? 'Kept in your library' : 'From ' + sel[0] + ', not kept';
    var names = sources.map(function (s) { return s.name; });
    return h('div', { className: 'bae-m-cgal' },
      h(MacModalHeader, { title: 'Pictures', large: true }, h(MacButton, null, 'Add picture…'), h(MacButton, null, 'Done')),
      h('div', { className: 'bae-m-cgal-body' },
        h('div', { className: 'bae-m-cgal-left' }, h('div', { className: 'bae-m-cgal-scroll' },
          sections.map(function (s, si) {
            return h('div', { key: s.name, className: 'bae-m-cgal-sec' }, h('div', { className: 'bae-m-cgal-head' }, s.name, h('span', { className: 'bae-muted', style: { fontWeight: 'var(--type-body-weight)' } }, String(s.n))),
              h('div', { className: 'bae-m-cgal-row' }, tiles(s.name, s.n, si * 3)));
          }),
          props.remote === 'fetching' ? h('div', { className: 'bae-m-cgal-sec bae-muted bae-m-pgal-note' }, h(MacSpinner), 'Fetching pictures from ' + names.join(' and ') + '…') : null,
          props.remote === 'offline' ? h('div', { className: 'bae-m-cgal-sec bae-muted bae-m-pgal-note' }, 'bae cannot reach ' + names.join(' or ') + ' offline, so only kept pictures show.') : null)),
        h('div', { className: 'bae-m-cgal-right' },
          h('div', { className: 'bae-m-pgal-preview' }, h(PictureTile, { title: title, variant: variantOf(sel[0], Number(sel[1])), size: 300 })),
          h('div', { className: 'bae-strong', style: { fontSize: 'var(--type-heading-size)', lineHeight: 'var(--type-heading-line-height)' } }, title),
          h('div', { className: 'bae-muted bae-m-detail' }, where),
          h('div', { className: 'bae-m-pgal-acts' }, isKeptSel ? [h(MacButton, { key: 'r' }, 'Remove'), h(MacButton, { key: 'm', kind: 'primary', off: isMain }, 'Use as main')] : h(MacButton, { kind: 'primary', off: !!already }, already ? 'Kept' : 'Keep')))));
  }
