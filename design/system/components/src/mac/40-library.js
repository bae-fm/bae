  // ---- Library and playback ----
  // `fixed`: the window keeps its size, so Maximize is off.
  function windowButtons(P, inactive, maximized, fixed) {
    var zoom = maximized ? ['Restore', 'restore'] : ['Maximize', 'maximize'];
    return h('div', { className: 'bae-g-window-buttons' }, [['Minimize', 'minimize'], zoom, ['Close', 'close']].map(function (button) {
      var label = button[0];
      return h(P.IconButton, { key: label, icon: button[1], size: 'medium', label: label, faint: inactive, off: fixed && button === zoom });
    }));
  }
  // The library and playback components that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopLibrary(P) {
    var SeekBar = SeekLine('bae-m');
    function IconButton(props) {
      var boxed = props.boxed && !props.overlay;
      return h('button', {
        type: 'button',
        disabled: props.off ? true : null,
        className: cx('bae-m-iconbtn', props.active && 'bae-m-iconbtn-on', props.faint && 'bae-m-iconbtn-faint', props.destructive && 'bae-m-iconbtn-destructive', props.small && 'bae-m-iconbtn-small',
          props.overlay && 'bae-m-iconbtn-overlay', boxed && 'bae-m-iconbtn-boxed',
          boxed && props.hover && !props.off && 'bae-m-iconbtn-boxed-hover', props.off && 'bae-off', P.face && props.focused && 'bae-m-iconbtn-focused'),
        'aria-label': props.label || props.icon,
        'aria-haspopup': props.menu ? 'menu' : null,
        'aria-expanded': props.menu ? !!(props.expanded ?? props.active) : null,
        title: props.help || props.label
      },
        h(Glyph, { set: P.glyphs, name: props.icon, size: props.size || 'large' }));
    }
    // A row's ⋯ button with the row's actions in its menu: a row offers its actions here, not as a button of each. `open` draws the menu under it, the button as it is while closed, as AppKit leaves a menu's button, `items` its entries ("-" for a line between groups), `highlighted` the one under the pointer; `off` dims it while none of its actions can run. `boxed` fills it as a push button, for a page's header; `overlay` makes it a round button on a dark fill, for a place on a cover. `focused`, on Windows and Linux, draws the accent's focus ring while the button has keyboard focus.
    function MoreMenu(props) {
      var btn = h(P.IconButton, { icon: 'ellipsis', size: 'medium', label: props.label || 'More', menu: true,
        expanded: !!props.open, off: props.off, boxed: props.boxed, overlay: props.overlay, focused: props.focused });
      if (!props.open) return btn;
      return h('span', { className: 'bae-m-moremenu' }, btn, h('div', { className: 'bae-m-moremenu-pop' }, h(P.Menu, null, list(props.items).map(function (t, i) {
        return t === '-' ? h(P.MenuItem, { key: i, divider: true }) : h(P.MenuItem, { key: i, highlighted: t === props.highlighted }, t);
      }))));
    }
    function PlayPause(props) {
      // A button named by what it does, as the app's.
      var button = h('button', { type: 'button', className: 'bae-m-playpause', 'aria-label': props.playing ? 'Pause' : 'Play' },
        h(Glyph, { set: P.glyphs, name: props.playing ? 'pause' : 'play', size: 'large' }));
      if (!props.waiting) return button;
      // While the track waits on storage, the arc turns over the button: a progress indicator of its own beside it, which VoiceOver reads as Downloading the track… before the button, as the app's overlay.
      return h('span', { className: 'bae-m-playpause-wait' },
        h('svg', { className: 'bae-waitarc', width: 48, height: 48, viewBox: '0 0 48 48', role: 'progressbar', 'aria-label': 'Downloading the track…' }, h('path', { d: 'M24 1.25A22.75 22.75 0 0 1 46.75 24', fill: 'none', stroke: 'currentColor', strokeWidth: 2.5, strokeLinecap: 'round' })),
        button);
    }
    // Shuffle, previous, play and pause, next, repeat; `shuffle` and `repeat` light theirs while on, `waiting` draws the arc around play while the track waits on storage.
    function Transport(props) {
      return h('div', { className: 'bae-m-transport' },
        h(P.IconButton, { icon: 'shuffle', label: props.shuffle ? 'Turn off shuffle' : 'Shuffle', active: props.shuffle }),
        h(P.IconButton, { icon: 'previous', label: 'Previous' }),
        h(P.PlayPause, { playing: props.playing, waiting: props.waiting }),
        h(P.IconButton, { icon: 'next', label: 'Next' }),
        h(P.IconButton, { icon: 'repeat', label: 'Repeat', active: props.repeat }));
    }
    // Mute and the volume slider, filled to `volume` (0 to 1). `muted` changes the button without moving the slider. `noVolume` names the receiver that sets its own volume.
    function VolumeSlider(props) {
      if (props.noVolume) return h('span', { className: 'bae-m-np-novolume' }, 'Volume is set on ' + props.noVolume);
      var volume = props.volume == null ? 0.7 : Number(props.volume);
      var percent = volume * 100;
      var icon = 'speaker';
      if (props.muted || volume === 0) icon = 'speakerSlash';
      else if (volume <= 0.55) icon = 'speakerWave1';
      return h('div', { className: 'bae-m-volumeslider' },
        h(P.IconButton, { icon: icon, label: props.muted ? 'Unmute' : 'Mute' }),
        h('div', { className: 'bae-m-volume', role: 'slider', 'aria-label': 'Volume', 'aria-valuenow': Math.round(percent) }, h('div', { style: { width: percent + '%' } })));
    }
    function NowPlayingBar(props) {
      var none = !props.title;
      return h('div', { className: 'bae-m-npbar' },
        // The playing track: one button, its cover beside its title and artist, named as VoiceOver reads the merged track.
        // `error`, when bae can't read what plays, stands in the track's place with its causes behind Details.
        h('div', { className: 'bae-m-np-left' }, props.error ? h('div', { style: { width: '100%' } }, h(P.Notice, { tone: 'danger', title: props.error, secondary: 'Details', buttons: 'below' })) : none ? null : h('button', { type: 'button', className: 'bae-plainbtn bae-m-nptrack', 'aria-label': props.artist ? 'Now playing, ' + props.title + ' by ' + props.artist : props.title },
          h(Artwork, { title: props.album || props.title, size: 'size-bar-artwork', radius: 'radius-artwork', shadow: 'bar', missing: props.noCover }),
          h('div', { className: 'bae-m-np-text', 'aria-hidden': true }, h('div', { className: 'bae-m-np-title' }, props.title), h('div', { className: 'bae-m-np-sub' }, props.artist)))),
        h('div', { className: 'bae-m-np-center' },
          h(P.Transport, { playing: props.playing, waiting: props.waiting, shuffle: props.shuffle, repeat: props.repeat }),
          h(P.SeekBar, { held: props.held, elapsed: props.elapsed, duration: props.duration, off: none })),
        h('div', { className: 'bae-m-np-right' },
          h(P.IconButton, { icon: props.casting ? 'castfill' : 'cast', label: 'Play on…', help: props.casting ? 'Playing on ' + props.casting : null, active: !!props.casting }),
          h(P.IconButton, { icon: 'queue', label: 'Queue', active: props.queueOpen }),
          h(P.VolumeSlider, { volume: props.volume, muted: props.muted, noVolume: props.noVolume })));
    }
    // Library and Import, the main window's two sections; `section` is the one showing.
    function SectionTabs(props) {
      var section = props.section || 'Library';
      return h('div', { className: 'bae-m-sections', role: 'tablist' }, ['Library', 'Import'].map(function (s) {
        return h('span', { key: s, role: 'tab', 'aria-selected': s === section, className: cx('bae-m-section-tab', s === section && 'bae-m-section-tab-on') }, s);
      }));
    }
    // The title bar's Activity button, by what the sync queue does (`state`): moving shows a ring filled as far as `progress`, or turns its arc without one, attention shows the warning mark, and paused (a queue held, Paused or Waiting for network, with nothing moving) shows a pause symbol so the hold can be seen. With nothing moving or held there is no button.
    function ActivityButton(props) {
      // Every state is one button named Activity, as VoiceOver reads it in the app; what it shows inside is drawing only.
      if (props.state === 'moving') return h('button', { type: 'button', className: 'bae-m-iconbtn', title: 'Activity', 'aria-label': 'Activity' }, h('span', { 'aria-hidden': true, style: { display: 'flex' } }, h(P.ProgressRing, { value: props.progress, turns: props.progress == null })));
      if (props.state === 'attention') return h('button', { type: 'button', className: 'bae-m-iconbtn', title: 'Activity', 'aria-label': 'Activity' }, h(StatusGlyph, { tone: 'warning', set: P.glyphs, size: 'large', weight: 'medium' }));
      if (props.state === 'paused') return h(P.IconButton, { icon: 'pause', label: 'Activity' });
      return null;
    }
    // The person's picture, or initials, that opens their menu: Add device…, Invite someone… (or Set up a cloud home…), Playlists, History, Settings…. `name`: their name (the boards' person is Ana); `image`: their picture.
    function AvatarButton(props) {
      return h('button', { type: 'button', 'aria-haspopup': 'menu', 'aria-label': 'Your menu', className: 'bae-m-iconbtn bae-m-avatarbtn' }, h(Avatar, { name: props.name || 'Ana', image: props.image, size: 22, set: P.glyphs }));
    }
    // The main window's title bar: the section tabs in the middle, then the search field, the Activity button (`sync`) and the avatar at the end. Back is never here: the Library's heading draws it (`MacLibraryHeading`'s `back`).
    // On Windows and Linux the app draws the window's own buttons, Minimize, Maximize and Close, after the avatar at the top right, as Windows and most Linux desktops place them; `inactive` draws them in tertiary text, as Windows greys them while the window is not active. macOS draws its traffic lights at the window's top left instead (MainWindow).
    function TitleBar(props) {
      return h('header', { className: 'bae-m-titlebar' },
        h('div', { className: 'bae-m-titlebar-center' }, h(P.SectionTabs, { section: props.section })),
        h('div', { className: 'bae-m-titlebar-trail' },
          h(P.SearchField, { value: props.search, focused: props.searchFocused }),
          h(P.ActivityButton, { state: props.sync, progress: props.syncProgress }),
          h(P.AvatarButton, { name: props.avatar, image: props.avatarImage }),
          P.windowControls === 'buttons' ? windowButtons(P, props.inactive) : null));
    }
    // The main window's frame, its own as in the app (MainWindowChrome): the rounded window with the traffic lights on macOS, the title bar over the library or Import and the side pane, then the now playing bar; on Windows and Linux the menu bar is under the title bar. `inactive`: the window is not the active one, which greys the window's controls.
    function MainWindow(props) {
      var isType = function (c, t) { var p = inner(c); return p && p.type === t; };
      var all = kids(props.children);
      var pane = all.filter(function (c) { return isType(c, P.SidePane); });
      var pause = all.filter(function (c) { return isType(c, P.SidePause); });
      // Windows and Linux read the lightbox after the now playing bar, which it covers.
      var over = P.windowControls === 'buttons' ? all.filter(function (c) { return isType(c, P.Lightbox); }) : [];
      var content = all.filter(function (c) { return !isType(c, P.SidePane) && !isType(c, P.SidePause) && over.indexOf(c) < 0; });
      // On macOS the side-pause card disables the controls behind it and hides them from VoiceOver. On Windows and Linux they stay in the window's tree, as under an alert.
      var behind = function (key, child) {
        if (pause.length && P.windowControls === 'lights') return h('fieldset', { key: key, style: { display: 'contents' }, disabled: true, 'aria-hidden': true }, child);
        return h('div', { key: key, style: { display: 'contents' } }, child);
      };
      return h('div', { className: 'bae-m-mainwin', style: { width: Number(props.width || 1200), height: Number(props.height || 760), flex: 'none' } }, P.windowControls === 'lights' ? macLights(false, props.inactive) : null,
        behind('bar', h(P.TitleBar, { inactive: props.inactive, section: props.section, search: props.search, searchFocused: props.searchFocused, sync: props.sync, syncProgress: props.syncProgress, avatar: props.avatar, avatarImage: props.avatarImage })),
        P.MenuBar ? behind('menu', h(P.MenuBar, null)) : null,
        behind('body', h('div', { className: 'bae-m-main-body' }, h('div', { className: 'bae-m-main-content' }, content), pane)),
        behind('player', h(P.NowPlayingBar, { title: props.trackTitle, artist: props.trackArtist, album: props.trackAlbum, noCover: props.trackNoCover, playing: props.playing, waiting: props.waiting, held: props.held, elapsed: props.elapsed, duration: props.duration, shuffle: props.shuffle, repeat: props.repeat, casting: props.casting, noVolume: props.noVolume, queueOpen: props.queueOpen })),
        over,
        pause);
    }
    // The Library's heading, above what the Library shows. `view`: the view's name, a menu of the library's views (Albums, Artists, Composers), 46pt at the top and 22pt once scrolled (`collapsed`), with the sort controls as children on the right. `back`: Back, named Back to and where it goes back to (`albums`, `artists` or `composers` for that view, else a title), first in the heading: before the view's name while a person picked in the Artists or Composers list shows beside the list, and alone in the heading, with no view and no controls, while a person's or a work's page opened in place fills the Library (`MacLibraryPage`).
    function LibraryHeading(props) {
      var back = props.back ? h('span', { className: 'bae-m-libhead-back' }, h(P.BackButton, { to: { albums: 'Albums', artists: 'Artists', composers: 'Composers' }[props.back] || props.back })) : null;
      if (!props.view) return h('div', { className: 'bae-m-libhead bae-m-libhead-collapsed bae-m-libhead-back-alone' }, back);
      var collapsed = !!props.collapsed;
      return h('div', { className: cx('bae-m-libhead', collapsed && 'bae-m-libhead-collapsed') },
        back,
        // The view's name is a menu of the library's views.
        h('button', { type: 'button', 'aria-haspopup': 'menu', className: 'bae-plainbtn bae-m-libhead-title' }, props.view, h('span', { className: 'bae-m-libhead-chevron', 'aria-hidden': true }, h(Glyph, { set: P.glyphs, name: 'down', size: collapsed ? 'badge' : 'medium' }))),
        h('div', { className: 'bae-m-libhead-trail' }, props.children));
    }
    // As many columns as the width holds tiles of 200 or more, as the app fits them. `scrollThumb`: on Windows and Linux, the height in points of the scroll bar's thumb, which a grid at its top shows at its trailing edge while the pointer is over it.
    function AlbumGrid(props) {
      var thumb = props.scrollThumb ? h('div', { className: 'bae-m-grid-thumb', style: { height: Number(props.scrollThumb) }, 'aria-hidden': true }) : null;
      return h('div', { className: cx('bae-m-grid', P.face) }, props.children, thumb);
    }
    // `unplayable`: only another device holds the album's files, so its cover and words show dimmed; the tile still opens the album. With no `artist`, the tile has no credit line, as under an artist's group when that artist is the album's only credit.
    function AlbumTile(props) {
      var shown = props.hover || props.focused;
      return h('div', { className: cx('bae-m-tile', props.selected && 'bae-m-tile-selected', props.unplayable && 'bae-tile-unplayable') },
        h('div', { className: 'bae-m-tile-art' },
          h(Artwork, { title: props.title, missing: props.noCover, radius: 'radius-cover', shadow: 'tile', ring: props.open, dimmed: props.unplayable })),
        h('div', { className: 'bae-m-tile-title' }, props.title),
        props.artist ? h('div', { className: 'bae-m-tile-artist' }, props.artist) : null,
        h('div', { className: 'bae-m-tile-year' }, props.year || ' '),
        // The menu follows the words, so a screen reader reads what the album is before its menu, and draws over the cover's top trailing corner.
        // Without the pointer or keyboard focus the button draws nothing, and a screen reader still reads it: over the whole cover on macOS, and at its own corner on Windows and Linux, where a press on the rest of the cover opens the album.
        shown || P.face ? h('span', { className: cx('bae-m-tile-menu', !shown && 'bae-m-tile-menu-concealed') }, h(P.MoreMenu, { overlay: true, label: 'Album options', focused: props.focused }))
          : h('button', { type: 'button', className: 'bae-plainbtn bae-m-tile-menu-off', 'aria-label': 'Album options' }));
    }
    // A track row's lead: the track's number; under the pointer (`hover`) a Play button, or Pause on the current track while it plays; on the current track otherwise the speaker, which a screen reader names Now playing.
    // The three stay in the lead's layout, one cell over the other, and only the shown one draws, so the lead, and the row, keep one size in every state, as the app's lead does.
    function TrackLead(props) {
      var pause = props.current && props.playing;
      var shown = props.hover ? 'button' : props.current ? 'speaker' : 'number';
      var off = function (state) { return shown !== state && 'bae-m-track-lead-off'; };
      return h('span', { className: 'bae-m-track-lead' },
        h('span', { className: cx('bae-m-track-pos', off('number')) }, props.position),
        h('button', { type: 'button', className: cx('bae-plainbtn', off('button')), 'aria-label': pause ? 'Pause' : 'Play' }, h(Glyph, { set: P.glyphs, name: pause ? 'pause' : 'play', size: 'medium' })),
        h(Glyph, { set: P.glyphs, name: 'speaker', size: 'small', className: cx('bae-accent', off('speaker')), label: 'Now playing' }));
    }
    // The row every Mac track list draws, configured by place: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings.
    // Lead: `position` on the album page (MacTrackLead); `number`, a playlist's number, or `time`, when History's play started, hung right-aligned in a column left of the cover (20pt and 56pt), so the covers start at the list's edge; none elsewhere.
    // `cover` (the album's title): the 40pt cover, in every list but the album page, whose header shows it. The title over the credit line, `artist` and `album` joined by a comma; the album page gives the artist on a compilation only, and no album.
    // `who` (History) names the listener before `duration`. `current`: the playing track, its title in the accent, and on the album page the speaker in its lead. `remove` (the queue's Remove from queue) keeps that button's slot at the row's end; `hover` tints the row and shows the button.
    // `picked`: among the tracks picked together, on the soft accent, and marked selected, as the app marks the row's texts. `lifted` fades the row a move left in its place, and `dragging` raises the copy under the pointer.
    // A row with a cover sits inside its list's inset; `bleed` lines its cover up with a page's edge instead (a work's recordings), its fill reaching 8pt past, as the album page's rows do.
    // `rating`: the slot for the track's stars, beside the row on the album page and after the length in a list (0 leaves the slot empty, as the app does for a track nobody rated). `ratingSystem`: the library's system for tracks; `heart` fills the slot with a heart when the stars are three or more, `none` draws no slot.
    function TrackRow(props) {
      var listed = props.cover != null;
      var line = [props.artist, props.album].filter(Boolean).join(', ');
      var hang = props.number != null ? 20 : props.time != null ? 56 : null;
      var lead = props.position != null ? h(P.TrackLead, { position: props.position, hover: props.hover, current: props.current, playing: props.playing })
        : hang != null ? h('span', { className: 'bae-m-track-hang', style: { width: hang } }, props.number != null ? props.number : props.time) : null;
      // Every track list keeps a slot for the track's stars, empty when you gave it none, so every row's length lines up: in a list after the length, under the row's fill.
      var n = Number(props.rating || 0), heart = props.ratingSystem === 'heart', shown = heart ? n >= 3 : n > 0;
      var stars = props.ratingSystem === 'none' ? null : h('span', { className: cx('bae-m-track-stars', !shown && 'bae-m-track-stars-none'), 'aria-hidden': !shown || !!props.opens || null }, heart ? h(Heart, { set: P.glyphs, on: true, size: 10 }) : h(Stars, { value: n, size: 10 }));
      // A search result is one button, named by its track's title, artist and album, length and rating.
      var named = props.opens ? [props.title, line, props.duration, shown && (heart ? 'Hearted' : n + ' of 5 stars')].filter(Boolean).join(', ') : null;
      var row = h('div', {
        role: named ? 'button' : null, 'aria-label': named,
        className: cx('bae-m-track', listed && 'bae-m-track-listed', listed && props.bleed && 'bae-m-track-bleed', hang != null && 'bae-m-track-hanging', !listed && line && 'bae-m-track-two',
          props.picked ? 'bae-m-track-picked' : props.hover && 'bae-m-track-hover', props.lifted && 'bae-m-track-lifted', props.dragging && 'bae-m-track-dragging'),
        style: hang != null ? { marginLeft: 'calc(-1 * (' + hang + 'px + var(--space-group)))' } : null,
        'aria-selected': props.picked ? 'true' : null },
        lead,
        listed ? h(Artwork, { title: props.cover, size: 40, radius: 'radius-artwork' }) : null,
        h('div', { className: 'bae-m-track-text' },
          h('div', { className: cx('bae-m-track-title', props.current && 'bae-accent') }, props.title),
          line ? h('div', { className: 'bae-m-track-artist' }, line) : null),
        props.who ? h(P.PersonTag, { name: props.who }) : null,
        // While the track is saved the ring stands in the length's place, in the same width, so nothing in the row moves.
        props.saving != null ? h('span', { className: 'bae-m-track-time bae-m-track-saving' }, h('span', { className: 'bae-m-track-length-hidden', 'aria-hidden': true }, props.duration), h(P.ProgressRing, { value: props.saving, label: 'Saving' }))
          : h('span', { className: 'bae-m-track-time' }, props.duration),
        listed ? stars : null,
        // The remove button keeps its place while hidden, so the pointer never moves the row.
        props.remove ? h('span', { className: cx('bae-m-track-remove', !props.hover && 'bae-m-track-remove-hidden'), 'aria-hidden': !props.hover || null }, h(P.IconButton, { icon: 'close', size: 'small', small: true, label: props.remove })) : null);
      // The album page keeps the slot beside the row, outside its fill, as the app's album list draws it.
      if (listed || !stars) return row;
      return h('div', { className: 'bae-m-track-rated' }, h('div', { className: 'bae-m-track-rated-row' }, row), stars);
    }
    // The eyebrow has no space of its own: each place that shows one spaces it, as the app's places do.
    function Eyebrow(props) { return h('div', { className: 'bae-m-eyebrow' }, props.children); }
    // The close control of a docked pane and of an open album: an × in a round, quiet fill.
    function CloseButton(props) {
      return h('button', { type: 'button', className: 'bae-m-close', 'aria-label': props.label || 'Close', title: props.label || 'Close' }, h(Glyph, { set: P.glyphs, name: 'close', size: 'medium' }));
    }
    // The choice of an album's release, one segment for each of `releases` (comma-separated), `selected` the one showing. The speaker marks `currentRelease`.
    function ReleasePicker(props) {
      var releases = list(props.releases);
      if (releases.length < 2) return null;
      var currentIndex = releases.indexOf(props.currentRelease);
      return h(P.SegmentedControl, {
        options: releases.join(','),
        selected: props.selected || releases[0],
        segmentIcon: currentIndex < 0 ? null : { index: currentIndex, name: 'speakerFill' }
      });
    }
    // The album's credit line, each artist a link to their page in the accent and the joins between them plain ("A feat. B", "A and B", "A, B"); `hover` names the artist drawn under the pointer. `plain` names an artist the library has no page for, drawn as text.
    function albumArtistLinks(props) {
      return String(props.artist || '').split(/( feat\. | and | & |, )/).map(function (part, i) {
        return i % 2 || props.plain === part ? part : h('a', { key: i, className: cx('bae-cr-link', props.hover === part && 'bae-cr-hover'), role: 'link', tabIndex: 0 }, part);
      });
    }
    // The open album's head (`notInLibrary`: the library lacks the album, so Not in your library stands where the actions would be): the title, then the artist and the year on one line, each credited artist a link that opens their page, the release picker when the album holds several releases (`releases`, `release`), and the actions: Play (or, when only another device holds the files, Not on this device with a help tag naming the device, `unplayable`; `unplayableHover` draws it showing), Details, which opens the release's Details sheet, and the album's ⋯ (`options`, `optionsOpen`, `highlighted`, a boxed MacMoreMenu). After the ⋯ comes the person's own rating, read-only (`rating`, "4 ★"): nothing while they have not rated the album. The rest of the album's actions, the rating included, are items of the ⋯ menu.
    function AlbumHeader(props) {
      var picker = h(P.ReleasePicker, { releases: props.releases, selected: props.release, currentRelease: props.currentRelease });
      return h('div', { className: 'bae-m-albumhead' },
        h('h2', { className: 'bae-m-albumpanel-title' }, props.title),
        h('div', { className: 'bae-m-albumpanel-sub' }, h('span', { className: 'bae-m-albumhead-artists' }, albumArtistLinks(props)), props.year ? [h('span', { key: 'dot', className: 'bae-m-tertiary' }, '·'), h('span', { key: 'year', className: 'bae-m-tertiary' }, props.year)] : null),
        // `lines`: the release lines, one per entry separated by semicolons, in detail type and closer together than the head's other parts.
        props.lines ? h('div', { className: 'bae-m-albumhead-lines' }, String(props.lines).split(';').map(function (l) { return l.trim(); }).filter(Boolean).map(function (line) { return h('span', { key: line, className: 'bae-m-tertiary bae-m-albumhead-line' }, line); })) : null,
        list(props.releases).length > 1 ? h('div', { className: 'bae-m-albumpanel-releases' }, picker) : null,
        props.notInLibrary ? h('div', { className: 'bae-m-albumpanel-actions' }, h('span', { className: 'bae-m-albumpanel-unplayable' }, 'Not in your library')) : props.noActions ? null : h('div', { className: 'bae-m-albumpanel-actions' }, props.unplayable ? h(P.HelpTag, { text: props.unplayableHover ? props.unplayable : null }, h('span', { className: 'bae-m-albumpanel-unplayable' }, 'Not on this device')) : h(P.Button, { kind: 'primary' }, 'Play'), h(P.Button, null, 'Details'), h(P.MoreMenu, { boxed: true, label: 'Album options', items: props.options, open: props.optionsOpen, highlighted: props.highlighted }),
          albumMark(props.rating, props.ratingSystem, 13, 'bae-m-albumpanel-rating', P.glyphs)));
    }
    // A help tag: the short words macOS shows under the pointer after it rests on a control (SwiftUI's `.help`), drawn under the control it describes; with no `text`, only the control.
    function HelpTag(props) {
      return h('span', { className: 'bae-m-helptag-anchor' }, props.children, props.text ? h('span', { role: 'tooltip', className: 'bae-m-helptag' }, props.text) : null);
    }
    // The notice Discogs' terms require next to data from Discogs: the words the terms give, as one link to the page that has the data, in the detail style and the secondary colour, underlined under the pointer (`hover`). It wraps where its width is short. On the lightbox's dark ground (`stage`) its colour is the dark ground's secondary.
    function DiscogsDataNotice(props) {
      return h('a', { className: cx('bae-m-discogsnotice', props.stage && 'bae-m-discogsnotice-stage', props.hover && 'bae-m-discogsnotice-hover'), role: 'link', tabIndex: 0 }, h(P.WrappedText, { text: 'Data provided by Discogs.' }));
    }
    // The album opened in the grid: a panel under the album's row, its 340pt cover beside its header (`MacAlbumHeader`, which takes the same props), then its tracks as children, and under them the Discogs data notice when the release has one (`discogsNotice`).
    function AlbumPanel(props) {
      return h('section', { className: 'bae-m-albumpanel' },
        h('span', { className: 'bae-m-albumpanel-close' }, h(P.CloseButton)),
        h(Artwork, { title: props.title, size: 340, radius: 'radius-cover', missing: props.noCover, className: 'bae-m-albumpanel-cover' }),
        h('div', { className: 'bae-m-albumpanel-body' },
          h(P.AlbumHeader, { title: props.title, artist: props.artist, year: props.year, lines: props.lines, releases: props.releases, release: props.release, currentRelease: props.currentRelease, unplayable: props.unplayable, unplayableHover: props.unplayableHover, options: props.options, optionsOpen: props.optionsOpen, highlighted: props.highlighted, rating: props.rating, ratingSystem: props.ratingSystem }),
          h('div', { className: 'bae-m-albumpanel-tracks bae-m-albumpanel-tracks-rated' }, props.children),
          props.discogsNotice ? h('div', { className: 'bae-m-albumpanel-notice' }, h(DiscogsDataNotice)) : null));
    }
    // A side's tracks in two columns once it has more than eight.
    // `heading`: the side's name ("Side A"), an eyebrow over its tracks.
    function TrackColumns(props) {
      var cols = h('div', { className: 'bae-m-trackcols' }, props.children);
      return props.heading ? h(React.Fragment, null, h('div', { className: 'bae-m-trackcols-heading' }, h(P.Eyebrow, null, props.heading)), cols) : cols;
    }
    // One sort criterion: its field's menu, its direction (`direction`: up or down) and, when the sort has several criteria (`removable`), remove.
    function SortPill(props) {
      var down = props.direction === 'down';
      return h('span', { className: 'bae-m-sortpill' },
        // The field is a menu of the fields.
        h('button', { type: 'button', 'aria-haspopup': 'menu', className: 'bae-plainbtn bae-m-sortpill-field' }, props.field, h(Glyph, { set: P.glyphs, name: 'down', size: 'badge', text: true, className: 'bae-muted' })),
        // The arrow, arrow.up or arrow.down in the 8.5 by 11 pt frame the app sets, flips it.
        h(Glyph, { set: P.glyphs, name: down ? 'arrowDown' : 'arrowUp', size: 'small', frame: [8.5, 11], button: down ? 'Descending' : 'Ascending', className: 'bae-muted' }),
        props.removable ? h('button', { type: 'button', className: 'bae-plainbtn bae-muted', 'aria-label': 'Remove sort criterion' }, h(Glyph, { set: P.glyphs, name: 'close', size: 'badge' })) : null);
    }
    // The sort's criteria (`criteria`: "Field:down,Field:up"), each a `MacSortPill`; then + to add one, while a field of the list (`fields`, the albums' Title, Artist, Year and Date added unless given) is still unused.
    function SortCriteria(props) {
      var items = String(props.criteria || 'Date added:down').split(',').map(function (c) { var p = c.trim().split(':'); return { field: p[0], dir: p[1] || 'up' }; });
      return h('div', { className: 'bae-m-sortrow' },
        items.map(function (it, i) { return h(P.SortPill, { key: i, field: it.field, direction: it.dir, removable: items.length > 1 }); }),
        list(props.fields || 'Title, Artist, Year, Date added').every(function (f) { return items.some(function (it) { return it.field === f; }); }) ? null : h('button', { type: 'button', 'aria-haspopup': 'menu', className: 'bae-plainbtn bae-m-sortadd', 'aria-label': 'Add sort criterion' }, h(Glyph, { set: P.glyphs, name: 'add', size: 'medium' })));
    }
    // A checkbox and its label, as wide as its content, as AppKit sizes a checkbox. The check lies over the box, as the app overlays it, so a checked box lines up with the row as an empty one does.
    function Checkbox(props) {
      return h('button', { type: 'button', className: cx('bae-plainbtn bae-m-checkbox', props.alert && 'bae-m-checkbox-alert'), role: 'checkbox', 'aria-checked': !!props.on }, h('span', { className: cx('bae-m-checkbox-box', props.on && 'bae-m-checkbox-on') }, props.on ? h('span', { className: 'bae-m-checkbox-mark' }, h(Glyph, { set: P.glyphs, name: 'checkmark', size: 'chip' })) : null), props.label);
    }
    // Heads an artist's albums when the grid is grouped by artist: the artist's picture, as the artist list draws it, beside the name. `noImage`: the artist has no picture.
    // The heading is a button that opens the artist, named by the artist.
    // `pinned`: the strip the grid keeps under the Library's heading while that artist's albums scroll: the picture (24pt) and the name in the strong type, with a hairline under it and no count.
    function ArtistGroupHeading(props) {
      if (props.pinned) return h('div', { className: 'bae-m-groupheading-pinned', role: 'button', 'aria-label': props.name }, h(Artwork, { title: props.name, size: 24, radius: 'radius-artwork', missing: props.noImage }), h('div', { className: 'bae-m-groupheading-pinned-name' }, props.name));
      return h('div', { className: 'bae-m-groupheading', role: 'button', 'aria-label': props.name },
        h(Artwork, { title: props.name, size: 'size-row-artwork', radius: 'radius-artwork', missing: props.noImage }),
        h('div', { className: 'bae-m-groupheading-text' }, h('div', { className: 'bae-m-groupheading-name' }, props.name)));
    }
    // A playlist page's head, laid out as the album page's: the picture beside a column of the name (up to two lines), the owner on a line of their own, the facts line (count and length), then Play and the ⋯ under the text, at its start. The ⋯ menu offers Shuffle to everyone, then the owner's `options`; `optionsOpen` draws it open, `highlighted` the item under the pointer. The picture is as tall as the text column. `sharing`: on the person's own playlist, who sees it, as a lock (Only me) or people (Everyone) glyph at the facts line's end; a playlist someone else shared shows nothing about sharing.
    function PlaylistHeader(props) {
      var shared = props.sharing ? h('span', { className: 'bae-m-plpage-sharing', role: 'img', 'aria-label': props.sharing, title: props.sharing }, h(Glyph, { set: P.glyphs, name: props.sharing === 'Everyone' ? 'people' : 'lock', size: 'small' })) : null;
      return h('div', { className: 'bae-m-plpage-head' },
        h(PlaylistPicture, { covers: props.covers, size: 103, radius: 'radius-cover' }),
        h('div', { className: 'bae-m-plpage-text' },
          h('h1', { className: 'bae-m-plpage-name' }, props.name),
          h(P.PersonTag, { name: props.owner, strong: true }),
          h('div', { className: 'bae-m-plpage-facts' }, [props.count, props.length].join(' · '), shared),
          h('div', { className: 'bae-m-plpage-actions' },
            h(P.Button, { kind: 'primary', labelTowardStart: true }, 'Play'),
            h(P.MoreMenu, { boxed: true, label: 'Playlist options', items: ['Shuffle'].concat(list(props.options)).join(','), open: props.optionsOpen, highlighted: props.highlighted }))));
    }
    // A playlist's page inside the side pane's Playlists tab, whose head shows the back button to the list (`SidePane`'s `back`): its header (`PlaylistHeader`, which takes the same props), then its tracks as children, `TrackRow`s.
    function PlaylistPage(props) {
      return h('section', { className: 'bae-m-plpage' },
        h(P.PlaylistHeader, { name: props.name, owner: props.owner, covers: props.covers, count: props.count, length: props.length, sharing: props.sharing, options: props.options, optionsOpen: props.optionsOpen, highlighted: props.highlighted }),
        h('div', { className: 'bae-m-plpage-tracks' }, props.children));
    }
    // A sketch of the open album's head at the level of detail `level` names (`less` or `more`), for the Detail setting in Appearance: the title and artist as bars, the release's two lines in words for `more`, then Play, Details and ⋯ as plain shapes. It leaves out the cover, so the one difference between the two levels is what the eye finds.
    function AlbumSketch(props) {
      var bar = function (cls, w) { return h('i', { className: 'bae-m-sketch-' + cls, style: { width: w } }); };
      return h('div', { className: 'bae-m-sketch', 'aria-hidden': true },
        h('div', { className: 'bae-m-sketch-body' },
          bar('title', 104), bar('sub', 68),
          props.level === 'more' ? h('div', { className: 'bae-m-sketch-lines' }, h('span', null, 'Harbor Records HR-1042 · US'), h('span', null, 'CD · 52 min')) : null,
          h('div', { className: 'bae-m-sketch-actions' }, h('i', { className: 'bae-m-sketch-play' }), h('i', { className: 'bae-m-sketch-btn' }), h('i', { className: 'bae-m-sketch-more' }))));
    }
    // A track's credits, a popover from its menu's Credits item (placed as `P.Popover` is, with `top` or `bottom`, `right` and `arrow`): the track's title with its number under it (`position`), then the work the track performs with its composers (`works`), then the Musicians and Production credits that cover it. It has no Other section and no tracks column.
    function TrackCredits(props) {
      return h(P.Popover, { width: 420, top: props.top, bottom: props.bottom, right: props.right, arrow: props.arrow },
        h('div', { className: 'bae-m-trackcred' },
          h('div', { className: 'bae-m-trackcred-head' }, h('div', { className: 'bae-m-trackcred-title' }, props.title), h('div', { className: 'bae-muted' }, 'Track ' + props.position)),
          h(CreditSections, Object.assign({}, props, { platform: P.glyphs, narrow: true }))));
    }
    // The Details sheet's content, for a large sheet 1100pt wide, in two columns. On the left, 300pt wide: the cover, then the links to the catalogs that describe the release (`catalogs`, as SiteLinks takes them). On the right: the album page's own head with no actions (AlbumHeader: the title, the artist and year, and the release's edition, copy and audio lines, which come from `release`), then the credits (`musicians`, `works`, `production`, `other`), then Done in the sheet's top right corner. The release's files are not here. `release`, `musicians`, `works`, `production` and `other` are "a|b|c" entries separated by semicolons, as `detailEntries` reads them (`release` "label|value", the credits "name|role|tracks", the works "title|composers|tracks" with "+" before a part). Every person and work is a link to their page, the album's artist in the head included, and `hover` draws one link underlined, as it is under the pointer. A section with nothing in it is left out.
    function ReleaseDetails(props) {
      var fact = {};
      detailEntries(props.release).forEach(function (e) { fact[e[0]] = e[1]; });
      var lines = releaseLines(props.release).join(';');
      // Musicians as tiles packed from the left: the person's round picture, their name, what they played, and the tracks when the credit covers only some.
      var tiles = function (title, text) {
        var e = detailEntries(text);
        if (!e.length) return null;
        return h('section', { key: title, className: 'bae-m-rd-sec', 'aria-label': title }, h('h3', { className: 'bae-cr-head' }, title),
          h('div', { className: 'bae-m-rd-tiles' }, e.map(function (x, i) {
            return h('div', { key: i, className: 'bae-m-rd-tile' }, h(Artwork, { title: x[0], size: 56, round: true }),
              h('span', { className: 'bae-m-rd-who' }, creditLink(props, x[0]), h('span', { className: 'bae-muted bae-m-rd-instrument' }, x[1]), x[2] ? h('span', { className: 'bae-m-tertiary bae-m-rd-tracks' }, x[2]) : null));
          })));
      };
      // Production and Other as rows on the sheet's shared grid: what the person did, their name, the tracks.
      var rows = function (title, text) {
        var e = detailEntries(text);
        if (!e.length) return null;
        return h('section', { key: title, className: 'bae-m-rd-sec', 'aria-label': title }, h('h3', { className: 'bae-cr-head' }, title),
          h('div', { className: 'bae-m-rd-rows' }, e.map(function (x, i) {
            return h('div', { key: i, className: 'bae-m-rd-row' }, h('span', { className: 'bae-muted' }, x[1]), creditLink(props, x[0], 'bae-cr-people'), h('span', { className: 'bae-m-tertiary' }, x[2] || ''));
          })));
      };
      // Works as rows on the same grid: the work, "by" and its writers, the track. A work's parts are indented under it, each with its track.
      var works = detailEntries(props.works);
      var worksSec = works.length ? h('section', { key: 'Works', className: 'bae-m-rd-sec', 'aria-label': 'Works' }, h('h3', { className: 'bae-cr-head' }, 'Works'),
        h('div', { className: 'bae-m-rd-rows' }, works.map(function (e, i) {
          var part = e[0].charAt(0) === '+';
          return h('div', { key: i, className: 'bae-m-rd-row' },
            h('span', { className: cx(part && 'bae-m-rd-part') }, creditLink(props, part ? e[0].slice(1).trim() : e[0])),
            h('span', { className: 'bae-muted bae-cr-people' }, e[1] ? linkedSentence('by ', String(e[1]).split(' and ').filter(Boolean), function (n) { return creditLink(props, n); }) : null),
            h('span', { className: 'bae-m-tertiary' }, e[2] || ''));
        }))) : null;
      return h('div', { className: cx('bae-m-reldet', props.page && 'bae-m-reldet-page') },
        h('div', { className: 'bae-m-rd-body' },
          h('div', { className: 'bae-m-rd-col' },
            h(Artwork, { title: props.title, size: 300, radius: 'radius-cover', label: 'Cover' }),
            h(P.SiteLinks, { links: props.catalogs }),
            props.discogsNotice ? h(DiscogsDataNotice) : null),
          h('div', { className: 'bae-m-rd-main' },
            h(P.AlbumHeader, { title: props.title, artist: props.artist, plain: props.plain, year: fact['Released'], lines: lines, noActions: true, notInLibrary: props.notInLibrary, hover: props.hover }),
            props.children,
            tiles('Musicians', props.musicians), worksSec, rows('Production', props.production), rows('Other', props.other))),
        props.page ? null : h('span', { className: 'bae-m-rd-done' }, h(P.Button, null, 'Done')));
    }
    // Artists and composers: the list on the left, the selected one's page on the right in its card (`LibraryPage`), with no rule beside the list.
    function BrowseSplit(props) {
      var list = kids(props.children);
      return h('div', { className: 'bae-m-split' },
        h('div', { className: 'bae-m-split-list' }, list[0]),
        h(P.LibraryPage, { besideList: true }, list.slice(1)));
    }
    // A person's or a work's page as the Library shows it: a card (the panel radius) on the window's ground, inset from the window's edges. Beside the Artists or Composers list in `BrowseSplit` (`besideList`), else alone at the Library's full width, where a page opened in place from Details, the album page, search or another page shows, under the heading that holds its Back.
    function LibraryPage(props) {
      return h('div', { className: cx('bae-m-libpage', props.besideList && 'bae-m-libpage-beside') }, props.children);
    }
    // The tile is one button that opens the album, named by its title and year. `unplayable`: dimmed as `MacAlbumTile` draws it. `notInLibrary`: the library lacks the album, on a person's page, so the tile is dimmed the same way and a screen reader says Not in your library after its title and year.
    function ArtistAlbumTile(props) {
      return h('button', { type: 'button', className: cx('bae-plainbtn bae-m-atile', (props.unplayable || props.notInLibrary) && 'bae-tile-unplayable'), 'aria-label': props.notInLibrary ? rowName([props.title, props.year], true) : null }, h(Artwork, { title: props.title, radius: 'radius-artwork', missing: props.noCover, dimmed: props.unplayable || props.notInLibrary }),
        h('div', { className: 'bae-m-tile-title' }, props.title), h('div', { className: 'bae-m-atile-year' }, props.year || ' '));
    }
    // An artist page's albums, `ArtistAlbumTile`s as children, as many to a row as fit.
    function ArtistAlbumGrid(props) {
      return h('div', { className: 'bae-m-artistgrid' }, props.children);
    }
    return { BrowseSplit: BrowseSplit, LibraryPage: LibraryPage, ArtistAlbumTile: ArtistAlbumTile, ArtistAlbumGrid: ArtistAlbumGrid,
      ReleaseDetails: ReleaseDetails, DiscogsDataNotice: DiscogsDataNotice, PlaylistHeader: PlaylistHeader, PlaylistPage: PlaylistPage,
      TrackCredits: TrackCredits,
      AlbumSketch: AlbumSketch, SeekBar: SeekBar, IconButton: IconButton, MoreMenu: MoreMenu, PlayPause: PlayPause, Transport: Transport, VolumeSlider: VolumeSlider, NowPlayingBar: NowPlayingBar, SectionTabs: SectionTabs, ActivityButton: ActivityButton, AvatarButton: AvatarButton, TitleBar: TitleBar, MainWindow: MainWindow, LibraryHeading: LibraryHeading, AlbumGrid: AlbumGrid, AlbumTile: AlbumTile, TrackLead: TrackLead, TrackRow: TrackRow, Eyebrow: Eyebrow, CloseButton: CloseButton, ReleasePicker: ReleasePicker, AlbumHeader: AlbumHeader, HelpTag: HelpTag, AlbumPanel: AlbumPanel, TrackColumns: TrackColumns, SortPill: SortPill, SortCriteria: SortCriteria, Checkbox: Checkbox, ArtistGroupHeading: ArtistGroupHeading };
  }
  desktopParts(MAC, desktopLibrary(MAC));
  var MacSeekBar = MAC.SeekBar, MacIconButton = MAC.IconButton, MacMoreMenu = MAC.MoreMenu, MacPlayPause = MAC.PlayPause, MacTransport = MAC.Transport, MacVolumeSlider = MAC.VolumeSlider, MacNowPlayingBar = MAC.NowPlayingBar, MacSectionTabs = MAC.SectionTabs, MacActivityButton = MAC.ActivityButton, MacAvatarButton = MAC.AvatarButton, MacTitleBar = MAC.TitleBar, MacMainWindow = MAC.MainWindow, MacLibraryHeading = MAC.LibraryHeading, MacAlbumGrid = MAC.AlbumGrid, MacAlbumTile = MAC.AlbumTile, MacTrackLead = MAC.TrackLead, MacTrackRow = MAC.TrackRow, MacEyebrow = MAC.Eyebrow, MacCloseButton = MAC.CloseButton, MacReleasePicker = MAC.ReleasePicker, MacAlbumHeader = MAC.AlbumHeader, MacHelpTag = MAC.HelpTag, MacAlbumPanel = MAC.AlbumPanel, MacTrackColumns = MAC.TrackColumns, MacSortPill = MAC.SortPill, MacSortCriteria = MAC.SortCriteria, MacCheckbox = MAC.Checkbox, MacArtistGroupHeading = MAC.ArtistGroupHeading;
  var MacPlaylistHeader = MAC.PlaylistHeader, MacPlaylistPage = MAC.PlaylistPage;
  var MacAlbumSketch = MAC.AlbumSketch, MacReleaseDetails = MAC.ReleaseDetails, MacDiscogsDataNotice = MAC.DiscogsDataNotice;
  var MacTrackCredits = MAC.TrackCredits;
  var MacBrowseSplit = MAC.BrowseSplit, MacLibraryPage = MAC.LibraryPage;
  var MacArtistAlbumTile = MAC.ArtistAlbumTile, MacArtistAlbumGrid = MAC.ArtistAlbumGrid;
