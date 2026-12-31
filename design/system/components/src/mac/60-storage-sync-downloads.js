  // The storage and sync components that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopStorageSync(P) {
    // macOS's notice: a glyph (`icon: false` drops it), a title and a subtitle saying what to do, then up to two buttons: `action`, the primary one (Retry), and `secondary` (Dismiss, or Details, which opens MacAlert with the error's causes in `details`: a notice never shows the error itself). The buttons sit on the title's line at the right, secondary first; `buttons: 'below'` puts them on a line under the text. `dismiss` adds an × at the end of that line. `layout: 'centered'` is a failed view.
    // `opens`: a click on the row opens the error's details, so the title is the button that opens them and the notice has no Details button.
    function Notice(props) {
      var tone = props.tone || 'neutral';
      var centered = props.layout === 'centered';
      var title = props.title != null ? h(P.WrappedText, { text: props.title }) : null;
      var subtitle = props.subtitle ? h(P.WrappedText, { text: props.subtitle }) : null;
      // Centred, the notice is quiet words: its button's label is secondary text, so nothing in it is brighter than the message; Details is in the accent, as in every notice, apart from the grey title.
      var stage = centered && !!props.stage;
      var primary = props.action ? h(P.Button, { key: 'p', muted: centered, tinted: !props.quiet, stage: stage }, props.action) : null;
      // On the stage, Details takes the stage's grey as Retry does, so nothing in the notice is brighter than its words.
      var secondary = props.secondary ? h(P.Button, { key: 's', kind: 'borderless', muted: stage, stage: stage }, props.secondary) : null;
      var dismiss = props.dismiss ? h('span', { key: 'x', className: 'bae-m-notice-dismiss' }, h(P.IconButton, { icon: 'close', size: 'medium', faint: true, label: 'Dismiss' })) : null;
      // `leave`: the label of the button that leaves a screen the notice fills (Cancel), first in the row, where it is the screen's only way back.
      var leave = centered && props.leave ? h(P.Button, { key: 'l', muted: true }, props.leave) : null;
      if (centered) {
        // The glyph sits beside the title only; a subtitle is its own smaller, grey line under them, so the two lines read as a heading and what to do.
        var message = h(React.Fragment, null,
          h('div', { className: 'bae-notice-centered-title' }, noticeGlyph(tone, props.icon, { centered: true, set: P.glyphs }), h('div', { className: cx('bae-notice-title', subtitle && 'bae-notice-title-strong') }, title), props.children),
          subtitle ? h('div', { className: 'bae-notice-centered-sub' }, subtitle) : null);
        return NoticeBox(tone, props.icon, h('div', { className: 'bae-m-notice' }, message, primary || secondary || leave ? h('div', { className: 'bae-notice-centered-row' }, leave, secondary, primary) : null), { platform: 'bae-m-notice-box', quiet: props.quiet, centered: true, stage: props.stage });
      }
      // The buttons sit on the text's line at the right, secondary first; `buttons: 'below'` puts them on a line of their own under the text.
      var below = props.buttons === 'below';
      var words = h('div', { key: 'w', className: 'bae-m-notice-words' }, noticeWords({ title: title, subtitle: subtitle, opens: props.opens, children: props.children }));
      var buttons = primary || secondary ? h('div', { key: 'b', className: below ? 'bae-m-notice-below' : 'bae-m-notice-buttons' }, secondary, primary) : null;
      // One top row, aligned to the title's line: the words, inline buttons, the ×; `below` buttons are a second row.
      var top = h('div', { className: 'bae-m-notice-top' }, words, below ? null : buttons, dismiss);
      var body = h('div', { className: 'bae-m-notice' }, top, below ? buttons : null);
      // The glyph sits in the row piece's leading column, so a notice among rows shares their text edge.
      var glyph = noticeGlyph(tone, props.icon, { quiet: props.quiet, set: P.glyphs });
      return NoticeBox(tone, false, glyph ? h(P.Item, { lead: glyph }, body) : body, { platform: 'bae-m-notice-box', quiet: props.quiet, centered: false });
    }
    // An error's causes, one a line, in an inset panel with Copy in its corner.
    function ErrorDetails(props) {
      return h('div', { className: 'bae-errdis-panel bae-errdis-panel-hover' },
        h('div', { className: 'bae-errdis-chain' }, h(P.WrappedText, { text: props.details })),
        h(Glyph, { set: P.glyphs, name: 'copy', size: 'small', className: 'bae-errdis-copy', button: 'Copy details' }));
    }
    // Label and value pairs in two columns, the labels in secondary text: a file's facts, a release's fields, an album's credits. `facts` is a list of [label, value] pairs, or text with one "Label: value" a pair, separated by semicolons; a pair with no value is left out. `numeric` names the labels whose values are numbers, drawn in tabular figures (Size).
    function FactsGrid(props) {
      var facts = typeof props.facts === 'string'
        ? props.facts.split(';').map(function (x) { var i = x.indexOf(':'); return [x.slice(0, i).trim(), x.slice(i + 1).trim()]; }).filter(function (f) { return f[0]; })
        : props.facts || [];
      var numeric = list(props.numeric);
      return h('div', { className: cx('bae-m-filedet-grid', props.wide && 'bae-m-filedet-grid-wide') }, facts.filter(function (f) { return f[1]; }).map(function (f) {
        return [h('span', { key: f[0] + 'l', className: 'bae-muted' }, f[0]), h('span', { key: f[0] + 'v', className: numeric.indexOf(f[0]) >= 0 ? 'bae-num' : null }, f[1])];
      }));
    }
    // A popover hanging off the control that opened it. Placed with `top`, it hangs below the control, its arrow on its upper edge pointing up; placed with `bottom`, it opens above, its arrow on its lower edge pointing down. `arrow`: the arrow's middle from the right edge (40). `flush`: no padding, for content that pads itself. `center`: it hangs from the middle of the bottom of the control's box (an element the control's own box positions it in), 8pt under it, its arrow in the middle of its upper edge.
    function Popover(props) {
      var above = props.bottom != null;
      return h('div', { role: P.popoverRole, className: cx('bae-m-popover', props.flush && 'bae-m-popover-flush', props.center && 'bae-m-popover-center'), style: { width: Number(props.width || 360), top: props.top != null ? Number(props.top) : null, bottom: above ? Number(props.bottom) : null, right: props.right != null ? Number(props.right) : null } },
        h('svg', { className: cx('bae-m-popover-arrow', above && 'bae-m-popover-arrow-below'), viewBox: '0 0 14 8', 'aria-hidden': true, style: props.arrow != null ? { right: Number(props.arrow) - 7 } : null },
          h('path', { d: 'M0 8 7 0 14 8' })),
        h('div', { className: 'bae-m-popover-body' }, props.children));
    }
    function StorageUsage(props) { return storageUsage(props, 'm', P.UsageKey, 'on ' + P.deviceName); }
    function TransferLine(props) {
      return h('div', { className: 'bae-m-actline bae-m-actline-xfer' },
        h('div', { className: 'bae-m-actxfer' }, h('span', null, props.label), h('span', { className: 'bae-m-actxfer-end' }, props.count ? h('span', { className: 'bae-muted bae-num' }, props.count) : null,
          props.pausable ? h(P.IconButton, { icon: props.paused ? 'play' : 'pause', size: 'medium', small: true, boxed: true, label: props.paused ? 'Resume' : 'Pause' }) : null)),
        h(P.Progress, { name: props.label, value: props.progress }));
    }
    // The panel lists problems first. A queue wait replaces its count, and Pinning and Moving share the download queue. Downloading metadata counts people and has no Pause.
    function Activity(props) {
      var sec = function (title, body) { return h(P.Section, { title: title }, h(P.Box, null, body)); };
      var row = function (key, body) { return h('div', { key: key, className: 'bae-m-actrow' }, body); };
      // `held` is the queue's pause state; syncing has none.
      var xfer = function (key, label, count, progress, held) {
        return row(key, h(P.TransferLine, { label: label, count: count, progress: progress, pausable: held != null, paused: held }));
      };
      var out = [];
      var problems = kids(props.children).map(function (p, i) { return row('c' + i, p); }).concat([
        props.error ? row('e', h(P.Notice, { quiet: true, dismiss: true, opens: true, tone: 'danger', title: props.error })) : null,
        props.attention ? row('f', h(P.Notice, { quiet: true, dismiss: true, opens: true, tone: 'warning', title: props.attention, action: 'Open sync settings', buttons: 'below' })) : null,
        ].filter(Boolean));
      if (problems.length) out.push(h(React.Fragment, { key: 'a' }, sec('Needs attention', problems)));
      if (props.syncing || props.uploads || props.pins || props.movingToThisDevice || props.metadata) out.push(h(React.Fragment, { key: 't' }, sec('Transfers', [
        props.syncing ? xfer('s', 'Syncing changes', null, null) : null,
        props.uploads ? xfer('u', 'Uploading', props.uploadsWait || props.uploads, props.uploadProgress != null ? props.uploadProgress : 0.4, props.uploadsWait === 'Paused') : null,
        props.pins ? xfer('p', 'Pinning', props.downloadsWait || props.pins, props.pinProgress != null ? props.pinProgress : 0.3, props.downloadsWait === 'Paused') : null,
        props.movingToThisDevice ? xfer('m', 'Moving to ' + P.localDevice, props.downloadsWait || props.movingToThisDevice, props.moveToThisDeviceProgress != null ? props.moveToThisDeviceProgress : 0.2, props.downloadsWait === 'Paused') : null,
        props.metadata ? xfer('d', 'Downloading metadata', props.metadataWait || props.metadata, props.metadataProgress != null ? props.metadataProgress : 0.25) : null].filter(Boolean))));
      // Under Transfers, Open storage manager for the detail.
      if (props.uploads || props.pins || props.movingToThisDevice) out.push(h('div', { key: 'k', className: 'bae-m-actfoot' }, h(P.Button, { size: 'small' }, 'Open storage manager')));
      if (!out.length) out.push(h(React.Fragment, { key: 'i' }, sec(null, row('i', h('div', { className: 'bae-m-actline bae-muted' }, 'Everything is up to date.')))));
      return h('div', { className: 'bae-m-actlist' }, out);
    }
    return { Activity: Activity, TransferLine: TransferLine, UsageKey: usageKey('m'), StorageUsage: StorageUsage, Popover: Popover, FactsGrid: FactsGrid, Notice: Notice, PlaceholderLine: placeholderLine, ErrorDetails: ErrorDetails };
  }
  desktopParts(MAC, desktopStorageSync(MAC));
  var MacActivity = MAC.Activity, MacTransferLine = MAC.TransferLine, MacFactsGrid = MAC.FactsGrid;
  var MacPopover = MAC.Popover, MacNotice = MAC.Notice, MacPlaceholderLine = MAC.PlaceholderLine, MacErrorDetails = MAC.ErrorDetails;
  // A table's columns: "Title:width[:right][:up|:down]", the first taking the room the others leave; `up` or `down` marks the column the table sorts by, ascending or descending. Its header's chevron points up for `up` and down for `down`, as AppKit's sort indicators do.
  function cols(s) { return list(s).map(function (c) { var p = c.split(':'); return { title: p[0], w: Number(p[1] || 100), right: p.indexOf('right') > 1, sort: p.indexOf('up') > 1 ? 'up' : p.indexOf('down') > 1 ? 'down' : null }; }); }
  function tableHead(cs, glyphs) {
    return h('div', { className: 'bae-m-table-head' }, cs.map(function (c, i) { return h(c.plain ? 'span' : 'button', { key: i, type: c.plain ? null : 'button', className: cx('bae-m-table-th', c.right && 'bae-m-table-right') }, c.title, c.sort ? h(Glyph, { set: glyphs, name: 'down', size: 'badge', turn: c.sort === 'up' ? 180 : null, className: 'bae-muted' }) : null); }));
  }
  function tableTemplate(cs) { return cs.map(function (c, i) { return i === 0 ? 'minmax(' + c.w + 'px, 1fr)' : c.w + 'px'; }).join(' '); }
  // The Storage Manager and the Storage sheet use the same layout and states on the desktop platforms.
  function desktopStorageManager(P) {
    // The Storage sheet's file table shows Name, Audio, Size and Kind. It draws the filename in primary text, audio format and size in secondary text, and kind in tertiary text. A filename wider than its column is cut in the middle. The audio column truncates long formats and stays blank for files without audio.
    // Name, Size and Kind sort the table. `sort` marks the column and direction (Name:up by default). `files` supplies semicolon-separated "name|audio|size|kind" entries in display order.
    function ReleaseFileTable(props) {
      var sort = String(props.sort || 'Name:up').split(':');
      var cs = cols('Name:200,Audio:120,Size:80,Kind:130').map(function (c) { if (c.title === sort[0]) c.sort = sort[1] || 'up'; c.plain = c.title === 'Audio' && !P.everyHeadingIsAButton; return c; });
      var rows = entries(props.files).map(function (f, i) {
        return h('div', { key: i, className: cx('bae-m-table-tr', i % 2 && 'bae-m-table-alt') },
          h('div', { className: 'bae-m-table-row' },
            h('span', { className: 'bae-m-table-td' }, h(StorageFileName, { name: f[0] })), h('span', { className: 'bae-m-table-td' }, h('span', { className: 'bae-muted bae-ellipsis' }, f[1] || '')),
            h('span', { className: 'bae-m-table-td' }, h('span', { className: 'bae-muted bae-num' }, f[2])), h('span', { className: 'bae-m-table-td' }, h('span', { className: 'bae-m-tertiary' }, f[3]))));
      });
      return h('div', { style: { display: 'flex', flexDirection: 'column', flex: 1, minWidth: 0, minHeight: 0, padding: '0 var(--space-field-inset)' } },
        h('div', { className: 'bae-m-table', style: { '--bae-cols': tableTemplate(cs) } }, tableHead(cs, P.glyphs), h('div', { className: 'bae-m-table-body' }, rows)));
    }
    // The title and filters share a toolbar with the platform's window controls. `filters`: the choices, All, Local and Cloud unless given; empty draws none, as on the computer that keeps the library.
    function StorageToolbar(props) {
      var search = h(P.SearchField, { kind: 'filter', label: 'Filter', value: props.search, off: props.disabled });
      var inspector = h('span', { className: 'bae-m-storewin-item', role: 'button', 'aria-label': 'Inspector', 'aria-disabled': props.disabled ? true : null },
        h('span', { 'aria-hidden': true }, h(P.IconButton, { icon: 'sidebar', size: 'medium', label: 'Inspector', active: props.inspector, off: props.disabled })));
      var buttons = P.windowControls === 'buttons';
      return h('header', { className: 'bae-m-storewin-bar' },
        h('span', { className: 'bae-m-storewin-title' }, 'Storage Manager'),
        h('span', { className: 'bae-m-storewin-centre' }, props.filters === '' ? null : h(P.SegmentedControl, { options: props.filters || 'All, Local, Cloud', selected: props.filter || 'All', off: props.disabled })),
        buttons ? h('div', { className: 'bae-g-storewin-controls' }, search, inspector, windowButtons(P)) :
          h(React.Fragment, null, h('span', { style: { flex: 1 } }), search, inspector));
    }
    // The Storage Manager's window, its own frame as in the app: the toolbar, then the release list and, while `inspector` is on, the inspector. The list is the MacTable with the MacStorageFooter under it (or, with no library open, the first child alone); the other children are the inspector's, and a window with none draws no inspector column. `empty`: the words the window shows over a table with no releases, such as No matches. `filters` is the toolbar's.
    function StorageWindow(props) {
      var isType = function (c, t) { var p = inner(c); return p && p.type === t; };
      // A sheet or an alert over the window is drawn last, as the window's own child, so its scrim covers the whole window.
      var isModal = function (c) { var p = inner(c); return p && (p.type === P.Alert || p.type === P.SidePause || (p.type === P.Sheet && !!p.props.overlay)); };
      var all = kids(props.children);
      var k = all.filter(function (c) { return !isModal(c); });
      var table = k.filter(function (c) { return isType(c, P.Table); });
      var list = table.length
        ? [h('div', { key: 't', className: 'bae-m-storewin-table' }, table, props.empty ? h('div', { className: 'bae-m-storewin-empty' }, h(P.ContentUnavailable, { title: props.empty })) : null)].concat(k.filter(function (c) { return isType(c, P.StorageFooter); }))
        : k.slice(0, 1);
      var rest = table.length ? k.filter(function (c) { return !isType(c, P.Table) && !isType(c, P.StorageFooter); }) : k.slice(1);
      return h('div', { className: 'bae-m-storewin', style: { width: Number(props.width || 1100), height: Number(props.height || 660) } }, P.windowControls === 'lights' ? macLights() : null,
        h(P.StorageToolbar, { filter: props.filter, filters: props.filters, search: props.search, inspector: props.inspector, disabled: props.disabled }),
        h('div', { className: 'bae-m-storewin-body' },
          h('div', { className: 'bae-m-storewin-list' }, list),
          props.inspector && rest.length ? h('div', { className: 'bae-m-storewin-inspector' }, rest) : null),
        all.filter(isModal));
    }
    // The Storage Manager's release table, AppKit's NSTableView: the header (`columns`), then one row a release, every other row on the hover fill, the `selected` rows (their numbers, from 1, separated by commas) in the accent's tint. `rows` holds the releases, one entry a row with a field a column in the columns' order: the release's title, its artist, media, storage (a MacStorageChip state, with its progress for a state that moves: "uploading 0.62", or the computer it names: "on Ana’s Mac"), files, size and date added. The Release column draws MacReleaseCell and every other column MacStorageCell. `loading`: that many rows still on their way after the given ones, each a placeholder bar in its Release column.
    function Table(props) {
      var cs = cols(props.columns);
      var sel = list(props.selected).map(Number);
      var cell = function (c, v) {
        if (c.title === 'Release') return h(P.ReleaseCell, { title: v });
        if (c.title === 'Storage') { var st = String(v || '').split(' '), names = st[0] === 'on' || st[0] === 'onlyOn'; return h(P.StorageCell, { state: st[0], progress: names ? null : st[1], place: names ? st.slice(1).join(' ') : null }); }
        return h(P.StorageCell, { value: v, numeric: c.title === 'Files' || c.title === 'Size', date: c.title === 'Date added' });
      };
      var rows = entries(props.rows).map(function (r, i) {
        return h('div', { key: i, className: cx('bae-m-table-tr', i % 2 && 'bae-m-table-alt') },
          h('div', { className: cx('bae-m-table-row', sel.indexOf(i + 1) >= 0 && 'bae-m-table-selected') }, cs.map(function (c, j) { return h('span', { key: j, className: 'bae-m-table-td' }, cell(c, r[j])); })));
      });
      for (var n = 0; n < Number(props.loading || 0); n++) {
        var k = rows.length;
        rows.push(h('div', { key: k, className: cx('bae-m-table-tr', k % 2 && 'bae-m-table-alt') },
          h('div', { className: 'bae-m-table-row' }, h('span', { className: 'bae-m-table-td' }, h(P.PlaceholderLine, { width: 180, height: 14, radius: 'radius-bar' })))));
      }
      return h('div', { className: 'bae-m-table', style: { '--bae-cols': tableTemplate(cs), minWidth: cs.reduce(function (n, c) { return n + c.w; }, 0) } }, tableHead(cs, P.glyphs), h('div', { className: 'bae-m-table-body' }, rows));
    }
    // The Release column's cell: the release's 24pt cover beside its title.
    function ReleaseCell(props) { return h('span', { className: 'bae-m-relcell' }, h(Artwork, { title: props.title, size: 24, radius: 'radius-artwork' }), h('span', { className: 'bae-ellipsis' }, props.title)); }
    // Every other column's cell in the Storage Manager's table: its text (`value`: the artist, the media, the date added), a number at the column's end in tabular figures (`numeric`: files, size), a date in tabular figures at its start (`date`: the date added), or the storage column's MacStorageChip (`state`, with `progress` for a state that moves and `place` for one that names a computer).
    function StorageCell(props) {
      if (props.state) return h(P.StorageChip, { state: props.state, progress: props.progress, place: props.place });
      return h('span', { className: cx('bae-m-storecell-text', props.numeric ? 'bae-num bae-m-storecell-num' : props.date && 'bae-num') }, props.value);
    }
    // The Storage column, as MacStorageChip draws it: one word, with no icon. Every state that stands still is a plain word: Local, Pinned and Cloud at rest, Queued, and Waiting and Error in their tone's colour. Only the states with progress (Uploading, Pinning, Moving) are filled chips. Moving: Uploading, Pinning and Moving (to This Mac) fill with `progress`. A pin, upload or move to This Mac waiting its turn shows the chip Queued (`queued`, `uploadQueued`, `moveToThisDeviceQueued`). An upload held by a missing original shows the chip Waiting, in warning (`uploadBlocked`). A pin, move or move to This Mac that failed shows the chip Error, in danger (`downloadFailed`, `moveFailed`, `moveToThisDeviceFailed`). In a library that a computer keeps, the word names the computer (`place`): `on`, the one that keeps the release's files for every device, and `onlyOn`, one that has not sent its import yet, with Only on before the name; on the computer that keeps the library, a release whose original is gone or altered shows Missing (`missing`) or Changed (`changed`), in warning. The inspector says what is queued or moving, what failed, and what an upload waits for. Nothing says how many wait ahead or what holds the queue back. `long`, for a release's Storage sheet (MacStorageBand), names what a waiting or moving change does, as everywhere but the column: Queued to upload, Queued to pin, Queued to move to This Mac, Moving to This Mac….
    function StorageChip(props) {
      var s = props.state || 'cloud';
      // A state that stands still is a word in the row's text; a problem's word takes its tone's colour. Only a state with progress is a filled chip.
      var word = function (tone, label) { return h('span', { className: cx('bae-m-storeword', tone && 'bae-tone-' + tone + ' bae-m-storeword-tone') }, label); };
      if (s === 'uploading' || s === 'pinning' || s === 'detaching') {
        var label = s === 'uploading' ? 'Uploading' : s === 'pinning' ? 'Pinning' : props.long ? 'Moving to ' + P.localDevice + '…' : 'Moving';
        return h('span', { className: 'bae-m-progchip' }, h('span', { className: 'bae-m-progchip-fill', style: { width: (Number(props.progress || 0.4) * 100) + '%' } }), h('span', { className: 'bae-m-progchip-label' }, label));
      }
      if (s === 'downloadFailed' || s === 'moveFailed' || s === 'moveToThisDeviceFailed') return word('danger', 'Error');
      if (s === 'queued' || s === 'uploadQueued' || s === 'moveToThisDeviceQueued') return word(null, props.long ? { queued: 'Queued to pin', uploadQueued: 'Queued to upload', moveToThisDeviceQueued: 'Queued to move to ' + P.localDevice }[s] : 'Queued');
      if (s === 'uploadBlocked') return word('warning', 'Waiting');
      if (s === 'missing' || s === 'changed') return word('warning', s === 'missing' ? 'Missing' : 'Changed');
      if (s === 'on' || s === 'onlyOn') return word(null, s === 'on' ? props.place : 'Only on ' + props.place);
      return word(null, { local: 'Local', pinned: 'Pinned', cloud: 'Cloud' }[s]);
    }
    // A release's transfer that stopped, at the top of the inspector: the kind's icon, title and detail, the cancel mark; under them what happened (`notice`, with `subtitle`) and its buttons. A pin (`pin`) or a move to This Mac (`moveToThisDevice`) that failed shows the notice Could not pin or Could not move to This Mac, with Details and Retry; a move to the cloud (`upload`) names its file in `subtitle` and gives its own `tone` and `action`.
    function FailedTransferRow(props) {
      var kind = props.kind || 'pin';
      var icon = { moveToThisDevice: 'folder', upload: 'arrowUp', pin: 'pin' }[kind];
      var notice = props.notice || (kind === 'moveToThisDevice' ? 'Could not move to ' + P.localDevice : 'Could not pin');
      return h('div', { className: 'bae-m-dlrow' },
        h(P.Item, { lead: h(Glyph, { set: P.glyphs, name: icon, size: 16, weight: 'regular', className: 'bae-muted' }), trail: h(Glyph, { set: P.glyphs, name: 'xcircle', size: 13, weight: 'regular', frame: [15, 18], className: 'bae-muted', button: 'Cancel' }) },
          h('div', { className: 'bae-m-dlrow-text' }, h('span', { className: 'bae-ellipsis' }, props.title || 'Glass Harbor'), h('span', { className: 'bae-muted bae-num bae-m-dlrow-detail' }, props.detail || '9 files · 356 MB'))),
        h(P.Notice, { quiet: true, tone: props.tone || 'danger', title: notice, subtitle: props.subtitle, secondary: props.secondary === undefined ? 'Details' : props.secondary || null, action: props.action || 'Retry', buttons: props.subtitle ? 'below' : null }));
    }
    // A release's export or save in the inspector: the export mark, the release's title, its files and size (`detail`, with the save's preset), and the state in words; when it was queued (`ago`) and the cancel mark. `state` is `queued` or `active`, `save` marks a save, and a running one shows its `percent`. A `failed` one has no state line: under it the notice Export failed, with Details and Cancel this export.
    function OutputRow(props) {
      var state = props.state || 'queued';
      var words = state === 'active' ? (props.save ? 'Saving' : 'Exporting') : props.save ? 'Queued to save' : 'Queued to export';
      var trail = [
        h('span', { key: 'ago', className: 'bae-m-dlrow-ago' }, props.ago || '1m ago'),
        h(Glyph, { key: 'cancel', set: P.glyphs, name: 'xcircle', size: 13, weight: 'regular', frame: [15, 18], className: 'bae-muted', button: 'Cancel this export' })
      ];
      return h('div', { className: 'bae-m-dlrow' },
        h(P.Item, { lead: h(Glyph, { set: P.glyphs, name: 'export', size: 16, weight: 'regular', className: 'bae-muted' }), trail: trail },
          h('div', { className: 'bae-m-dlrow-column' },
            h('span', { className: 'bae-ellipsis' }, props.title || 'Glass Harbor'),
            h('span', { className: 'bae-muted bae-num bae-m-detail' }, props.detail || '9 files · 356 MB'),
            state === 'failed' ? null : h('span', { className: 'bae-muted bae-num bae-m-detail bae-m-dlrow-state' }, h('span', null, words), state === 'active' ? h('span', null, props.percent) : null))),
        state === 'failed' ? h(P.Notice, { quiet: true, tone: 'danger', title: 'Export failed', subtitle: 'Cancel it, then try again.', secondary: 'Details', action: 'Cancel this export', buttons: 'below' }) : null);
    }
    // One transfer queue under the Storage Manager's list (`kind`: uploads, pins or exports), in secondary text: its arrow, an image named for its queue, then its rate (`rate`) or in its place what holds the whole queue back (`wait`: Paused, Waiting for network, Waiting for Wi-Fi, Retrying at 6:40 PM), and the Pause button, or Resume while the person has paused it (`wait` Paused).
    var QUEUE_PAUSE = { uploads: 'Pause uploads', pins: 'Pause downloads', exports: 'Pause exports' };
    // The arrow names its queue, as the app's glyph does.
    var QUEUE_NAME = { uploads: 'Uploads', pins: 'Downloads', exports: 'Exports' };
    // The widest text each queue's rate can show, whose width the rate keeps so a changing value never moves the row (rules native-views-draw-fast-changing-values).
    var QUEUE_WIDEST = { uploads: '999.9 MB/s', pins: '999.9 MB/s', exports: '100%' };
    function TransferQueueRate(props) {
      var kind = props.kind || 'uploads', wait = props.wait, paused = wait === 'Paused', label = QUEUE_PAUSE[kind];
      return h('span', { className: 'bae-m-storefoot-q' },
        h(Glyph, { set: P.glyphs, name: kind === 'exports' ? 'export' : kind === 'uploads' ? 'arrowUp' : 'arrowDown', size: 'small', frame: [11, 11], className: kind === 'exports' ? null : 'bae-accent', label: QUEUE_NAME[kind] }),
        wait ? h('span', null, wait) : props.rate != null ? h('span', { className: 'bae-num bae-m-storefoot-rate' }, h('span', { 'aria-hidden': true }, QUEUE_WIDEST[kind]), h('span', null, props.rate)) : null,
        h(Glyph, { set: P.glyphs, name: paused ? 'play' : 'pause', size: 'chip', weight: 'bold', button: paused ? label.replace('Pause', 'Resume') : label }));
    }
    // Under the list: how many releases, the total, then each queue with work (`uploads`, `pins`, `exports`: its rate; `pins` is empty while the queue runs a move to This Mac, which reports no rate, and its place stays) as P.TransferQueueRate, with what holds it back (`uploadsWait`, `pinsWait`, `exportsWait`).
    function StorageFooter(props) {
      return h('div', { className: 'bae-m-storefoot' },
        h('span', null, props.releases || '8 releases', props.total ? ' · Total: ' + props.total : ''),
        h('span', { style: { flex: 1 } }),
        props.uploads ? h(P.TransferQueueRate, { kind: 'uploads', rate: props.uploads, wait: props.uploadsWait }) : null,
        props.pins != null ? h(P.TransferQueueRate, { kind: 'pins', rate: props.pins, wait: props.pinsWait }) : null,
        props.exports ? h(P.TransferQueueRate, { kind: 'exports', rate: props.exports, wait: props.exportsWait }) : null);
    }
    // A release's upload, pin or move to This Mac in the inspector: the counts line with Cancel, then bytes, rate and a bar. The first count is strong in the accent when its files are moving, and plain while the transfer only waits (`waiting`); the last of several is muted.
    function TransferSummary(props) {
      var kind = props.kind || 'upload';
      var parts = list(props.counts);
      return h('div', { className: 'bae-m-tsum' },
        h('div', { className: 'bae-m-tsum-line' },
          h('span', { className: 'bae-m-tsum-counts' }, parts.map(function (p, i) { return h(React.Fragment, { key: i }, i ? h('span', { className: 'bae-muted' }, ' · ') : null, h('span', { className: i === 0 && !props.waiting ? 'bae-strong bae-accent' : i > 0 && i === parts.length - 1 ? 'bae-muted' : null }, p)); })),
          h('span', { style: { flex: 1 } }), props.cancel === false ? null : h(P.Button, { size: 'small' }, 'Cancel')),
        props.bytes ? h(P.TransferReadout, { kind: kind, bytes: props.bytes, rate: props.rate, progress: props.progress }) : null);
    }
    // A transfer's bytes and rate over its 4pt bar, AppKit's own view, since both change many times a second: the bytes moved (`bytes`) at the start and the rate (`rate`, or for a move to This Mac the current file's bytes) at the end, in secondary tabular figures, then the bar filled to `progress` in the accent; `kind: 'pin'` names the bar Pinning, `kind: 'moveToThisDevice'` names it Moving to This Mac…, and an upload's is Uploading.
    function TransferReadout(props) {
      var name = props.kind === 'pin' ? 'Pinning' : props.kind === 'moveToThisDevice' ? 'Moving to ' + P.localDevice + '…' : 'Uploading';
      return h('div', { className: 'bae-m-readout' },
        h('div', { className: 'bae-m-readout-line' }, h('span', null, props.bytes), h('span', null, props.rate)),
        h('div', { className: 'bae-m-readout-bar' }, h(ProgressBar, { value: Number(props.progress || 0.3), label: name })));
    }
    function StorageFileName(props) {
      var line = props.name.replace(/\r\n|[\n\r\f\u0085\u2028\u2029]/g, ' ');
      var row = React.useRef(null), fullName = React.useRef(null);
      var [shown, setShown] = React.useState(line);
      var [fontsReady, setFontsReady] = React.useState(false);
      useFontsReady(function () { setFontsReady(true); });
      React.useLayoutEffect(function () {
        var measure = function () {
          var offer = row.current.getBoundingClientRect().width;
          setShown(cutText(fullName.current).cut(offer).cut ?? line);
        };
        measure();
        // The available width and the font can change independently.
        var observer = new ResizeObserver(measure);
        observer.observe(row.current);
        observer.observe(fullName.current);
        return function () { observer.disconnect(); };
      }, [line, fontsReady]);
      return h('div', { ref: row, className: cx('bae-m-filerow-name', props.color), 'aria-hidden': props.hidden },
        h('span', { ref: fullName, className: 'bae-m-filerow-full-name', 'data-cut': 'middle', 'data-cut-start': P.middleCutStart }, line),
        h(CutWords, { text: line, cut: shown === line ? null : shown }));
    }
    // On the computer that keeps the library, a release's original files that are gone (`missing`) or altered since import (`changed`), each a file's name or a count (`10 files`), and what the person can do about them. The Storage sheet shows it, and the inspector does with `inspector`, as a row of its own.
    function OriginalNotice(props) {
      var files = props.missing || props.changed, many = originalsMany(files);
      var notice = h(P.Notice, Object.assign({ tone: 'warning', quiet: props.inspector, action: P.revealFolder, buttons: 'below' }, props.missing
        ? { title: files + (many ? ' are missing' : ' is missing'), subtitle: many ? 'Put them back in their folder, or connect the drive they are on.' : 'Put it back in its folder, or connect the drive it is on.' }
        : { title: files + (many ? ' have changed' : ' has changed'), subtitle: (many ? 'Put the original files back' : 'Put the original file back') + ', or delete this release and import it again.' }));
      return props.inspector ? h('div', { className: 'bae-m-dlrow' }, notice) : notice;
    }
    // One file in the inspector: a mark for queued to upload (`queued`), to pin (`pin-queued`) or to move to This Mac (`move-queued`), all dashed, sending, pinning or moving to This Mac (`moving`, a ring filling), or the file a move stopped on (`error`, in danger) or an upload waits for (`waiting`, in warning), or an original that is gone (`missing`) or altered (`changed`) on the computer that keeps the library, in warning; its name and size. The mark is the only thing on the row that says where the file stands, so its words lead the row's name. The inspector's list makes each row one button, named by the mark's words, the file's name and its size; `selected` is the chosen row, in the accent's tint.
    function FileRow(props) {
      var s = props.state || 'rest';
      var label = { queued: 'Queued to upload', 'pin-queued': 'Queued to pin', 'move-queued': 'Queued to move to ' + P.localDevice, sending: 'Uploading', pinning: 'Pinning', moving: 'Moving to ' + P.localDevice + '…', error: 'Could not move to the cloud', waiting: 'Waiting for a file', missing: 'Missing', changed: 'Changed' }[s];
      // A stopped file's mark is the tone's status glyph in the row's body text, regular, as the app draws StatusGlyph with no font of its own, framed in the lead column's square.
      var bang = function (tone) { return h(StatusGlyph, { tone: tone, set: P.glyphs, size: tokenPoints('type-body-size'), weight: 'regular', frame: [tokenPoints('size-lead'), tokenPoints('size-lead')] }); };
      var queued = s === 'queued' || s === 'pin-queued' || s === 'move-queued';
      var download = s === 'pinning' || s === 'moving';
      var mark = s === 'rest' ? null : s === 'error' ? bang('danger') : s === 'waiting' || s === 'missing' || s === 'changed' ? bang('warning') :
        queued ? h('svg', { width: 16, height: 16, viewBox: '0 0 16 16', role: 'img', 'aria-label': label, className: 'bae-muted' }, h('circle', { cx: 8, cy: 8, r: 6, fill: 'none', stroke: 'currentColor', strokeWidth: 1.75, strokeDasharray: '2 2' })) :
        h(P.ProgressRing, { value: props.progress ?? 0.4, label: label });
      // The button takes its name from the mark's words, the file's name and its size, so the mark is no element of its own.
      return h('div', { role: 'button', 'aria-label': [label, props.name, props.size].filter(Boolean).join(', '), 'aria-selected': props.selected ? 'true' : null, className: cx('bae-m-filerow', props.selected && 'bae-m-filerow-selected') },
        h(P.Item, { lead: mark ? h('span', { 'aria-hidden': true, style: { display: 'contents' } }, mark) : null, trail: h('span', { className: 'bae-muted bae-num' }, props.size) },
          h(StorageFileName, { name: props.name, hidden: true, color: cx(queued && 'bae-muted', (s === 'sending' || download) && 'bae-accent') })));
    }
    function FileDetails(props) {
      return h('div', { className: 'bae-m-filedet' },
        h('div', { className: 'bae-m-filedet-head' }, h('span', { className: 'bae-ellipsis' }, props.name), h(Glyph, { set: P.glyphs, name: 'xcircle', size: 'medium', className: 'bae-muted', button: 'Close file details' })),
        h(P.FactsGrid, { facts: [['Folder', props.folder], ['Kind', props.kind], ['Format', props.format], ['Size', props.size]], numeric: 'Size' }));
    }
    // The progress ring: a file's transfer in the Storage Manager's inspector, the title bar's Activity button and the import list's identifying button. `value` from 0 to 1 fills it clockwise from the top in the accent over a hairline; `turns` turns a quarter arc in place of a share; with neither, the track alone shows. `label` makes the ring a progress bar that VoiceOver calls so; without one, what surrounds it names it.
    function ProgressRing(props) {
      return progressRing(16, props);
    }
    return {
      StorageWindow: StorageWindow, StorageToolbar: StorageToolbar, Table: Table, ReleaseCell: ReleaseCell,
      StorageCell: StorageCell, StorageChip: StorageChip, StorageFooter: StorageFooter, TransferQueueRate: TransferQueueRate,
      TransferSummary: TransferSummary, TransferReadout: TransferReadout, FileRow: FileRow, FileDetails: FileDetails,
      FailedTransferRow: FailedTransferRow, OutputRow: OutputRow, ProgressRing: ProgressRing, ReleaseFileTable: ReleaseFileTable,
      OriginalNotice: OriginalNotice
    };
  }
  desktopParts(MAC, desktopStorageManager(MAC));
  var MacProgressRing = MAC.ProgressRing, MacTransferQueueRate = MAC.TransferQueueRate, MacStorageChip = MAC.StorageChip;
  var MacTransferReadout = MAC.TransferReadout, MacFileDetails = MAC.FileDetails, MacFileRow = MAC.FileRow;
  var MacReleaseCell = MAC.ReleaseCell, MacStorageCell = MAC.StorageCell, MacStorageFooter = MAC.StorageFooter;
  var MacStorageToolbar = MAC.StorageToolbar, MacTransferSummary = MAC.TransferSummary, MacFailedTransferRow = MAC.FailedTransferRow;
  var MacOutputRow = MAC.OutputRow, MacOriginalNotice = MAC.OriginalNotice;
  var MacTable = MAC.Table, MacStorageWindow = MAC.StorageWindow, MacReleaseFileTable = MAC.ReleaseFileTable;
  var MacUsageKey = MAC.UsageKey, MacStorageUsage = MAC.StorageUsage;
