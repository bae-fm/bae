  // The queue and page components that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopSearchQueue(P) {
    // ---- Queue and playback ----
    // Match the Mac app’s two-line empty state and wide receiver gap. GPUI uses one label and the standard item gap.
    var emptyQueue = P === MAC
      ? { title: 'Queue is empty', description: 'Drag tracks here or play an album' }
      : { title: 'No tracks in the queue' };
    // The side pane: Queue, Playlists or History (`tab`), switched by its tabs. Playlists lists the playlists, each a place to drop tracks, or shows the one open (`PlaylistPage` as its child); History lists plays, newest first, filtered by whose. Only the queue shows what's playing.
    function SidePane(props) {
      var tab = props.tab || 'Queue';
      var head = h(P.SidePaneHeader, { tab: tab, back: props.back });
      // `hang`: the width of a leading column the rows hang into the margin (History's times), which the body leaves room for, so the headings and the rows' covers share one edge.
      // `empty` on History: no plays from whoever `whose` names (Everyone unless given), with the whose choice under the line to pick someone else.
      if (tab === 'History' && props.empty) {
        var whose = props.whose || 'Everyone';
        return h('aside', { className: 'bae-m-queue' }, head, h(P.ContentUnavailable, { title: whose === 'Everyone' ? 'No plays yet' : 'No plays from ' + whose }, wholeListChoice(whose, true)));
      }
      if (tab !== 'Queue') return h('aside', { className: 'bae-m-queue' }, head, h('div', { className: 'bae-m-queue-body', style: props.hang ? { paddingLeft: 'calc(var(--space-related) + ' + Number(props.hang) + 'px + var(--space-group))' } : null }, props.children));
      // A click anywhere else on the card goes to what is playing: a button under the card's content, as wide and tall as the card. `goOff` turns it off while the track has no album to go to, as when the library no longer holds it. Screen readers read it after the card's content on the Mac, and first on Windows and Linux.
      var goButton = h('button', { type: 'button', className: 'bae-plainbtn bae-m-queue-np-go', 'aria-label': 'Go to now playing', disabled: !!props.goOff });
      return h('aside', { className: 'bae-m-queue' },
        head,
        props.title ? h('div', { className: 'bae-m-queue-np' },
          P === MAC ? null : goButton,
          // The playing track, the queue's own: its cover lined up with the text's top, Now playing over the title and artist, then the position strip.
          // Screen readers read the card's content as the app lays it out: the words, then Play or Pause at the top right, then the position strip under the words.
          // Windows and Linux name a missing cover.
          h(Artwork, { title: props.album || props.title, size: 'size-bar-artwork', radius: 'radius-artwork', shadow: 'bar', missing: props.noCover, label: P !== MAC && props.noCover ? 'No cover art available' : null }),
          h('div', { className: 'bae-m-np-text' },
            h('div', { className: 'bae-m-nptrack-eyebrow' }, 'Now playing'),
            h('div', { className: 'bae-m-np-title' }, props.title),
            // A track with no artist has no artist line, as in the app, so the position strip sits right under the title.
            props.artist ? h('div', { className: 'bae-m-np-sub' }, props.artist) : null),
          h('button', { type: 'button', className: 'bae-plainbtn bae-m-queue-np-play', 'aria-label': props.playing ? 'Pause' : 'Play' }, h(Glyph, { set: P.glyphs, name: props.playing ? 'pause' : 'play', size: 'medium' })),
          h('div', { className: 'bae-m-queue-strip' }, h('div', { className: 'bae-m-queue-strip-bar', role: 'progressbar', 'aria-label': 'Playback position', 'aria-valuenow': Math.round(Number(props.position || 0) * 100) }, h('div', { style: { width: (Number(props.position || 0) * 100) + '%' } })), h('span', null, props.elapsed || '')),
          P === MAC ? goButton : null) : null,
        props.empty ? h(P.ContentUnavailable, emptyQueue)
          : h('div', { className: 'bae-m-queue-body' }, props.children));
    }
    // The side pane's head: the tabs (Queue, Playlists, History; `tab` is the one shown) centred, close at the end; on Playlists, + at the start makes a new playlist, and while a playlist is open (`back`, where the button goes back to) the back button takes its place.
    function SidePaneHeader(props) {
      var tab = props.tab || 'Queue';
      return h('div', { className: 'bae-m-queue-head bae-m-pane-head' },
        tab === 'Playlists' ? h('span', { className: 'bae-m-pane-new' }, props.back ? h(P.BackButton, { to: props.back }) : h(P.IconButton, { icon: 'add', label: 'New playlist…' })) : h('span'),
        h(P.SegmentedControl, { options: 'Queue,Playlists,History', selected: tab }), h('span', { className: 'bae-m-pane-close' }, h(P.CloseButton)));
    }
    function QueueSection(props) {
      // A queue lane's heading, in line with its rows' content, ends in `clear` and `shuffle`. `day`: a day of History, whose rows hang their times in the margin and span the pane: the heading starts at the rows' covers, ends at the pane's edge, and may end in `menu`.
      return h('div', { className: cx('bae-m-queue-section', props.day && 'bae-m-queue-section-day') },
        h('span', { className: 'bae-m-queue-section-title' }, props.title),
        props.clear ? h('button', { type: 'button', className: 'bae-plainbtn bae-m-queue-clear', 'aria-label': props.clear }, 'Clear') : null,
        // `menu`: a choice that applies to the whole list (History's whose plays), at the heading's end, opening a menu of its choices.
        props.menu ? wholeListChoice(props.menu) : null,
        props.shuffle != null ? h(P.IconButton, { icon: 'shuffle', size: 'small', active: props.shuffle, label: props.shuffle ? 'Turn off shuffle' : 'Shuffle' }) : null);
    }
    // A choice that applies to a whole list (History's whose plays), shown as its current value in the accent with a ⌄, opening a menu of the choices. `big`: under an empty list's line, in body text, rather than a heading's small text.
    function wholeListChoice(value, big) {
      return h('button', { type: 'button', 'aria-haspopup': 'menu', className: cx('bae-m-queue-menu', big && 'bae-m-queue-menu-action') }, value, h(Glyph, { set: P.glyphs, name: 'down', size: 'badge' }));
    }
    // A queued track still loading: the track row's shape in a list (`TrackRow` with a cover), a 40pt cover and two lines, in placeholder grey.
    function QueuePlaceholderRow() {
      return h('div', { className: 'bae-m-track bae-m-track-listed' }, h(P.PlaceholderLine, { width: 40, height: 40, radius: 'radius-artwork', fixed: true }),
        h('div', { style: { flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', gap: 'calc(var(--space-inline) + var(--space-hairline))' } }, h(P.PlaceholderLine, { width: 140, height: 12 }), h(P.PlaceholderLine, { width: 90, height: 10 })));
    }
    function CastRow(props) {
      var glyph = { cast: 'cast', airplay: 'airplay', upnp: 'tv' }[props.kind || 'cast'];
      // A receiver the person clicks to play on is one button, named as macOS names it: its name and its second line (its kind, or the wait) joined with a comma.
      // In a row with a menu, Windows and Linux make a button of the glyph and lines beside the ⋯ button, for the keyboard and the screen reader; macOS takes a click on the row and names no button.
      var tap = !props.active && !props.menu, beside = !props.active && !!props.menu && P !== MAC;
      var named = { role: 'button', 'aria-label': props.name + ', ' + (props.waiting || CAST_KIND[props.kind || 'cast']) };
      // In a row that is one button, the button's name already says the wait, so VoiceOver reads no spinner of its own, as in the app.
      var spinner = props.waiting ? (tap || beside ? h('span', { key: 's', 'aria-hidden': true, className: 'bae-m-castrow-spin' }, h(P.Spinner)) : h(P.Spinner, { key: 's' })) : null;
      var control = props.menu ? h(P.MoreMenu, { key: 'm' }) : props.active ? h(P.Button, { key: 'd', kind: 'borderless', size: 'small' }, 'Disconnect') : null;
      var item = h(P.Item, { wide: P === MAC, centerLead: true, centerTrail: true, lead: h(Glyph, { set: P.glyphs, name: glyph, size: 'medium', className: props.active ? 'bae-accent' : 'bae-muted' }), trail: beside ? [spinner] : [spinner, control] },
        h('span', { className: 'bae-m-castpop-text' }, h('span', { className: 'bae-m-castpop-name' }, props.name), props.waiting ? h('span', { className: 'bae-m-castpop-kind bae-m-castpop-waiting' }, props.waiting) : h('span', { className: props.active ? 'bae-m-castpop-state' : 'bae-m-castpop-kind' }, props.active ? 'Playing' : CAST_KIND[props.kind || 'cast'])));
      return h('div', Object.assign({ className: cx('bae-m-castrow', beside && 'bae-m-castrow-beside') }, tap ? named : null), beside ? [h('div', Object.assign({ key: 'b', className: 'bae-m-castrow-press' }, named), item), control] : item);
    }
    // The Play on button's popover: the header Play on, then the receivers (`devices`, "Name:kind" entries, `casting` the one playing), or No receivers found when there are none. While bae connects to one (`connecting`, the receiver's name), that receiver's row says Connecting…, or Accept on <the receiver>… once the receiver holds the connection for its owner (`ownerDeciding`).
    function CastPopover(props) {
      var devices = String(props.devices || '').split(',').filter(Boolean).map(function (d) { var p = d.trim().split(':'); return { name: p[0], kind: p[1] || 'cast' }; });
      var waiting = props.ownerDeciding ? 'Accept on ' + props.connecting + '…' : 'Connecting…';
      // A Popover above the Play on button, its arrow at the middle of its lower edge pointing down at the button; the content pads itself.
      return h(P.Popover, { width: 260, right: props.right != null ? props.right : 120, bottom: props.bottom != null ? props.bottom : 92, arrow: 130, flush: true },
        h('div', { className: 'bae-m-castpop' },
          // The popover's header, Play on, on the rows' inset.
          h('div', { className: 'bae-m-castpop-head' }, h(P.Eyebrow, null, 'Play on')),
          devices.length ? devices.map(function (d, i) { return h(P.CastRow, { key: i, name: d.name, kind: d.kind, active: d.name === props.casting, waiting: d.name === props.connecting ? waiting : null }); })
            : h('div', { className: 'bae-m-castpop-none' }, 'No receivers found')));
    }
    function SidePause(props) {
      var disc = props.kind === 'disc';
      var title = (disc ? 'Disc ' : 'Side ') + (props.label || (disc ? '1' : 'A')) + ' ended';
      return h('div', { className: 'bae-m-scrim' }, h('div', { className: 'bae-m-face-sheet bae-m-sidepause', role: 'dialog', 'aria-label': title },
        h('div', { className: 'bae-m-sidepause-title' }, title),
        h('div', { className: 'bae-muted' }, 'Playback is paused. Press Play to continue.'),
        props.countdown ? h('div', { className: 'bae-m-sidepause-count' }, 'The next ' + (disc ? 'disc' : 'side') + ' starts in ' + props.countdown + ' seconds.') : null,
        h(P.Checkbox, { label: disc ? 'Pause between discs' : 'Pause between sides', on: !props.unchecked }),
        props.unchecked ? h('div', { className: 'bae-muted' }, 'You can turn this back on in Settings › Playback.') : null,
        h('div', { className: 'bae-m-sidepause-buttons' }, h(P.Button, null, 'Close'), h(P.Button, { kind: 'primary' }, 'Play'))));
    }
    // The children are the actions, in a row under the text. No glyph sits above the title: the title says it.
    // With no actions, SwiftUI's ContentUnavailableView sets its text above the pane's middle: 3pt for a title alone, 9pt with a line under it.
    function ContentUnavailable(props) {
      var actions = React.Children.toArray(props.children).filter(Boolean);
      return h('div', { className: cx('bae-m-cu', !actions.length && (props.description ? 'bae-m-cu-text-only' : 'bae-m-cu-title-only')) },
        h('div', { className: 'bae-m-cu-title' }, props.title),
        props.description ? h('div', { className: 'bae-m-cu-desc' }, props.description) : null,
        actions.length ? h('div', { className: 'bae-m-cu-actions' }, actions) : null);
    }
    function Divider() { return h('div', { className: 'bae-m-hairline' }); }
    // The right edge follows the search field past the Windows and Linux window buttons.
    function SearchCard(props) {
      var right = P.windowControls === 'buttons' ? 'anchor(--bae-window-search right)' : 56;
      var style = { position: 'absolute', top: Number(props.top != null ? props.top : 60), right: props.right != null ? Number(props.right) : right, width: 440, zIndex: 6 };
      return h('div', { className: cx('bae-m-searchcard', props.empty && 'bae-m-searchcard-empty'), style: style }, props.empty ? h(P.ContentUnavailable, { title: 'No matches' }) : props.children);
    }
    function SearchSection(props) { return h('div', { className: 'bae-m-searchsection' }, props.title); }
    function QueueInsertLine() { return h('div', { className: 'bae-m-queue-insert' }); }
    // One row of a library list on desktop: Search's results, the artist and composer lists, the composer and work pages' rows.
    // A 44pt cover, the title over a second line 2pt below (a row with no second line centres its title on the cover), and `chip` (a status after the title, in the accent: New), `chevron` (a › ending, on a row that picks what it names) and `remove` (a ✕ ending that removes the row). `hover` and `selected` fill it;
    // `loading` is the row before it arrives. `bleed` lets the fill reach 8pt past
    // the text, for a row on a page rather than in a list; `part` indents it 16pt under its group's heading work; `top` is the gap above it.
    function LibraryRow(props) {
      var ml = (props.bleed ? -8 : 0) + (props.part ? 16 : 0);
      var style = { marginTop: props.top ? Number(props.top) : null, marginLeft: ml || null };
      // A row that opens something is one button, named by its title, chip and second line joined with commas; the row before it arrives is that button, off. A `remove` row opens nothing: its ✕ is the button, named Remove and the title.
      if (props.loading) return h('div', { className: 'bae-m-librow', style: style, role: 'button', 'aria-disabled': true }, h(P.PlaceholderLine, { width: 44, height: 44, radius: 'radius-artwork', fixed: true }),
        h('div', { className: 'bae-m-librow-text' }, h(P.PlaceholderLine, { width: 140, height: 11 }), h(P.PlaceholderLine, { width: 80, height: 10 })));
      // `notInLibrary` dims the cover and words of an album or work that the library lacks, on a person's page, and a screen reader says Not in your library after them; the row opens a page about it.
      // `dropping`: tracks dragged over the row land in it when let go (a playlist in the side pane).
      var button = props.remove ? null : { role: 'button', 'aria-label': rowName([props.title, props.chip, props.subtitle], props.notInLibrary), 'aria-current': props.selected ? 'true' : null };
      return h('div', Object.assign({ className: cx('bae-m-librow', props.dropping && 'bae-m-librow-drop', props.bleed && 'bae-m-librow-bleed', props.hover && 'bae-m-librow-hover', props.selected && 'bae-m-librow-selected', props.notInLibrary && 'bae-row-not-in-library'), style: style }, button),
        props.covers != null ? h(PlaylistPicture, { covers: props.covers, size: 'size-row-artwork' }) : h(Artwork, { title: props.art || props.title, size: 'size-row-artwork', radius: 'radius-artwork', missing: props.missing, dimmed: props.notInLibrary }),
        h('div', { className: 'bae-m-librow-text' }, h('div', { className: 'bae-m-librow-titleline' }, h('span', { className: 'bae-m-librow-title' }, props.title), props.chip ? h(StatusChip, { tone: 'accent' }, props.chip) : null), props.subtitle ? h('div', { className: 'bae-m-librow-sub' }, props.subtitle) : null),
        props.chevron ? h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'small', frame: [11, null], className: 'bae-m-tertiary' }) : null,
        props.remove ? h('button', { type: 'button', className: 'bae-plainbtn bae-muted bae-m-librow-remove', 'aria-label': 'Remove ' + props.title }, h(Glyph, { set: P.glyphs, name: 'close', size: 'badge' })) : null);
    }
    // ---- Composer and work pages ----
    // A page's section heading. `count`: how many the section lists, after the title in tertiary text; a page's section headings carry the count and nothing else shows one. `inLibrary`: how many of them the library holds, on a person's page whose section also lists some it lacks (41, 24 in your library). `seeAll`: a long section shows two rows of tiles or five rows, and See all at the heading's end opens the whole list.
    function ListHeading(props) {
      return h('div', { className: cx('bae-m-sechead', props.seeAll && 'bae-m-sechead-all'), style: { marginTop: Number(props.top || 0), marginBottom: Number(props.bottom || 0) } },
        // The title alone is the heading; the count is a text of its own after it.
        h('span', { role: 'heading', 'aria-level': 2 }, props.title), props.count != null ? h('span', { className: 'bae-m-sechead-n' }, sectionCount(props)) : null,
        props.seeAll ? h('a', { className: 'bae-m-sechead-all-link', role: 'link' }, 'See all') : null);
    }
    // A work's detail: its title, then its sections (ListHeading and LibraryRow) 12pt apart.
    function WorkDetail(props) {
      return h('div', { className: 'bae-m-work' }, h('div', { className: 'bae-m-work-title' }, props.title), props.children);
    }

    return { ListHeading: ListHeading, WorkDetail: WorkDetail,
      SidePane: SidePane, SidePaneHeader: SidePaneHeader, QueueSection: QueueSection, QueuePlaceholderRow: QueuePlaceholderRow,
      LibraryRow: LibraryRow,
      CastRow: CastRow, CastPopover: CastPopover,
      SearchCard: SearchCard, SearchSection: SearchSection, QueueInsertLine: QueueInsertLine, SidePause: SidePause, ContentUnavailable: ContentUnavailable, Divider: Divider };
  }
  desktopParts(MAC, desktopSearchQueue(MAC));
  var MacSidePause = MAC.SidePause, MacContentUnavailable = MAC.ContentUnavailable;
  var MacDivider = MAC.Divider;
  var MacSearchCard = MAC.SearchCard;
  var MacSearchSection = MAC.SearchSection;
  var MacLibraryRow = MAC.LibraryRow;
  var MacSidePane = MAC.SidePane, MacSidePaneHeader = MAC.SidePaneHeader;
  var MacQueueSection = MAC.QueueSection, MacQueuePlaceholderRow = MAC.QueuePlaceholderRow, MacQueueInsertLine = MAC.QueueInsertLine;
  var MacCastRow = MAC.CastRow, MacCastPopover = MAC.CastPopover;
  var MacListHeading = MAC.ListHeading, MacWorkDetail = MAC.WorkDetail;
