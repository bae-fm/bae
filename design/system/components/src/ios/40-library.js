  // ---- iOS library ----
  // The playing track in a bar that floats over the foot of a library screen, as an iPhone's mini player does: its cover, title and artist, which open the full player, then play or pause and next, and a line along its foot filled as far as the track has played. The full player holds previous, Play on…, the queue and repeat. `error` stands in the track's place when bae could not read what plays; `waiting` turns a spinner in play's place while the track waits on storage. `casting`, the name of the receiver that plays the track, stands in the artist's place in the accent, after the Play on glyph. `behind`: a modal overlay covers the bar, which readers then skip.
  function IosNowPlayingBar(props) {
    if (!props.title && !props.error) return null;
    var total = seconds(props.duration), played = total ? Math.min(1, seconds(props.elapsed) / total) : 0;
    return h('div', { className: 'bae-i-npbar', 'aria-hidden': props.behind || null },
      h('div', { className: 'bae-i-np-row' },
        props.error ? h('div', { className: 'bae-i-np-info bae-i-np-error' }, props.error)
          : h('button', { type: 'button', className: 'bae-i-np-info', 'aria-label': props.artist ? 'Now playing, ' + props.title + ' by ' + props.artist : props.title },
            h(Artwork, { title: props.album || props.title, size: 'size-bar-artwork-ios', radius: 'radius-artwork', missing: props.noCover }),
            h('div', { className: 'bae-i-np-text', 'aria-hidden': true }, h('div', { className: 'bae-i-np-title' }, props.title),
              props.casting ? h('div', { className: 'bae-i-np-sub bae-i-np-casting' }, iosGlyph('airplay', 'icon-small'), h('span', null, props.casting)) : h('div', { className: 'bae-i-np-sub' }, props.artist))),
        h('button', { type: 'button', className: 'bae-i-np-btn', 'aria-label': props.playing || props.waiting ? 'Pause' : 'Play' },
          props.waiting ? null : iosGlyph(props.playing ? 'pause' : 'play', 'icon-large')),
        // The spinner is drawn over the play button and read between it and Next, as the app's layout reads it.
        props.waiting ? h('span', { className: 'bae-i-np-spin' }, h(IosSpinner)) : null,
        h('button', { type: 'button', className: 'bae-i-np-btn', 'aria-label': 'Next' }, iosGlyph('next', 'icon-large'))),
      props.error ? null : h('div', { className: 'bae-i-np-line', 'aria-hidden': true }, h('div', { className: 'bae-i-np-played', style: { width: (played * 100) + '%' } })));
  }

  // The Activity button in a library screen's bar, by what the sync queue does (`state`): moving shows a ring filled as far as `progress`, or turns its arc without one, attention shows the warning mark, and paused shows pause. `attention` adds the warning mark beside the ring or the pause while a problem needs the person, as the Android button draws them together. With nothing moving, held or wrong there is no button.
  function IosActivityButton(props) {
    var queue = props.state === 'moving' || props.state === 'paused' ? props.state : null;
    var attention = props.state === 'attention' || !!props.attention;
    if (!queue && !attention) return null;
    return h('button', { type: 'button', className: 'bae-i-barbtn bae-i-activity', 'aria-label': 'Activity' },
      queue === 'moving' ? h(IosProgressRing, { value: props.progress, turns: props.progress == null }) : queue === 'paused' ? iosGlyph('pause', 'icon-large') : null,
      attention ? h(StatusGlyph, { tone: 'warning', set: 'mac', size: tokenPoints('icon-large-ios'), weight: 'semibold' }) : null);
  }

  // Menus, alerts and sheets among a library screen's children draw over the whole screen.
  function iosLibraryOverlays(children) {
    var content = [], over = [];
    kids(children).forEach(function (c) {
      var t = inner(c) && inner(c).type;
      (t && (t.iosOverlay || t === IosMenu) ? over : content).push(c);
    });
    return { content: content, over: over, modal: iosModal(over) };
  }

  // The open Search field draws the caret over the start of the placeholder or after the typed text. Clear appears with typed text, and Cancel closes Search.
  function iosActiveSearch(search, behind) {
    var caret = h('span', { className: cx('bae-i-field-caret', !search && 'bae-i-field-caret-first'), 'aria-hidden': true });
    var prompt = 'Search albums, tracks, composers, and works';
    // As the app's field: a textbox named Search, whose value is what's typed; the prompt is drawing only, named as aria-placeholder.
    return h('header', { className: 'bae-i-navbar', 'aria-hidden': behind }, h('div', { className: 'bae-i-search-active' },
      h('div', { className: 'bae-i-searchfield bae-i-searchfield-active' }, iosGlyph('search', 'icon-medium'),
        h('span', { className: cx('bae-i-searchfield-text', search && 'bae-i-searchfield-value'), role: 'textbox', 'aria-label': 'Search', 'aria-placeholder': prompt },
          search ? null : caret,
          search || h('span', { className: 'bae-i-searchfield-prompt', 'aria-hidden': true }, prompt),
          search ? caret : null),
        search ? h('button', { type: 'button', className: 'bae-i-searchfield-clear', 'aria-label': 'Clear' }, iosGlyph('removefill', 'icon-medium')) : null),
      h(IosButton, { kind: 'plain' }, 'Cancel')));
  }

  // A library screen on an iPhone: the status bar; the bar with the Activity button (`sync`), More and the person's picture, which opens their menu; the view's name (`view`) as the large title, with the chevron of the menu that picks the view; the search button under it, which opens Search; the content; and the mini player over the foot. `collapsed`, once the content scrolls, puts the title in the bar and hides the search field. `searching` opens Search: the search field, with what the person typed (`search`), and Cancel take the bar's place, and the content is Search's. The field takes focus and opens the keyboard, as `keyboard` does for a field in a sheet over the screen, or `keyboard: 'digits'` with the number pad for a field of digits: the screen and its sheets fit above the keyboard, which covers the mini player; Search's content runs on under the keyboard, as the app's does. `dimmed` dims the whole screen, its bars, mini player, keyboard and home indicator included, under a long-pressed track row, which `IosTrackRow` raises over the dim with its menu.
  function IosLibraryScreen(props) {
    var split = iosLibraryOverlays(props.children);
    var collapsed = !!props.collapsed;
    var title = h('button', { type: 'button', 'aria-haspopup': 'menu', className: cx('bae-i-libtitle', collapsed ? 'bae-i-libtitle-inline' : 'bae-i-libtitle-large') },
      h('span', null, props.view || 'Albums'), iosGlyph('down', 'icon-small', { className: 'bae-i-libtitle-chevron' }));
    var header = props.searching ? iosActiveSearch(props.search, split.modal) : h('header', { className: 'bae-i-navbar', 'aria-hidden': split.modal },
        h('div', { className: 'bae-i-navbar-row' },
          h('span', { className: 'bae-i-navbar-spacer' }),
          collapsed ? title : null,
          h('span', { className: 'bae-i-navbar-trailing' },
            h(IosActivityButton, { state: props.sync, progress: props.syncProgress }),
            h('button', { type: 'button', 'aria-haspopup': 'menu', className: 'bae-i-barbtn', 'aria-label': 'More' }, iosGlyph('ellipsis', 'icon-large')),
            h('button', { type: 'button', 'aria-haspopup': 'menu', className: cx('bae-i-barbtn', props.avatarMenuOpen && 'bae-i-avatar-menu-open'), 'aria-label': 'Your menu' }, h(Avatar, { name: props.avatar || 'Ana', image: props.avatarImage, size: 32 })))),
        collapsed ? null : title,
        collapsed ? null : h('div', { className: 'bae-i-searchfield', role: 'button' }, iosGlyph('search', 'icon-medium'), h('span', null, 'Search albums, tracks, composers, and works')));
    var main = h('main', { className: 'bae-i-main bae-i-libbody', 'aria-hidden': split.modal }, split.content);
    var over = split.over.length ? split.over : null;
    var overKeyboard = split.over.length ? iosAboveKeyboard(split.over) : null;
    return h('div', { className: cx('bae-i-screen', props.dimmed && 'bae-i-screen-dimmed'), style: { width: Number(props.width || 402), height: Number(props.height || 874) } },
      iosStatusBar(),
      props.searching || props.keyboard
        ? h(React.Fragment, null, h('div', { className: 'bae-i-screen-above' }, header, main, overKeyboard), h(IosKeyboard, { digits: props.keyboard === 'digits', over: !!props.searching }))
        : h(React.Fragment, null, header, main,
          h(IosNowPlayingBar, { title: props.trackTitle, artist: props.trackArtist, album: props.trackAlbum, noCover: props.trackNoCover, playing: props.playing, waiting: props.waiting, elapsed: props.elapsed, duration: props.duration, casting: props.casting, error: props.barError, behind: split.modal }),
          h('div', { className: 'bae-i-home', 'aria-hidden': true }),
          over));
  }

  // `titlePicture`, `titleShape` and `titleStrength`: a page shows its subject's small picture (`titleShape`: round for a person, `cover` or `playlist` as each page's header draws it) and name in the bar as the header scrolls under it, at a strength (0 to 1) in step with how much of the header has gone, 1 once the picture and the name are wholly gone, on the same baseline as the back button's words.
  // A page about one thing, opened from the library: the bar with the back button, named by the screen it goes back to (`back`, Albums unless given), and More when the page has a menu (`menu`); the page's content; and the mini player over the foot. `keyboard` draws the keyboard up, with no mini player. `dimmed` dims the whole screen, its bars, mini player, keyboard and home indicator included, under a long-pressed track row, which `IosTrackRow` raises over the dim with its menu.
  function IosDetailScreen(props) {
    var split = iosLibraryOverlays(props.children);
    var more = props.menu ? h('button', { type: 'button', 'aria-haspopup': 'menu', className: 'bae-i-barbtn', 'aria-label': props.menuLabel || 'More' }, iosGlyph('ellipsis', 'icon-large')) : null;
    if (props.keyboard) return h(IosScreen, { back: props.back || 'Albums', trailing: more, keyboard: true, dimmed: props.dimmed, width: props.width, height: props.height }, props.children);
    return h('div', { className: cx('bae-i-screen', props.dimmed && 'bae-i-screen-dimmed'), style: { width: Number(props.width || 402), height: Number(props.height || 874) } },
      iosStatusBar(),
      h(IosNavBar, { back: props.back || 'Albums', title: props.title, titlePicture: props.titlePicture, titleShape: props.titleShape, titleStrength: props.titleStrength, trailing: more, behind: split.modal }),
      h('main', { className: cx('bae-i-main bae-i-libbody', props.scrolled && 'bae-i-main-foot'), 'aria-hidden': split.modal }, split.content),
      h(IosNowPlayingBar, { title: props.trackTitle, artist: props.trackArtist, album: props.trackAlbum, noCover: props.trackNoCover, playing: props.playing, waiting: props.waiting, elapsed: props.elapsed, duration: props.duration, casting: props.casting, error: props.barError, behind: split.modal }),
      h('div', { className: 'bae-i-home', 'aria-hidden': true }),
      split.over.length ? split.over : null);
  }

  // The albums in two columns, 16 points in from the screen's edges.
  function IosAlbumGrid(props) {
    return h('div', { className: 'bae-i-grid' }, props.children);
  }

  // An album's tile: one button that opens the album, its cover over its title and line. `unplayable`: only another device holds the album's files, so its cover and words show dimmed; the tile still opens the album.
  function IosAlbumTile(props) {
    return h('button', { type: 'button', className: cx('bae-plainbtn', 'bae-i-tile', props.unplayable && 'bae-tile-unplayable'), 'aria-label': props.title + ', ' + props.line },
      h(Artwork, { title: props.title, missing: props.noCover, radius: 'radius-cover', dimmed: props.unplayable }),
      h('div', { className: 'bae-i-tile-title' }, props.title),
      h('div', { className: 'bae-i-tile-line' }, props.line));
  }

  // An artist's heading across the grouped grid: the artist's round picture and name. `pinned`: the heading the grid holds under the bar while that artist's albums scroll, smaller and on the screen's colour; like the full heading it opens the artist.
  function IosArtistGroupHeading(props) {
    if (props.pinned) return h('div', { className: 'bae-i-artisthead-pinned', role: 'button', 'aria-label': props.name }, h(Artwork, { title: props.name, size: 32, round: true, missing: props.noImage }), h('div', { className: 'bae-i-artisthead-name' }, props.name));
    return h('div', { className: 'bae-i-artisthead', role: 'button', 'aria-label': props.name }, h(Artwork, { title: props.name, size: 'size-row-artwork-ios', round: true, missing: props.noImage }),
      h('div', null, h('div', { className: 'bae-i-artisthead-name' }, props.name)));
  }

  // A track row's lead on the album page: the track's number, or on the current track the speaker while it plays and play while it is paused.
  function IosTrackLead(props) {
    return h('span', { className: 'bae-i-track-lead' }, props.current
      ? iosGlyph(props.playing ? 'speaker' : 'play', 'icon-medium', { className: 'bae-accent' })
      : h('span', { className: 'bae-i-track-pos' }, props.position));
  }

  // The one track menu: Play, Play next, Add to queue, Add to playlist…, Credits, then Go to album everywhere but the album page (`goToAlbum`), then the list's own removal (`remove`, such as Remove from playlist) in red under a divider. `playing` leaves Play out, for the track the full player plays. `context` draws it as the context menu a long press opens (`IosMenu`). `place` positions it; by default it opens under a More button, 11 points in from the button's end, which is 27 points in from the screen's side, as iOS opens a menu there.
  function iosTrackMenu(o) {
    var place = o.place || { top: tokenPoints('size-hit-target-ios'), right: 11 };
    return h(IosMenu, Object.assign({ context: o.context }, place),
      o.playing ? null : h(IosMenuItem, { key: 'p', context: o.context }, 'Play'),
      h(IosMenuItem, { key: 'n', context: o.context }, 'Play next'),
      h(IosMenuItem, { key: 'q', context: o.context }, 'Add to queue'),
      h(IosMenuItem, { key: 'l', context: o.context }, 'Add to playlist\u2026'),
      h(IosMenuItem, { key: 'c', context: o.context }, 'Credits'),
      o.goToAlbum ? h(IosMenuItem, { key: 'a', context: o.context }, 'Go to album') : null,
      o.remove ? h(IosMenuItem, { key: 'd', divider: true }) : null,
      o.remove ? h(IosMenuItem, { key: 'r', context: o.context, destructive: true }, o.remove) : null);
  }

  // A track's More: the ellipsis at `size` in the button's class, which VoiceOver names `label`, and the track menu (`iosTrackMenu`, given `menu`) under it while `open`; `menu.hideTrigger` hides the button from the accessibility tree while it is open, as the system hides the screen behind a menu.
  function iosTrackMore(label, className, size, open, menu) {
    var btn = h('button', { type: 'button', className: className, 'aria-label': label, 'aria-haspopup': 'menu', 'aria-hidden': open && menu && menu.hideTrigger ? true : null }, iosGlyph('ellipsis', size));
    return open ? h('span', { className: 'bae-i-moremenu' }, btn, iosTrackMenu(menu)) : btn;
  }

  // The row every iOS track list draws, configured by place: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings. One button plays or opens the track, as VoiceOver reads it, its words joined. The row has no More button: a long press opens the track menu (`menu` draws the row pressed with the menu open under it, and `menu: 'above'` over it, for a row near the screen's foot; `remove` adds the list's removal). iOS draws the open menu as a context menu, and VoiceOver reaches only the menu while it is open.
  // The album page gives `position`: the lead is the track's number, or on the current track the speaker while it plays and play while it is paused, and the line under the title is the artist when it differs from the album's. Every other list gives no `position`: the album's cover (`album`) leads the row, set after the time it played in History (`time`), and the line under the title is the artist and the album joined by a comma. `current` draws the playing track's title in the accent. `who` adds the picture of the person who played it, before the length. `dragging` lifts the row off the list while a long press moves it. `still` draws a row that plays nothing, as a track of an album that the library lacks: no button, its words plain text.
  function IosTrackRow(props) {
    var albumPage = props.position != null;
    var line = [props.artist, albumPage ? null : props.album].filter(Boolean).join(', ');
    var lead = albumPage ? (props.current ? (props.playing ? 'Now playing' : 'Paused') : props.position) : props.time;
    var menuRef = React.useRef(null);
    useModalMenu(menuRef, !!props.menu);
    return h('div', { className: cx('bae-i-track', !albumPage && 'bae-i-track-listed', props.time && 'bae-i-track-timed', props.dragging && 'bae-i-track-dragging', props.menu && 'bae-i-track-pressed') },
      h('div', { className: 'bae-i-track-tap', role: props.still ? null : 'button', 'aria-label': props.still ? null : [lead, props.title, line, props.who, props.duration].filter(Boolean).join(', ') },
        albumPage ? h(IosTrackLead, { position: props.position, current: props.current, playing: props.playing })
          : props.time ? h('span', { className: 'bae-i-track-timecol' }, props.time) : null,
        albumPage ? null : h(Artwork, { title: props.album || props.title, size: 'size-row-artwork-ios', radius: 'radius-artwork', missing: props.noCover }),
        h('div', { className: 'bae-i-track-text' },
          h('div', { className: cx('bae-i-track-title', props.current && 'bae-accent') }, props.title),
          line ? h('div', { className: 'bae-i-track-sub' }, line) : null),
        props.who ? h(Avatar, { name: props.who, size: 24 }) : null,
        props.duration ? h('span', { className: 'bae-i-track-time' }, props.duration) : null),
      // No More button: a long press highlights the row over the dimmed screen and opens its menu under it, or over it near the foot.
      props.menu ? h('span', { className: cx('bae-i-track-menu', props.menu === 'above' && 'bae-i-track-menu-above'), ref: menuRef }, iosTrackMenu({ context: true, goToAlbum: !albumPage, remove: props.remove, place: props.menu === 'above' ? { bottom: 0, right: 0 } : { top: 0, right: 0 } })) : null);
  }

  // The album page's head, stacked and centred, so its buttons never move with the title's length: the 240-point cover (a button that opens the gallery, but not on the page of an album that the library lacks, `notInLibrary`), the title, then the artist and the year (" · " between them) with the rating after them (`rating`, `ratingSystem`). `release`, given when the album holds more than one release, names the release shown, as a tinted `IosPullDownButton` after the year that opens the menu of the album's releases; it wraps under the line, centred, when the line is long. Under them Play (the children, a `large` IosButton) spans the page. The album's other actions are in the bar's More menu. `unplayable`: only another device holds the files, so Not on this device and the button that names the device stand where Play stood.
  function IosAlbumHeader(props) {
    var artist = useIosTruncatedTextWidth();
    var mark = albumMark(props.rating, props.ratingSystem, 13, 'bae-i-albumhead-mark', 'ios');
    return h('div', { className: 'bae-i-albumhead' },
      h('div', { className: 'bae-i-albumhead-cover', role: props.noCover || props.notInLibrary ? null : 'button', 'aria-label': props.noCover || props.notInLibrary ? null : props.title }, h(Artwork, { title: props.title, seed: props.album, size: 240, radius: 'radius-cover', missing: props.noCover })),
      h('div', { className: 'bae-i-albumhead-title' }, props.title),
      h('div', { className: 'bae-i-albumhead-byline' },
        h('div', { className: 'bae-i-albumhead-artist-line' },
          h('span', { className: 'bae-i-albumhead-artist', ref: artist }, props.artist),
          props.year ? h('span', { className: 'bae-i-albumhead-year' }, ' · ' + props.year) : null, mark),
        props.release ? h(IosPullDownButton, { tinted: true }, props.release) : null),
      h('div', { className: 'bae-i-albumhead-actions' },
        props.unplayable ? h('div', { className: 'bae-i-albumhead-unplayable' }, h('span', null, 'Not on this device'),
          h('button', { type: 'button', className: 'bae-i-barbtn', 'aria-label': 'Show where it is' }, h(StatusGlyph, { tone: 'info', set: 'mac', size: tokenPoints('icon-medium-ios'), weight: 'regular' }))) : null,
        props.notInLibrary ? h('div', { className: 'bae-i-albumhead-unplayable' }, h('span', null, 'Not in your library')) : null,
        props.children));
  }

  // A screen with nothing to show: its one sentence (`title`) centred in what's left of the screen, and its actions (the children) under it. `inSheet` centres it in a sheet's height, as iOS does.
  function IosContentUnavailable(props) {
    var actions = kids(props.children);
    return h('div', { className: cx('bae-i-cu', props.inSheet && 'bae-i-cu-in-sheet') }, h('div', { className: 'bae-i-cu-title' }, props.title), actions.length ? h('div', { className: 'bae-i-cu-actions' }, actions) : null);
  }
