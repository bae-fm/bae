  // ---- iOS search, queue and composers ----
  // A heading over a run of rows in a plain list, such as Albums on an artist's page or Side A on a record's.
  function IosListHeading(props) { return h('div', { className: 'bae-i-listhead' }, props.title); }

  // One row of a plain library list: Search's results, the artist and composer lists, the artist, composer and work pages' rows. Its cover (or `covers` for a playlist's picture), its `title` over its `subtitle`, and `trailing` at its end; `noArt` drops the cover, `part` sets the row in from its work's row, as a movement under its work.
  function IosLibraryRow(props) {
    return h('div', { className: cx('bae-i-librow', props.part && 'bae-i-librow-part', props.noArt && 'bae-i-librow-noart') },
      props.noArt ? null : props.covers != null ? h(PlaylistPicture, { covers: props.covers, size: 'size-row-artwork-ios' }) : h(Artwork, { title: props.art || props.title, size: 'size-row-artwork-ios', radius: 'radius-artwork', missing: props.missing }),
      h('div', { className: 'bae-i-librow-text' }, h('div', { className: 'bae-i-librow-title' }, props.title), props.subtitle ? h('div', { className: 'bae-i-librow-sub' }, props.subtitle) : null),
      props.trailing ? h('span', { className: 'bae-i-librow-trail' }, props.trailing) : null);
  }

  // A queue lane's heading: its `title`, Clear named for the lane it clears (`clear`, such as Clear playing from), and Shuffle, in the accent while on (`shuffle`).
  function IosQueueSection(props) {
    return h('div', { className: 'bae-i-queuehead' }, h('span', { className: 'bae-i-queuehead-title' }, props.title),
      props.clear ? h('button', { type: 'button', className: 'bae-i-btn bae-i-btn-plain', 'aria-label': props.clear }, 'Clear') : null,
      props.shuffle != null ? h('button', { type: 'button', className: cx('bae-i-barbtn', !props.shuffle && 'bae-muted'), 'aria-label': props.shuffle ? 'Turn off shuffle' : 'Shuffle' }, iosGlyph('shuffle', 'icon-medium')) : null);
  }

  // A track in the queue: its cover, its title (in the accent on the current track) over its artist and album, and its length. A swipe removes a queued track and a long press moves it, as iOS lists do, so the row draws no buttons for them.
  function IosQueueRow(props) {
    return h('div', { className: 'bae-i-librow' }, h(Artwork, { title: props.album || props.title, size: 'size-row-artwork-ios', radius: 'radius-artwork' }),
      h('div', { className: 'bae-i-librow-text' }, h('div', { className: cx('bae-i-librow-title', props.current && 'bae-accent') }, props.title),
        h('div', { className: 'bae-i-librow-sub' }, props.current ? props.artist : props.artist + ' · ' + props.album)),
      props.current ? null : h('span', { className: 'bae-i-librow-trail' }, props.duration));
  }
