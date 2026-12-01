  // ---- iOS search, queue and composers ----
  // A heading over a run of rows in a plain list, such as Albums on an artist's page or Side A on a record's.
  // `lead`: the heading of a list whose rows lead with a column (History's times), set in to the rows' covers.
  // `quiet` draws it in secondary text at the footnote's size, for a count over the list (2 pinned · 689 MB on this iPhone).
  // `count`: how many rows the section lists, after the title in tertiary text (a person's page counts its sections; no list row or page header shows a count). `seeAll`: a long section shows five rows and See all at the heading's end opens the whole list.
  function IosListHeading(props) {
    return h('div', { className: cx('bae-i-listhead', props.lead && 'bae-i-listhead-lead', props.quiet && 'bae-i-listhead-quiet', props.seeAll && 'bae-i-listhead-all') }, props.title,
      props.count != null ? h('span', { className: 'bae-i-listhead-n' }, props.count) : null,
      props.seeAll ? h('a', { className: 'bae-i-listhead-all-link', role: 'link' }, 'See all') : null);
  }

  // One row of a plain library list, one button that opens what it names, as VoiceOver reads it (its words joined), with its More beside it: Search's results, the artist and composer lists, the artist, composer and work pages' rows, a playlist's tracks. Its cover (or `covers` for a playlist's picture), its `title` over its `subtitle`, and `trailing` at its end; `noArt` drops the cover, `part` sets the row in from its work's row, as a movement under its work. `lead` hangs a marker in a column before the cover, right-aligned, as History's times; `who`, the person who played it, adds their picture before `trailing`. `menu` ends the row in More, named by `menu`'s words, for the row's actions; `dragging` lifts the row off the list while a long press moves it. `still` draws a row that opens nothing, as the head of an artist's, composer's or work's page and History's rows are: no button, its words plain text.
  function IosLibraryRow(props) {
    var tap = !props.still;
    return h('div', { className: cx('bae-i-librow', props.part && 'bae-i-librow-part', props.noArt && 'bae-i-librow-noart', props.lead && 'bae-i-librow-lead', props.dragging && 'bae-i-librow-dragging') },
      h('div', { className: 'bae-i-librow-tap', role: tap ? 'button' : null },
        props.lead ? h('span', { className: 'bae-i-librow-leadcol' }, props.lead) : null,
        props.noArt ? null : props.covers != null ? h(PlaylistPicture, { covers: props.covers, size: 'size-row-artwork-ios' }) : h(Artwork, { title: props.art || props.title, size: 'size-row-artwork-ios', radius: 'radius-artwork', missing: props.missing }),
        h('div', { className: 'bae-i-librow-text' }, h('div', { className: 'bae-i-librow-title' }, props.title), props.subtitle ? h('div', { className: 'bae-i-librow-sub' }, props.subtitle) : null),
        props.who ? h(Avatar, { name: props.who, size: 24 }) : null,
        props.trailing ? h('span', { className: 'bae-i-librow-trail' }, props.trailing) : null),
      props.menu ? h('button', { type: 'button', className: 'bae-i-barbtn bae-muted bae-i-librow-more', 'aria-label': typeof props.menu === 'string' ? props.menu : 'More' }, iosGlyph('ellipsis', 'icon-medium')) : null);
  }

  // A queue lane's heading: its `title`, Clear named for the lane it clears (`clear`, such as Clear playing from), and Shuffle, in the accent while on (`shuffle`).
  function IosQueueSection(props) {
    return h('div', { className: 'bae-i-queuehead' }, h('span', { className: 'bae-i-queuehead-title' }, props.title),
      props.clear ? h('button', { type: 'button', className: 'bae-i-btn bae-i-btn-plain', 'aria-label': props.clear }, 'Clear') : null,
      props.shuffle != null ? h('button', { type: 'button', className: cx('bae-i-barbtn', !props.shuffle && 'bae-muted'), 'aria-label': props.shuffle ? 'Turn off shuffle' : 'Shuffle' }, iosGlyph('shuffle', 'icon-medium')) : null);
  }

  // A track in the queue: its cover, its title (in the accent on the current track) over its artist and album, and its length. A swipe removes a queued track and a long press moves it, as iOS lists do, so the row draws no buttons for them. `dragging`: the row a finger has lifted to move, raised over the rows on the elevated fill.
  function IosQueueRow(props) {
    return h('div', { className: cx('bae-i-librow', props.dragging && 'bae-i-librow-dragging') }, h(Artwork, { title: props.album || props.title, size: 'size-row-artwork-ios', radius: 'radius-artwork' }),
      h('div', { className: 'bae-i-librow-text' }, h('div', { className: cx('bae-i-librow-title', props.current && 'bae-accent') }, props.title),
        h('div', { className: 'bae-i-librow-sub' }, props.current ? props.artist : props.artist + ' · ' + props.album)),
      props.current ? null : h('span', { className: 'bae-i-librow-trail' }, props.duration));
  }
