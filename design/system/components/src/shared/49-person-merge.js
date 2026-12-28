  // What a merge shows before it merges: the two people side by side, each with its picture (or an empty one) and the sections its page has, an arrow, then the one page they become, outlined in the accent. `first` and `second` are the names, `firstSections` and `secondSections` and `mergedSections` the page sections as `Name:count,…` (the count is how many of the library's albums, works or people the section lists), `firstNoPicture`, `secondNoPicture` and `mergedNoPicture` a person bae has no picture of. `inset`: sets the preview in from a sheet's edges, as on iOS. `platform` (android) sets the cards' type, the Mac's when absent.
  function MergePreview(props) {
    function secs(text) { return String(text || '').split(',').map(function (s) { var p = s.split(':'); return p[0] ? h('div', { key: p[0], className: 'bae-merge-line' }, h('span', null, p[0].trim()), h('em', null, p[1])) : null; }); }
    function card(name, none, sections, wide) {
      return h('div', { className: cx('bae-merge-card', wide && 'bae-merge-card-wide') }, h('div', { className: 'bae-merge-top' }, none ? h('i', { className: 'bae-merge-empty' }) : h(Artwork, { title: name, size: 28, round: true }), h('b', null, name)), h('div', { className: 'bae-merge-lines' }, secs(sections)));
    }
    return h('div', { className: cx('bae-merge', props.inset && 'bae-merge-inset', props.platform && 'bae-merge-' + props.platform) },
      h('div', { className: 'bae-merge-two' }, card(props.first, props.firstNoPicture, props.firstSections), h('span', { className: 'bae-merge-sign', 'aria-hidden': true }, '+'), card(props.second, props.secondNoPicture, props.secondSections)),
      h('span', { className: 'bae-merge-sign', 'aria-hidden': true }, '↓'),
      card(props.merged || props.first, props.mergedNoPicture, props.mergedSections, true));
  }

  // ---- Person pages on the phones ----
  // The parts below are drawn once for iOS and Android; each platform's component passes its own heading, buttons and spinner (`p`).
