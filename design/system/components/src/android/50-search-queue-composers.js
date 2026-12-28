  // ---- Search ----
  // `count`: how many rows the section lists, after the title in tertiary text (a person's page counts its sections; no list row or page header shows a count). `inLibrary`: how many of them the library holds, on a person's page whose section also lists some it lacks (41, 24 in your library). `seeAll`: a long section shows five rows and See all at the heading's end opens the whole list.
  function AndroidSearchSection(props) {
    return h('div', { className: 'bae-a-searchsection' }, props.title,
      props.count != null ? h('span', { className: 'bae-a-searchsection-n' }, sectionCount(props)) : null,
      props.seeAll ? h('a', { className: 'bae-a-searchsection-all-link', role: 'link' }, 'See all') : null);
  }
  // One row of a library list: Search's results, the artist and composer lists, the composer and work pages' rows, and the musicians in an album page's credits. `round` draws the picture round, as a person's; `accent` draws the title in the accent, as a name in an album page's credits; `link` makes it a link that opens the page, as a musician's name is, which the app reads after the second line, so the markup does too. `notInLibrary` dims the cover and words of an album or work that the library lacks, on a person's page, and a screen reader says Not in your library after them; the row opens a page about it.
  function AndroidLibraryRow(props) {
    var title = h('div', { key: 't', className: cx('bae-a-librow-title', props.accent && 'bae-accent') }, props.link ? h('a', { className: 'bae-pd-link', role: 'link' }, props.title) : props.title);
    var sub = props.subtitle ? h('div', { key: 's', className: 'bae-a-librow-sub' }, props.subtitle) : null;
    return h('div', { className: cx('bae-a-librow', !props.noArt && 'bae-a-librow-pictured', props.part && 'bae-a-librow-part', props.inset && 'bae-a-librow-inset', props.notInLibrary && 'bae-row-not-in-library'), role: props.notInLibrary ? 'button' : null, 'aria-label': props.notInLibrary ? rowName([props.title, props.subtitle, props.trailing], true) : null },
      props.noArt ? null : props.covers != null ? h(PlaylistPicture, { covers: props.covers, size: 'size-android-row-artwork' }) : h(Artwork, { title: props.art || props.title, size: 'size-android-row-artwork', radius: 'radius-artwork', round: props.round, missing: props.missing, dimmed: props.notInLibrary }),
      h('div', { className: cx('bae-a-librow-text', props.link && 'bae-a-librow-linked') }, props.link ? [sub, title] : [title, sub]),
      props.trailing ? h('span', { className: 'bae-a-librow-trail' }, props.trailing) : null);
  }

  // ---- Queue and playback (Android) ----
  function AndroidSheet(props) {
    return h('div', { className: 'bae-a-scrim' }, h('div', { className: 'bae-a-sheet', role: 'dialog', 'aria-label': props.title || null, style: props.top != null ? { top: Number(props.top) } : null }, h('div', { className: 'bae-a-sheet-handle', role: 'button', 'aria-label': 'Drag handle' }), props.title ? h('h2', { className: 'bae-a-sheet-title' }, props.title) : null, props.note ? h('p', { className: 'bae-a-sheet-note' }, props.note) : null, props.children ? h('div', { className: 'bae-a-sheet-body' }, props.children) : null));
  }
  // A queue lane's heading; `clear` names its Clear button for the lane it clears (Clear up next, Clear playing from), as MacQueueSection's.
  function AndroidQueueSection(props) {
    return h('div', { className: 'bae-a-queuelabel' }, h('span', { className: 'bae-a-eyebrow', style: { paddingTop: 0, flex: 1 } }, props.title),
      props.clear ? h(AndroidButton, { kind: 'text', name: props.clear }, 'Clear') : null,
      props.shuffle != null ? h(AndroidIconButton, { icon: 'shuffle', label: props.shuffle ? 'Turn off shuffle' : 'Shuffle', size: 'medium', tone: props.shuffle ? 'accent' : 'muted' }) : null);
  }
  // A grey bar where text or a picture will be while it loads, as MacPlaceholderLine: `width` and `height` in dp, `radius` for a picture's corners (a bar's corners otherwise), `fixed` keeps its width in a row.
  function AndroidPlaceholderLine(props) { return placeholderLine(props); }
  // A queued track not loaded yet: the cover's tile and a bar for each of the row's three lines.
  function AndroidQueuePlaceholderRow() {
    return h('div', { className: 'bae-a-qrow' }, h(AndroidPlaceholderLine, { width: 48, height: 48, radius: 'radius-artwork', fixed: true }),
      h('div', { className: 'bae-a-qrow-text', style: { display: 'flex', flexDirection: 'column', gap: 'var(--space-compact)' } }, h(AndroidPlaceholderLine, { width: 160, height: 12 }), h(AndroidPlaceholderLine, { width: 100, height: 10 }), h(AndroidPlaceholderLine, { width: 120, height: 10 })));
  }
  function AndroidFullPlayer(props) {
    // The top bar: Collapse, and More, which opens the track's menu (`menu`, its actions as a comma list, drawn open under it). A track `removed` from the library has no menu.
    return h('div', { className: 'bae-a-fullplayer' },
      h('div', { className: 'bae-a-fp-bar' }, h(AndroidIconButton, { icon: 'down', label: 'Collapse' }),
        props.removed ? null : h(AndroidMoreMenu, { label: 'More', open: !!props.menu, items: props.menu })),
      h(Artwork, { title: props.album || props.title, radius: 'radius-cover', missing: props.noCover }),
      h('div', { className: 'bae-a-fp-title' }, props.title), h('div', { className: 'bae-a-fp-artist' }, props.artist),
      h(AndroidSeekBar, { large: true, elapsed: props.elapsed, duration: props.duration }),
      h(AndroidTransport, { large: true, playing: props.playing, waiting: props.waiting }),
      h('div', { className: 'bae-a-fp-repeat' }, h(AndroidIconButton, { icon: 'repeat', label: 'Repeat mode', tone: props.repeat ? 'accent' : 'muted' })),
      // `noVolume`, as the Mac bar's: a receiver that takes no volume from bae shows where its volume is set in place of the slider.
      props.noVolume ? h('div', { className: 'bae-a-fp-volume bae-a-fp-novolume' }, 'Volume is set on ' + props.noVolume)
        : h('div', { className: 'bae-a-fp-volume' }, h(AndroidIconButton, { icon: 'nowplaying', label: 'Mute', tone: 'muted' }), h(AndroidVolumeSlider, { value: props.volume })));
  }
  // The full player's volume bar, drawn as its seek line is: the level (`value`, 0 to 1, 0.7 unless given) filled in the accent, a gap, then the rest in the accent's tint, with the handle at the level.
  function AndroidVolumeSlider(props) {
    var pct = (props.value != null && props.value !== '' ? Number(props.value) : 0.7) * 100 + '%';
    return h('div', { className: 'bae-a-volume', role: 'slider', 'aria-label': 'Volume', 'aria-valuenow': Math.round(parseFloat(pct)), style: { '--level': pct } }, h('div'), h('span'));
  }
  function AndroidCastRow(props) {
    // `waiting` with no receiver: the list's own wait, a spinner named by its words (Looking for devices…) and the words beside it.
    if (props.waiting && !props.name) return h('div', { className: 'bae-a-castrow-wait' }, h(AndroidSpinner, { label: props.waiting }));
    // A receiver, in the picker and in the Playback settings alike: under its name its kind, or Playing for the one playing, which ends in Disconnect. Tapping any other plays on it. No separate "Playing on" row, and no check: the row says it. `menu` (the Playback settings) ends every row in ⋮ in place of Disconnect: Details… and, on the one playing, Disconnect; `menuOpen` draws that menu open under it.
    // `waiting` on a receiver: the words of a wait on it (Connecting…, or Accept on <the receiver>) in place of its kind, with a spinner at the row's end, before the ⋮ in the Playback settings.
    var icon = { cast: 'cast', airplay: 'speakerbox', upnp: 'tv' }[props.kind || 'cast'];
    return h('div', { className: 'bae-a-castrow' }, h(Glyph, { name: icon, size: 'large', className: cx('bae-a-castrow-icon', props.active ? 'bae-accent' : 'bae-muted') }),
      h('span', { className: 'bae-a-castrow-text' }, h('span', { className: 'bae-a-castrow-name' }, props.name), props.waiting ? h('span', { className: 'bae-a-castrow-kind' }, props.waiting) : h('span', { className: props.active ? 'bae-a-castrow-state' : 'bae-a-castrow-kind' }, props.active ? 'Playing' : CAST_KIND[props.kind || 'cast'])),
      props.waiting ? h(AndroidSpinner, { size: 20 }) : null,
      props.menu ? h(AndroidMoreMenu, { label: 'Options for ' + props.name, open: props.menuOpen, items: props.active ? 'Details…,Disconnect' : 'Details…' }) : props.active ? h(AndroidButton, { kind: 'text' }, 'Disconnect') : null);
  }
  function AndroidCheckbox(props) {
    // Material's checkbox strokes the check across its 20dp box.
    var check = props.on ? h('svg', { width: 20, height: 20, viewBox: '0 0 20 20', 'aria-hidden': true },
      h('path', { d: 'M4 10L8 14L16 6', fill: 'none', stroke: 'currentColor', strokeWidth: 2, strokeLinecap: 'square' })) : null;
    return h('div', { className: 'bae-a-checkrow', role: 'checkbox', 'aria-checked': !!props.on },
      h('span', { className: cx('bae-a-checkbox', props.on && 'bae-a-checkbox-on') }, check), h('span', null, props.label));
  }
