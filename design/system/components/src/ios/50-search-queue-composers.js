  // ---- iOS search, queue and composers ----
  // A heading over a run of rows in a plain list, such as Albums on an artist's page or Side A on a record's.
  // `lead`: the heading of a list whose rows lead with a column (History's times), set in to the rows' covers.
  // `quiet` draws it in secondary text at the footnote's size, for a count over the list (2 pinned · 689 MB on this iPhone).
  // `count`: how many rows the section lists, after the title in tertiary text (a person's page counts its sections; no list row or page header shows a count); the title and the count are separate texts, which VoiceOver reads as one, "Works, 2". `inLibrary`: how many of them the library holds, on a person's page whose section also lists some it lacks (41, 24 in your library). `seeAll`: a long section shows five rows and See all at the heading's end opens the whole list.
  function IosListHeading(props) {
    return h('div', { className: cx('bae-i-listhead', props.lead && 'bae-i-listhead-lead', props.quiet && 'bae-i-listhead-quiet') }, props.title,
      props.count != null ? h('span', { className: 'bae-i-listhead-n' }, sectionCount(props)) : null,
      props.seeAll ? h('a', { className: 'bae-i-listhead-all-link', role: 'button' }, 'See all') : null);
  }

  // One row of a plain library list, one button that opens what it names, as VoiceOver reads it (its words joined): Search's albums, artists and works, the artist and composer lists, the artist, composer and work pages' rows, the Playlists list. Its cover (or `covers` for a playlist's picture), its `title` over its `subtitle`, and `trailing` at its end; `round` draws the cover as a person's round picture, as the artist and composer lists do; `noArt` drops the cover, `part` sets the row in from its work's row, as a movement under its work. `still` draws a row that opens nothing, as the head of an artist's, composer's or work's page is: no button, its words plain text. `accent` draws the title in the accent, as a name in an album page's credits that opens its page. `notInLibrary` dims the cover and words of an album or work that the library lacks, on a person's page, and a screen reader says Not in your library after them; with `still`, the words stay plain texts and the screen reader says Not in your library after the last. A track's row is `IosTrackRow`.
  function IosLibraryRow(props) {
    var lacked = props.notInLibrary && props.still;
    return h('div', { className: cx('bae-i-librow', props.part && 'bae-i-librow-part', props.noArt && 'bae-i-librow-noart', props.notInLibrary && 'bae-row-not-in-library'), role: props.still ? null : 'button', 'aria-label': props.notInLibrary && !lacked ? rowName([props.title, props.subtitle, props.trailing], true) : null },
      props.noArt ? null : props.covers != null ? h(PlaylistPicture, { covers: props.covers, size: 'size-row-artwork-ios' }) : h(Artwork, { title: props.art || props.title, size: 'size-row-artwork-ios', radius: 'radius-artwork', round: props.round, missing: props.missing, dimmed: props.notInLibrary }),
      h('div', { className: 'bae-i-librow-text' }, h('div', { className: cx('bae-i-librow-title', props.accent && 'bae-accent'), 'aria-label': lacked && !props.subtitle ? rowName([props.title], true) : null }, props.title), props.subtitle ? h('div', { className: 'bae-i-librow-sub', 'aria-label': lacked ? rowName([props.subtitle], true) : null }, props.subtitle) : null),
      props.trailing ? h('span', { className: 'bae-i-librow-trail' }, props.trailing) : null);
  }

  // A queue lane's heading: its `title`, Clear named for the lane it clears (`clear`, such as Clear playing from), and Shuffle, in the accent while on (`shuffle`).
  function IosQueueSection(props) {
    return h('div', { className: 'bae-i-queuehead' }, h('span', { className: 'bae-i-queuehead-title' }, props.title),
      props.clear ? h('button', { type: 'button', className: 'bae-i-btn bae-i-btn-plain', 'aria-label': props.clear }, 'Clear') : null,
      props.shuffle != null ? h('button', { type: 'button', className: cx('bae-i-barbtn', !props.shuffle && 'bae-muted'), 'aria-label': props.shuffle ? 'Turn off shuffle' : 'Shuffle' }, iosGlyph('shuffle', 'icon-medium')) : null);
  }
