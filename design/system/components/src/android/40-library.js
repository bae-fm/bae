  // ---- Library and playback ----
  var AndroidSeekBar = SeekLine('bae-a');

  // ---- macOS library ----
  // The same on Android: the row's ⋮ (`tone` colours it), its menu under it when `open`, with no item pressed, as a tap opens it; `off` dims it while none of its actions can run.
  function AndroidMoreMenu(props) {
    var btn = h(AndroidIconButton, { icon: 'more', label: props.label || 'More', off: props.off, tone: props.tone, menu: true });
    if (!props.open) return btn;
    return h('span', { className: 'bae-a-moremenu' }, btn, h(AndroidMenu, { top: 44, right: 0 }, list(props.items).map(function (t, i) {
      return t === '-' ? h(AndroidMenuItem, { key: i, divider: true }) : h(AndroidMenuItem, { key: i }, t);
    })));
  }

  // A Material menu: `AndroidMenuItem`s, a "Sort by" style label, dividers.
  function AndroidMenu(props) {
    // A menu sizes to its items; `width` is a minimum only a board that needs one passes. `top` defaults to 56, under a top bar; a `top` of 0 stays 0.
    var style = props.bottom != null ? { position: 'absolute', bottom: Number(props.bottom) } : { position: 'absolute', top: props.top != null ? Number(props.top) : 56 };
    if (props.width != null) style.minWidth = Number(props.width);
    if (props.left != null) style.left = Number(props.left); else style.right = Number(props.right != null ? props.right : 8);
    return h('div', { className: 'bae-a-menu', role: 'menu', style: style }, props.children);
  }
  function AndroidMenuItem(props) {
    if (props.divider) return h('div', { className: 'bae-a-menu-divider', role: 'separator' });
    if (props.heading) return h('div', { className: 'bae-a-menu-heading' }, props.children);
    // `label`: the item's name for a screen reader when it shows a picture in place of words, such as a row of stars.
    return h('div', { className: cx('bae-a-menu-item', props.selected && 'bae-a-menu-item-on', props.pressed && 'bae-a-menu-item-pressed'), role: 'menuitem', 'aria-label': props.label },
      h('span', null, props.children),
      props.check != null ? h('span', { className: 'bae-a-menu-check', style: { opacity: props.check ? 1 : 0 } }, h(Material, { name: 'check', size: 'large' })) : null);
  }

  // ---- Android library ----

  function AndroidPlayPause(props) {
    // The button is the glyph and 8dp around it, which the waiting arc rings.
    var icon = props.size || 'large', box = 'calc(' + iconSize(icon, true) + ' + 16px)';
    return h('button', { type: 'button', className: 'bae-a-playpause', style: { width: box, height: box }, 'aria-label': props.playing || props.waiting ? 'Pause' : 'Play' },
      props.waiting ? h('svg', { className: 'bae-waitarc', style: { width: box, height: box }, viewBox: '0 0 48 48', 'aria-hidden': true }, h('path', { d: 'M24 1.25A22.75 22.75 0 0 1 46.75 24', fill: 'none', stroke: 'currentColor', strokeWidth: 2.5, strokeLinecap: 'round' })) : null,
      h(Glyph, { name: props.playing || props.waiting ? 'pause' : 'play', size: icon }));
  }

  // The playing track on Android: its cover beside its title and artist.
  function AndroidNowPlayingTrack(props) {
    // One button that opens the full player, named as TalkBack reads the merged track.
    return h('button', { type: 'button', className: 'bae-a-np-info', 'aria-label': props.artist ? 'Now playing, ' + props.title + ' by ' + props.artist : props.title }, h(Artwork, { title: props.album || props.title, size: 'size-android-bar-artwork', radius: 'radius-artwork', missing: props.noCover }),
      h('div', { className: 'bae-a-np-text', 'aria-hidden': true }, h('div', { className: 'bae-a-np-title' }, props.visibleTitle ?? props.title), h('div', { className: 'bae-a-np-sub' }, props.artist)));
  }

  // Previous, play and pause, next. `large` is the full player's: bigger buttons, spread across the sheet; `waiting` draws the arc around play while the track waits on storage.
  function AndroidTransport(props) {
    var large = !!props.large;
    return h('div', { className: cx('bae-a-transport', large && 'bae-a-transport-large') },
      h(AndroidIconButton, { box: large ? 56 : 40, size: large ? 'androidTransport' : null, icon: 'previous', label: 'Previous' }),
      h(AndroidPlayPause, { playing: props.playing, waiting: props.waiting, size: large ? 'androidTransportPlay' : null }),
      h(AndroidIconButton, { box: large ? 56 : 40, size: large ? 'androidTransport' : null, icon: 'next', label: 'Next' }));
  }

  function AndroidNowPlayingBar(props) {
    if (!props.title && !props.error) return null;
    return h('div', { className: 'bae-a-npbar' },
      h('div', { className: 'bae-a-np-row' },
        props.error ? h('div', { className: 'bae-a-np-info bae-a-np-error' }, props.error) : h(AndroidNowPlayingTrack, { title: props.title, visibleTitle: props.visibleTitle, artist: props.artist, album: props.album, noCover: props.noCover }),
        h(AndroidTransport, { playing: props.playing, waiting: props.waiting }),
        props.castOff ? null : h(AndroidIconButton, { box: 40, icon: 'cast', label: 'Play on…', tone: props.casting ? 'accent' : 'muted' }),
        h(AndroidIconButton, { box: 40, icon: 'queue', label: 'Queue' }),
        h(AndroidIconButton, { box: 40, icon: 'repeat', label: 'Repeat', tone: props.repeat ? 'accent' : 'muted' })),
      h(AndroidSeekBar, { held: props.held, elapsed: props.elapsed, duration: props.duration }));
  }

  // The library header while searching: Close search, and the search field, an editable text field holding what was typed (`search`) with its Clear search button. The field is the whole pill, as AndroidSearchBar.kt's BasicTextField takes its decoration box, and holds Clear search. While the field is empty the prompt shows as text under it, as the app draws its placeholder Text behind the field. Searching opens with the field focused, so the cursor stands after what was typed; the prompt also names the field, as Android names an empty field by the text its decoration box draws.
  function AndroidSearchBar(props) {
    const prompt = 'Search albums, tracks, composers, and works';
    return h('header', { className: 'bae-a-searchbar' }, h(AndroidIconButton, { icon: 'back', label: 'Close search' }),
      h('div', { className: 'bae-a-searchfield' },
        props.search ? null : h('span', { className: 'bae-a-search-prompt' }, prompt),
        h('input', { className: cx('bae-a-searchinput', props.search && 'bae-a-searchinput-clearable'), type: 'text', defaultValue: props.search || '', spellCheck: false, 'aria-label': props.search ? null : prompt }),
        h('span', { className: 'bae-a-searchcaret', 'aria-hidden': true }, h('span', null, props.search || '')),
        props.search ? h(AndroidInlineIconButton, { icon: 'close', label: 'Clear search' }) : null));
  }

  // The Activity button, by what the sync queue does (`state`): moving shows a ring filled as far as `progress`, or turns its arc without one, attention shows the warning mark, and paused (a queue held with nothing moving) shows a pause symbol so the hold can be seen. With nothing moving or held there is no button. Every state is one button named Activity, as Activity.kt's AndroidIconButton is; what it shows inside is drawing only.
  function AndroidActivityButton(props) {
    if (props.state === 'moving') return h('button', { type: 'button', className: 'bae-a-iconbtn', 'aria-label': 'Activity' }, h(AndroidProgressRing, { value: props.progress, turns: props.progress == null }));
    if (props.state === 'attention') return h(AndroidIconButton, { icon: 'warning', label: 'Activity', tone: 'warning' });
    if (props.state === 'paused') return h(AndroidIconButton, { icon: 'pause', label: 'Activity' });
    return null;
  }

  // The library's header: the view's title, which opens the view menu, then search, the Activity button (`sync`), ⋮ and the avatar; `collapsed` once the grid scrolls; `searching` swaps it for `AndroidSearchBar`.
  function AndroidLibraryHeader(props) {
    var collapsed = !!props.collapsed;
    if (props.searching) return h(AndroidSearchBar, { search: props.search });
    return h('header', { className: cx('bae-a-libheader', collapsed && 'bae-a-libheader-collapsed') },
      h('button', { type: 'button', 'aria-haspopup': 'menu', className: 'bae-a-libhead-title' }, h('span', null, props.view || 'Albums'), h(Glyph, { name: 'down', size: collapsed ? 'small' : 'medium', className: 'bae-a-libhead-chevron' })),
      h(AndroidIconButton, { icon: 'search', label: 'Search' }),
      h(AndroidActivityButton, { state: props.sync, progress: props.syncProgress }),
      h(AndroidIconButton, { icon: 'more', label: 'More options' }),
      // The person's picture, or initials, ends the bar and opens their menu: Add device, Invite someone, Playlists, History, Settings. `avatar`: their name (the boards' person is Ana); `avatarImage`: their picture.
      h('button', { type: 'button', 'aria-haspopup': 'menu', 'aria-label': 'Your menu', className: 'bae-a-iconbtn' }, h(Avatar, { name: props.avatar || 'Ana', image: props.avatarImage, size: 32, android: true })));
  }

  function AndroidLibraryScreen(props) {
    var split = splitOverlays(props.children);
    return h('div', { className: 'bae-a-screen bae-a-libscreen', style: { width: Number(props.width || 412), height: Number(props.height || 916) } },
      h(AndroidLibraryHeader, { view: props.view, collapsed: props.collapsed, searching: props.searching, search: props.search, sync: props.sync, syncProgress: props.syncProgress, avatar: props.avatar, avatarImage: props.avatarImage }),
      h('main', { className: 'bae-a-libbody' }, split.content),
      h(AndroidNowPlayingBar, { title: props.trackTitle, visibleTitle: props.trackVisibleTitle, artist: props.trackArtist, album: props.trackAlbum, noCover: props.trackNoCover, playing: props.playing, waiting: props.waiting, held: props.held, elapsed: props.elapsed, duration: props.duration, casting: props.casting, repeat: props.repeat, error: props.barError }),
      split.over);
  }

  // A page about one thing under its back bar. The page's content carries its own padding, as each page's list does in the app (the album's in `AndroidAlbumPageContent`).
  function AndroidDetailScreen(props) {
    var split = splitOverlays(props.children);
    return h('div', { className: 'bae-a-screen bae-a-libscreen', style: { width: Number(props.width || 412), height: Number(props.height || 916) } },
      h(AndroidTopBar, { backLabel: props.previous ? 'Back' : props.back ? 'Back to ' + props.back : 'Back to library', more: props.menu ? (props.menuLabel || 'Album options') : null, title: props.title, titlePicture: props.titlePicture, titleShape: props.titleShape, titleStrength: props.titleStrength, tint: props.tint }),
      h('main', { className: 'bae-a-libbody' }, split.content),
      h(AndroidNowPlayingBar, { title: props.trackTitle, artist: props.trackArtist, album: props.trackAlbum, noCover: props.trackNoCover, playing: props.playing, waiting: props.waiting, held: props.held, elapsed: props.elapsed, duration: props.duration, casting: props.casting, repeat: props.repeat }),
      split.over);
  }

  // The album page below its bar: its blocks (the header, the release's controls and the tracks) in a 16dp column, 8dp apart. The release's details (`AndroidReleaseDetails`) follow it across the screen's width.
  function AndroidAlbumPageContent(props) {
    return h('div', { className: 'bae-a-albumcontent' }, props.children);
  }

  function AndroidAlbumGrid(props) {
    return h('div', { className: 'bae-a-grid' }, props.children);
  }

  // An album's tile: one button that opens the album, named by its title and line, as TalkBack reads the merged tile. `unplayable`: only another device holds the album's files, so its cover and words show dimmed; the tile still opens the album.
  function AndroidAlbumTile(props) {
    return h('button', { type: 'button', className: cx('bae-plainbtn', 'bae-a-tile', props.unplayable && 'bae-tile-unplayable') },
      h(Artwork, { title: props.title, missing: props.noCover, radius: 'radius-cover', dimmed: props.unplayable }),
      h('div', { className: 'bae-a-tile-title' }, props.title),
      h('div', { className: 'bae-a-tile-line' }, props.line));
  }

  function AndroidArtistGroupHeading(props) {
    if (props.pinned) return h('div', { className: 'bae-a-artisthead-pinned' }, h(Artwork, { title: props.name, size: 32, round: true, missing: props.noImage }), h('div', { className: 'bae-a-artisthead-name' }, props.name));
    return h('div', { className: 'bae-a-artisthead' }, h(Artwork, { title: props.name, size: 'size-android-row-artwork', round: true, missing: props.noImage }),
      h('div', null, h('div', { className: 'bae-a-artisthead-name' }, props.name)));
  }

  // A track row's lead on Android: the track's number (`position`) or, in History, when it played (`time`); on the album page's current track Play, or the playing mark while it plays, in the accent colour. A screen reader names the playing mark Now playing and the Play mark Paused.
  function AndroidTrackLead(props) {
    if (props.time) return h('span', { className: 'bae-a-track-lead bae-a-track-lead-time' }, h('span', { className: 'bae-a-track-pos' }, props.time));
    return h('span', { className: 'bae-a-track-lead' }, props.current ? h(Glyph, { name: props.playing ? 'nowplaying' : 'play', size: 'large', className: 'bae-accent', label: props.playing ? 'Now playing' : 'Paused' }) : h('span', { className: 'bae-a-track-pos' }, props.position));
  }

  // The track row every Android track list draws, configured by place. Lead: `position` (the album page), `time` (History) or none. `cover` (the album's title) draws the cover, left out on the album page, whose header shows it; `noCover` draws the empty picture of an album with no cover. The credit line is `artist` and `album` joined by a middle dot. `who` ends History's row with the listener's avatar. `duration` ends the row, which has no options button and no drag handle: a long press opens the row's menu, and `menu` draws the row pressed with the menu open under it (`menuAbove`: over it), the actions as a comma list with "-" between groups. `dragging` lifts the row as the finger holds it.
  function AndroidTrackRow(props) {
    var line = [props.artist, props.album].filter(Boolean).join(', ');
    var listed = props.cover != null || props.noCover || props.time != null;
    return h('div', { className: cx('bae-a-track', listed && 'bae-a-track-listed', props.dragging && 'bae-a-track-dragging', props.menu && 'bae-a-track-pressed') },
      props.position != null || props.time != null ? h(AndroidTrackLead, { position: props.position, time: props.time, current: props.current && !listed, playing: props.playing }) : null,
      props.cover != null || props.noCover ? h(Artwork, { title: props.cover, size: 'size-android-row-artwork', radius: 'radius-artwork', missing: props.noCover }) : null,
      h('div', { className: 'bae-a-track-text' }, h('div', { className: cx('bae-a-track-title', props.current && 'bae-accent') }, props.title), line ? h('div', { className: 'bae-a-track-artist' }, line) : null),
      props.who ? h(Avatar, { name: props.who, size: 24, android: true }) : null,
      props.duration ? h('span', { className: 'bae-a-track-time' }, props.duration) : null,
      // No More button: a long press opens the row's menu at its trailing edge, under the row or (`menuAbove`) over it.
      props.menu ? h('span', { className: cx('bae-a-track-menu', props.menuAbove && 'bae-a-track-menu-above') }, h(AndroidMenu, props.menuAbove ? { bottom: 0, right: 0 } : { top: 0, right: 0 }, list(props.menu).map(function (t, i) {
        return t === '-' ? h(AndroidMenuItem, { key: i, divider: true }) : h(AndroidMenuItem, { key: i }, t);
      }))) : null);
  }

  function AndroidEyebrow(props) { return h('div', { className: 'bae-a-eyebrow' }, props.children); }

  // The album page's head, stacked and centred, so its buttons never move with the title's length: the 240dp cover (the picture `cover` names when the title is not the album's name), the title, then the artist and the year (" · " between them) and, once the person has rated the album, its rating read-only (`rating`; `ratingSystem` is the library's system for albums: `heart` ends the line in one filled heart at three stars or more and nothing below, `none` shows no rating). `release`, given when the album holds more than one release, names the release shown, as a small outlined `AndroidButton` with the down arrow after the year that opens a sheet of the album's releases; it wraps under the line, centred, when the line is long. Under them Play (the children) spans the page. `unplayable`: only another device holds the files, so the words Not on this device and an info button that opens a sheet naming the device stand in place of Play. The album's other actions are the items of the ⋮ in the top bar.
  function AndroidAlbumHeader(props) {
    var mark = albumMark(props.rating, props.ratingSystem, 12, 'bae-a-albumhead-mark');
    return h('div', { className: 'bae-a-albumhead' }, h(Artwork, { title: props.cover || props.title, size: 240, radius: 'radius-cover', missing: props.noCover }),
      h('div', { className: 'bae-a-albumhead-title' }, props.title),
      h('div', { className: 'bae-a-albumhead-byline' },
        h('span', { className: 'bae-a-albumhead-artist' }, props.artist, props.year ? ' · ' + props.year : null, mark),
        props.release ? h(AndroidButton, { kind: 'outlined', small: true, menu: true }, props.release) : null),
      h('div', { className: 'bae-a-albumhead-actions' },
        props.unplayable ? h('div', { className: 'bae-a-albumhead-unplayable' }, h('span', null, 'Not on this device'), h(AndroidIconButton, { icon: 'info', label: 'Show where it is', size: 'medium', tone: 'muted' })) : null,
        props.notInLibrary ? h('div', { className: 'bae-a-albumhead-unplayable' }, h('span', null, 'Not in your library')) : null,
        props.children));
  }

  // The album page's pin control for one release while a pin is under way or has failed, as AndroidDownloadControlContainer draws it: Queued to pin, with Cancel; Pinning with its bar and bytes and Cancel pinning; Waiting to pin, with the file it waits for on the computer that keeps the library (`reason`), Retry and Cancel pinning; Could not pin, with Details and Retry, and Cancel. Pin and Unpin are items of the album's ⋮ menu. Nothing says how many wait ahead or what holds the queue back.
  function AndroidPinControl(props) {
    var s = props.state || 'queued';
    function btn(text) { return h(AndroidButton, { kind: 'outlined' }, text); }
    var line = function (t) { return h('span', { className: 'bae-a-fineline' }, t); };
    var body =
      s === 'downloading' ? [h(AndroidProgress, { key: 'p', name: 'Pinning', value: Number(props.progress || 0.4) }), h('span', { key: 'b', className: 'bae-a-fine' }, 'Pinning · ' + (props.bytes || '120 MB of 300 MB')), h('div', { key: 'c' }, btn('Cancel pinning'))] :
      s === 'waiting' ? [h(AndroidNotice, { key: 'e', quiet: true, tone: 'warning', title: 'Waiting to pin', subtitle: props.reason, action: 'Retry' }), h('div', { key: 'r' }, btn('Cancel pinning'))] :
      s === 'failed' ? [h(AndroidNotice, { key: 'e', quiet: true, tone: 'danger', title: 'Could not pin', secondary: 'Details', action: 'Retry' }), h('div', { key: 'r' }, btn('Cancel'))] :
      h('div', { className: 'bae-a-dlrow' }, line('Queued to pin'), btn('Cancel'));
    return h('div', { className: 'bae-a-dl' }, body);
  }

  // The album page's upload line, as ReleaseUploadLine draws it: the phase core words, Queued to upload while the files wait; a missing original (`missing`) as a quiet warning notice naming it.
  function AndroidUploadLine(props) {
    return h('div', { className: 'bae-a-dl' }, h('span', { className: 'bae-a-fineline' }, props.phase || 'Queued to upload'),
      props.missing ? h(AndroidNotice, { quiet: true, tone: 'warning', title: props.missing + ' is missing', subtitle: 'Restore it to finish uploading.' }) : null);
  }
