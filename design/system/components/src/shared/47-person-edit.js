  // One picture of a person, as the kept pictures, the picture sheet and the viewer draw it: a square or round tile of the picture (`title`, the person whose picture it stands for; `variant`, 2 to 9, another picture of them), `size` points across (72 unless given), `main` the chip of the page's main picture, `chip` another chip (Kept), `square` a tile with square corners, `selected` the accent ring, `platform` ios sets the chip in iOS's chip type, `label` makes the tile a button that VoiceOver reads by that name, as the pictures sheet's tiles are (a click picks the picture), and a screen reader hears a `selected` button as the current one.
  function PictureTile(props) {
    var size = Number(props.size || 72);
    var chip = props.main ? 'Main' : props.chip;
    var artworkRadius = props.preview ? 'radius-cover' : 'radius-artwork';
    return h(props.label ? 'button' : 'span', Object.assign({ className: cx('bae-picturetile', props.label && 'bae-picturetile-btn', props.selected && 'bae-picturetile-sel', props.round && 'bae-picturetile-round', props.variant && 'bae-picvar-' + props.variant), style: { width: size, height: size } }, props.label ? { type: 'button', 'aria-label': props.label, 'aria-current': props.selected ? 'true' : null } : props.name ? { role: 'img', 'aria-label': props.name, 'aria-current': props.selected ? 'true' : null } : null),
      h(Artwork, { title: props.title, className: 'bae-picturetile-art', round: props.round, radius: props.square ? 0 : artworkRadius }),
      chip ? h('em', { className: cx('bae-picturetile-chip', props.main && 'bae-picturetile-chip-main', props.platform && 'bae-picturetile-chip-' + props.platform) }, chip) : null);
  }

  // A person's field in the phone editor: the label with the source's pop-up at its end, then the value as text the person can't type into; `menu`, `sources`, `source`, `none`, `offline` and `discogsMenuNotice` as `MacSourceField`'s, and `discogsNotice` sets Discogs' data notice under the field, as the editor does after its last field that a source fills. On iOS the open pop-up is the field's own overlay, not a system menu, so VoiceOver reads it after the value.
  function sourceFieldPhone(p, props) {
    var sources = String(props.sources || '').split('|').filter(Boolean).map(function (s) { var at = s.indexOf(':'); return { name: at < 0 ? s : s.slice(0, at), value: at < 0 ? '' : s.slice(at + 1) }; });
    var menu = null;
    var line = props.menu === 'offline' ? props.offline : props.menu === 'unlinked' ? 'No linked record' : null;
    if (line) menu = h('div', { className: 'bae-pp-srcmenu', role: p.named ? null : 'menu' }, h('div', { className: 'bae-pp-srcmenu-off' }, line));
    else if (props.menu) menu = h('div', { className: 'bae-pp-srcmenu', role: p.named ? null : 'menu' }, sources.map(function (s) {
      var on = props.menu === 'loaded' && s.name === props.source;
      // Where rows are buttons (`named`, on iOS), a source that gives a value is one button whose label joins the source's name and its text.
      var gives = p.named && props.menu === 'loaded' && !!s.value;
      return h(gives ? 'button' : 'div', Object.assign({ key: s.name, className: cx('bae-pp-srcmenu-item', gives && 'bae-plainbtn bae-pp-srcmenu-btn', on && 'bae-pp-srcmenu-on', props.menu === 'loaded' && !s.value && 'bae-pp-srcmenu-none') }, gives ? { type: 'button', 'aria-label': (on ? '✓ ' : '') + s.name + ', ' + s.value } : { role: 'menuitem' }),
        h('b', null, (on ? '✓ ' : '') + s.name),
        props.menu === 'loading' || props.menu === 'busy' ? h('span', { className: 'bae-pp-srcmenu-wait' }, h(p.Spinner)) : h('span', null, s.value || props.none));
    }), props.menu === 'busy' ? h('div', { key: 'busy', className: 'bae-pp-srcmenu-off' }, 'MusicBrainz is busy. Waiting…') : null, props.menu === 'loaded' && props.discogsMenuNotice ? h('div', { key: 'notice', className: 'bae-pp-srcmenu-notice' }, phoneDiscogsDataNotice(p.platform, false, false, p.platform === 'ios' ? 'related' : 'field')) : null);
    var field = h('div', { className: cx('bae-pp-field', 'bae-pp-' + p.platform) },
      h('div', { className: 'bae-pp-field-top' }, h('span', null, props.label), h('button', { type: 'button', className: 'bae-plainbtn bae-pp-field-src', 'aria-haspopup': 'menu', 'aria-label': 'Source' }, props.source ? h('span', { className: 'bae-pp-field-src-name' }, props.source) : null, h(p.Chevron))),
      h('div', { className: 'bae-pp-field-value' }, props.value),
      menu);
    return props.discogsNotice ? h('div', { className: 'bae-pp-field-notice' }, field, phoneDiscogsDataNotice(p.platform, false, false, 'none')) : field;
  }

  // The kept pictures in a phone editor: the round tiles, then Browse sources… and Add picture… under them.
  function keptPicturesPhone(p, props, Tile) {
    var pics = list(props.pictures || '1'), main = Number(props.main || 1);
    return h('div', { className: 'bae-pp-kept' },
      h('div', { className: 'bae-pp-kept-tiles' }, pics.map(function (v, i) { return h(Tile, { key: i, title: props.title, variant: v === '1' ? null : v, round: true, size: 64, main: i + 1 === main }); })),
      h('div', { className: 'bae-pp-kept-buttons' }, h(p.Button, null, 'Browse sources…'), h(p.Button, null, 'Add picture…')));
  }

  // The names a person's credits print other than their own, in a phone editor: each name in a field with Remove, then the field that adds one.
  function otherNamesPhone(p, props) {
    return h('div', { className: 'bae-pp-names' },
      list(props.names).map(function (n) { return h('div', { key: n, className: 'bae-pp-names-row' }, h(p.TextField, { label: 'Other name', value: n }), h(p.Button, { destructive: p.platform === 'android' }, 'Remove')); }),
      h('div', { className: 'bae-pp-names-row' }, h(p.TextField, { label: 'Another name', value: props.value }), h(p.Button, { off: !props.value }, '+ Add')));
  }

  // The linked catalog records of a phone editor, as `MacLinkedRecords`.
  function linkedRecordsPhone(p, props) {
    return h('div', { className: cx('bae-pp-linked', 'bae-pp-' + p.platform) },
      h('div', { className: 'bae-pp-linked-row' },
        list(props.records).map(function (r) { var q = r.split(':'); return h('a', { key: q[0], className: 'bae-pp-linked-chip', role: 'link' }, h('b', null, q[0]), h('span', null, q[1]), h('i', { 'aria-hidden': true }, '↗')); }),
        props.add ? h('a', { className: 'bae-pp-linked-add', role: 'button' }, 'Link ' + props.add + '…') : null),
      h('div', { className: 'bae-pp-linked-fix' }, 'A wrong link comes from a release’s credit, to be fixed on Discogs or MusicBrainz.'));
  }

  // A label that opens a section of a phone editor (Pictures, Other names, Linked to), in tertiary text.
  function editSectionPhone(p, props) { return h('div', { className: cx('bae-pp-section', 'bae-pp-' + p.platform, props.language && 'bae-pp-section-lang') }, props.children || props.title); }
  function editBodyPhone(p, props) { return h('div', { className: cx('bae-pp-edit', 'bae-pp-' + p.platform) }, props.children); }
