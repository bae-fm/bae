  // ---- Import (macOS) ----
  // The Import components that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopImport(P) {
    // A search or filter field: the magnifier, in a square its icon size wide as the app frames it, then the text. `kind`: `search` (the default), the title bar's rounded field, 300pt wide; `filter`, a toolbar's 160pt field; `inline`, a field with no box that fills the rest of its row. `label` names it and shows while it is empty (Search unless given); `value` is the text typed. `focused` rings the search field in the accent; `off` dims a field that has nothing to filter and takes no typing.
    function SearchField(props) {
      var kind = props.kind || 'search', label = props.label || 'Search';
      return h('span', { className: cx('bae-m-sfield', 'bae-m-sfield-' + kind, props.focused && 'bae-m-sfield-focused', props.off && 'bae-off') },
        h(Glyph, { set: P.glyphs, name: 'search', size: kind === 'search' ? 'medium' : 'small', square: true, className: kind === 'filter' ? null : 'bae-m-tertiary' }),
        h('input', { type: 'text', className: 'bae-m-bareinput', defaultValue: props.value || '', placeholder: label, 'aria-label': label, spellCheck: false, disabled: props.off ? true : null }));
    }
    // A line of progress in the surrounding font: the phase, a bar filling the rest of the line, and an optional count. No `value` is a wait of no known length.
    function ProgressLine(props) {
      var value = props.value == null || props.value === '' ? NaN : Number(props.value);
      return h('div', { className: 'bae-m-pline' },
        h('span', { className: 'bae-m-pline-label' }, props.label),
        h(ProgressBar, { value: isNaN(value) ? null : value, className: 'bae-m-pline-bar', label: props.label }),
        props.detail ? h('span', { className: 'bae-m-pline-detail' }, props.detail) : null);
    }
    // Every catalog that describes a release, as a wrapped row of links to each catalog's page, in the order core lists them (`records`: catalog names, comma-separated).
    // `buttons`: each is a button that opens the page, as on a found album's card, rather than a link.
    // Each link ends in arrow.up.right at the chip text's small image scale, which draws it at 8.3 points, in the 12 point square the app frames it in.
    function RecordLinks(props) {
      return h('span', { className: 'bae-m-reclinks' }, list(props.records).map(function (s) { return h(props.buttons ? 'button' : 'a', props.buttons ? { key: s, type: 'button', className: 'bae-m-reclink bae-m-reclink-button' } : { key: s, href: '#', className: 'bae-m-reclink' }, s, h(Glyph, { set: P.glyphs, name: 'external', size: 8.3, frame: [12, 12] })); }));
    }
    return { RecordLinks: RecordLinks, SearchField: SearchField, ProgressLine: ProgressLine };
  }
  desktopParts(MAC, desktopImport(MAC));
  var MacSearchField = MAC.SearchField, MacProgressLine = MAC.ProgressLine;
  // A file's transfer ring in the Storage Manager's inspector, filling clockwise from the top in the accent over a hairline: `value` from 0 to 1, for a file moving to or from storage or one bae is pinning. `label` names the ring for VoiceOver; without one, the row around it names it.
  function MacProgressRing(props) {
    var C = 2 * Math.PI * 6;
    return h('svg', { width: 16, height: 16, viewBox: '0 0 16 16', className: 'bae-accent', role: props.label ? 'img' : null, 'aria-label': props.label || null, 'aria-hidden': props.label ? null : true },
      h('circle', { cx: 8, cy: 8, r: 6, fill: 'none', stroke: 'var(--hairline)', strokeWidth: 2 }),
      h('circle', { cx: 8, cy: 8, r: 6, fill: 'none', stroke: 'currentColor', strokeWidth: 2, strokeDasharray: (C * Number(props.value)) + ' ' + C, transform: 'rotate(-90 8 8)' }));
  }
  // Found, Imported and Skipped, each a tab named with its count, `tab` the one open (Found unless given).
  function MacImportTabs(props) {
    var tab = props.tab || 'Found';
    var counts = { Found: props.found || '0', Imported: props.imported || '0', Skipped: props.skipped || '0' };
    return h('div', { className: 'bae-m-isb-tabs', role: 'tablist' }, ['Found', 'Imported', 'Skipped'].map(function (t) { var on = t === tab; return h('span', { key: t, role: 'tab', 'aria-selected': on, 'aria-label': t + ', ' + counts[t], className: cx('bae-m-isb-tab', on && 'bae-m-isb-tab-on') }, h('span', null, t), h(StatusChip, { tone: on ? 'accent' : 'neutral' }, counts[t])); }));
  }
  // The identifying ring: how much of the batch is identified (`value`, 0 to 1) in the accent, with round ends, over a strong hairline.
  function identifyingRing(value) {
    var C = 2 * Math.PI * 6;
    return h('svg', { width: 14, height: 14, viewBox: '0 0 16 16', 'aria-hidden': true },
      h('circle', { cx: 8, cy: 8, r: 6, fill: 'none', stroke: 'var(--hairline-strong)', strokeWidth: 2 }),
      h('circle', { cx: 8, cy: 8, r: 6, fill: 'none', stroke: 'var(--accent)', strokeWidth: 2, strokeLinecap: 'round', strokeDasharray: (C * Number(value)) + ' ' + C, transform: 'rotate(-90 8 8)' }));
  }
  // The import list's filter row: the Filter field, the narrowed count, then its buttons: the identifying ring (`identifying`, how far it has got), importing and scanning, each opening what it stands for, and the ⋯ menu with its dot while a filter is on (`filtered`).
  function MacImportFilterRow(props) {
    var ind = function (label, className, child, extra) { return h('button', Object.assign({ type: 'button', className: cx('bae-plainbtn', 'bae-m-isb-ind', className), 'aria-label': label, title: label }, extra), child); };
    return h('div', { className: 'bae-m-isb-filter' },
      h(MacSearchField, { kind: 'inline', label: 'Filter', value: props.filter }),
      props.narrowed ? h('span', { className: 'bae-muted bae-num bae-m-detail' }, props.narrowed) : null,
      // Once text is typed, ⓧ empties the field.
      props.filter ? ind('Clear filter', 'bae-m-tertiary', h(Glyph, { set: 'mac', name: 'removefill', size: 'medium' })) : null,
      props.identifying ? ind('Identifying', null, identifyingRing(props.identifying)) : null,
      props.importing ? ind('Importing…', 'bae-muted', h(Glyph, { set: 'mac', name: 'saveAs', size: 'medium' })) : null,
      // The button's name says what the spinner shows, so the spinner is not read on its own, as the app's button reads.
      props.scanning ? ind('Scanning folders', null, h('span', { 'aria-hidden': true, style: { display: 'flex' } }, h(MacSpinner, { size: 12 }))) : null,
      ind('Sorting, filtering and watched folders', 'bae-muted', [h(Glyph, { key: 'g', set: 'mac', name: 'ellipsis', size: 'medium' }), props.filtered ? h('span', { key: 'd', className: 'bae-m-isb-dot' }) : null], { 'aria-haspopup': 'menu' }));
  }
  // The left column: the tabs, the filter row, then the rows, or `empty`, the line an empty list shows.
  function MacImportSidebar(props) {
    return h('div', { className: 'bae-m-isb', style: props.narrow ? { width: 410 } : null },
      h(MacImportTabs, { tab: props.tab, found: props.found, imported: props.imported, skipped: props.skipped }),
      h('div', { className: 'bae-divider' }),
      h(MacImportFilterRow, { filter: props.filter, narrowed: props.narrowed, identifying: props.identifying, importing: props.importing, scanning: props.scanning, filtered: props.filtered }),
      h('div', { className: 'bae-divider' }),
      props.empty ? h(MacContentUnavailable, { title: props.empty }) : h('div', { className: 'bae-m-isb-list' }, props.children));
  }
  // The release a folder holds, as the import pane shows it beside its cover: the title (`placeholder` when the draft has none yet, in secondary text), the artist, then the release lines: the edition line (`edition`), the copy line (`copy`) and the audio line (`audio`, written with plain spaces and hyphens, as VoiceOver speaks it; the component draws it with no-break ones, as the app does, and gives the plain words as the line's aria-label).
  function MacImportReleaseSummary(props) {
    return h('div', { className: 'bae-m-isummary' },
      h('div', { className: cx('bae-m-isummary-title', props.placeholder && 'bae-muted') }, props.placeholder ? 'Album title' : props.title),
      props.artist ? h('div', { className: 'bae-m-isummary-artist' }, props.artist) : null,
      props.edition ? h('div', { className: 'bae-m-isummary-facts' }, props.edition) : null,
      props.copy ? h('div', { className: 'bae-m-isummary-audio' }, props.copy) : null,
      props.audio ? h('div', { className: 'bae-m-isummary-audio', 'aria-label': props.audio }, noBreakAudio(props.audio)) : null);
  }
  // The audio line as the Mac app draws it: each fact keeps to one line, with no-break spaces and hyphens inside it, between the " · " and " and " that join the facts.
  function noBreakAudio(audio) {
    function fact(text) { return text.replace(/ /g, '\u00a0').replace(/-/g, '\u2011'); }
    return audio.split(' · ').map(function (group) { return group.split(' and ').map(fact).join(' and '); }).join(' · ');
  }
  // A way to answer a folder that waits on you, under the releases Identify found: a small button (`title`) over a line saying what it does (`subtitle`).
  function MacAnswerAction(props) {
    return h('div', { className: 'bae-m-answer' }, h(MacButton, { size: 'small', off: props.off }, props.title), h('span', { className: 'bae-m-answer-sub' }, props.subtitle));
  }
  // One catalog a typed search still waits on, under the results: a spinner and "Searching {catalog}…", or, once it failed, the warning status glyph, the catalog's name (`reason` on hover) and Retry. The glyph takes the line's detail text, regular, as the app draws StatusGlyph with no font of its own.
  function MacSearchSourceLine(props) {
    var name = props.catalog || 'Discogs';
    return h('div', { className: 'bae-m-srcline' },
      props.failed
        ? [h(StatusGlyph, { key: 'g', tone: 'warning', set: 'mac', size: tokenPoints('type-detail-size'), weight: 'regular', label: 'Failed' }),
           h('span', { key: 'n', className: 'bae-m-tertiary', title: props.reason || null }, name),
           h('button', { key: 'r', type: 'button', className: 'bae-plainbtn bae-accent' }, 'Retry')]
        : [h(MacSpinner, { key: 's', size: 11 }), h('span', { key: 'n', className: 'bae-m-tertiary' }, 'Searching ' + name + '…')]);
  }
  // The Import section before any folder is added: the line that says what to do, Import folder…, and Add Discogs key… while bae has no Discogs key it can use (`discogs` hides it).
  function MacImportEmptyState(props) {
    return h('div', { className: 'bae-m-iempty' },
      h('div', { className: 'bae-m-iempty-line' }, 'Add a folder to import music from'),
      h('div', { className: 'bae-m-iempty-actions' }, h(MacButton, null, 'Import folder…'), props.discogs ? null : h(MacButton, null, 'Add Discogs key…')));
  }
  // The Import window's content: the list column (the first child, a MacImportSidebar) beside the pane, which holds the other children. `noSelection`: no folder is picked, and the pane says so in place of the children.
  function MacImportWindow(props) {
    var k = kids(props.children);
    return h('div', { className: 'bae-m-isplit' }, k[0],
      props.noSelection ? h('div', { className: 'bae-m-ipane-empty' }, h(MacContentUnavailable, { title: 'Select a folder', description: 'Choose a scanned folder to search for metadata' }))
        : h('div', { className: 'bae-m-ipane' }, k.slice(1)));
  }
  // A group of folders, a button that folds the group: chevron and the folder's name.
  function MacImportGroupHeader(props) {
    return h('button', { type: 'button', className: 'bae-plainbtn bae-m-igh', 'aria-expanded': !props.closed }, h(Glyph, { set: 'mac', name: 'down', size: 'small', square: true, className: 'bae-m-tertiary', point: props.closed ? 'forward' : null }), h('span', { className: 'bae-ellipsis' }, props.name));
  }
  // One candidate: cover, title over artist (or the folder's name), then while it imports or uploads the step or the upload with its bar, the trailing badge or wait mark. `error` is a skipped folder's reason, under the title and artist or the folder's name.
  function MacImportRow(props) {
    var trail = props.badge ? h(StatusChip, { tone: props.badgeTone || 'warning' }, props.badge)
      : props.state === 'identifyQueued' || props.state === 'importQueued' ? h(Glyph, { set: 'mac', name: 'clock', size: 'small', frame: [12, 12], className: 'bae-muted', label: props.state === 'importQueued' ? 'Queued to import' : 'Queued to identify' })
      : props.state === 'identifying' ? h(MacSpinner, { size: 12 }) : null;
    var line1 = props.folder ? h('div', { className: 'bae-m-irow-folder' }, h(Glyph, { set: 'mac', name: 'folder', size: 'medium', frame: [13, null], className: 'bae-muted' }), h('span', { className: 'bae-mono bae-ellipsis' }, props.folder))
      : h('div', { className: 'bae-m-irow-t' }, h('span', { className: cx('bae-ellipsis', !props.title && 'bae-muted') }, props.title || 'Album title'), props.record ? h(Glyph, { set: 'mac', name: 'external', size: 'medium', frame: [13, 13], className: 'bae-muted', label: 'Identified' }) : h('span', { className: 'bae-m-irow-noarrow' }));
    var line2 = props.folder ? null : h('div', { className: 'bae-m-irow-sub bae-ellipsis' }, props.artist);
    var step = props.state === 'importing' ? h('div', { className: 'bae-m-irow-step' }, h(MacProgressLine, { label: props.step || 'Reading files…', value: props.progress == null ? 0.4 : props.progress }))
      : props.state === 'uploading' ? h('div', { className: 'bae-m-irow-step' }, h(MacProgressLine, { label: 'Uploading', value: props.progress == null ? 0.4 : props.progress }))
      : null;
    var line3 = props.error ? h('div', { className: 'bae-m-irow-sub bae-ellipsis' }, props.error) : null;
    return h('div', { className: cx('bae-m-irow', props.grouped && 'bae-m-irow-grouped', props.selected && 'bae-m-irow-selected') },
      props.grouped ? h('span', { className: 'bae-m-irow-rail' }) : null,
      h(Artwork, { title: props.cover || props.title || props.folder, size: 'size-row-artwork', radius: 'radius-artwork', missing: props.noCover }),
      h('div', { className: 'bae-m-irow-text' }, line1, line2, step, line3), h('span', { style: { flex: 'none', marginLeft: 'auto' } }, trail));
  }
  // Above the right pane: the tab chip, a button that goes to that tab; the folder glyph, a button that reveals the folder in Finder, 15 by 12 as the app's folder symbol is framed; the folder's name.
  function MacImportFolderLine(props) {
    return h('div', { className: 'bae-m-ifl' }, h('button', { type: 'button', className: 'bae-plainbtn bae-m-ifl-tab' }, h(StatusChip, { tone: 'accent' }, props.tab || 'Found')), h(Glyph, { set: 'mac', name: 'down', point: 'forward', size: 'small', className: 'bae-m-tertiary' }), h(Glyph, { set: 'mac', name: 'folder', size: 'medium', className: 'bae-muted', button: 'Reveal in Finder' }), h('span', { className: 'bae-ellipsis bae-strong', style: { fontSize: 'var(--type-heading-size)', lineHeight: 'var(--type-heading-line-height)' } }, props.folder));
  }
  // Where an import goes, one choice of two, as the person last chose it: This Mac or Cloud. One stored choice, shown wherever Import is (the draft card, the bulk pane's Import row) and in Settings → Import, so changing it in one place changes it in all.
  function MacImportDestination(props) { return h(MacPopUpButton, { label: 'Import to', value: props.to, off: props.off }); }
  // A field drawn as the value it holds until the pointer is over it or it has focus, for the draft's values and a track's cells: `label` names it, `placeholder` shows while it is empty. `large` sets it in the album title's size; `quiet` draws its value in the tertiary colour, as the album year.
  // `fit`: as wide as its value, up to its column's edge, and 96pt while empty, for a field in a list row and the album title and year. `off`: dimmed and disabled, as a field in a disabled fieldset is.
  function MacInlineField(props) {
    var field = React.useRef(null);
    React.useLayoutEffect(function () {
      if (!props.large) return;
      var input = field.current;
      var measure = function () {
        // Determine overflow with the normal spacing, before tightening the visible title.
        input.classList.remove('bae-m-icell-tight');
        input.classList.toggle('bae-m-icell-tight', input.scrollWidth > input.clientWidth);
      };
      measure();
      var observer = new ResizeObserver(measure);
      observer.observe(input);
      input.addEventListener('input', measure);
      return function () {
        observer.disconnect();
        input.removeEventListener('input', measure);
      };
    }, [props.large, props.fit, props.value]);
    return h('input', { ref: field, type: 'text', disabled: props.off ? true : null, className: cx('bae-m-icell', props.large && 'bae-m-icell-large', props.quiet && 'bae-m-icell-quiet', props.fit && 'bae-m-icell-fit'), defaultValue: props.value || '', placeholder: props.placeholder, 'aria-label': props.label, spellCheck: false });
  }
  // A ruled heading over a part of a form: Release, Images, Files, Credits.
  function MacFormHeading(props) { return h('div', { className: 'bae-m-formhead' }, props.children); }
  // The release editor's top row: Identify with Automatic, Search and the Metadata menu, whose label is the ellipsis symbol in the button's body text, regular, framed to the button's height, then the action row: for `actions` `import`, where the import goes (`cloud`, `to`) and Import, or Retry import (`retry`), or neither (`blank`); for `save`, Cancel (disabled until `changed`) and Save.
  function MacIdentifyBar(props) {
    var save = props.actions === 'save';
    return h('div', { className: 'bae-m-idraft-actions' },
      h('span', { className: 'bae-strong bae-muted' }, 'Identify'), h(MacButton, { off: !!props.reading }, 'Automatic'), h(MacButton, { off: !!props.reading }, 'Search'), h(MacButton, { menu: true, label: 'Metadata', off: !!props.reading }, h(Glyph, { set: 'mac', name: 'ellipsis', weight: 'regular', size: tokenPoints('type-body-size'), frame: [null, tokenPoints('size-control')] })),
      h('span', { className: 'bae-m-idraft-trail' },
      props.cloud && !save ? h(MacImportDestination, { to: props.to, off: !!props.reading }) : null,
      // `reading`: the line a save or an import shows while it reads a file on this device before it writes (the audio file a CUE sheet is newly bound to), before the buttons, which are off until the read ends, as the Metadata menu is.
      props.reading ? h('span', { key: 'r', className: 'bae-m-idraft-reading bae-muted' }, h(MacSpinner, { size: 14, label: props.reading })) : null,
      save ? [h(MacButton, { key: 'c', off: !props.changed || !!props.reading }, 'Cancel'), h(MacButton, { key: 's', kind: 'primary', off: !!props.reading }, 'Save')] : props.blank ? null : h(MacButton, { kind: 'primary', off: !!props.reading }, props.retry ? 'Retry import' : 'Import')));
  }
  // A dropdown for picking several things and adding new ones, as the artist field's picker does for people: the picked rows (`picked`, each a row that ends in ✕), then a label (`suggestedLabel`, Suggested) over rows the person may pick instead (`suggested`), then the label `searchLabel` (Search) over the search field (`placeholder`, `query`), then what the search found (`found`, rows that pick), then `note`, one line in secondary text where more found rows would be (what the search could not ask), and last the Add row (`add`: the words of the new thing, as typed). Rows are `MacLibraryRow`s; the dropdown hangs from the middle of the bottom of what opens it (`MacPopover`'s `center`). The labels, the note and the Add row start where the rows' pictures start.
  function MacPickList(props) {
    var label = function (t) { return h(MacSearchSection, { key: t, title: t }); };
    var rows = function (nodes) { return kids(nodes); };
    return h(MacPopover, { center: true, flush: true, width: 360 },
      h('div', { className: 'bae-m-picklist' },
        rows(props.picked),
        props.suggested && rows(props.suggested).length ? [label(props.suggestedLabel || 'Suggested'), rows(props.suggested)] : null,
        label(props.searchLabel || 'Search'),
        h('div', { className: 'bae-m-picklist-field' }, h(MacTextField, { placeholder: props.placeholder, value: props.query, label: props.fieldLabel || 'Search', labelHidden: true })),
        rows(props.found),
        props.note ? h('div', { className: 'bae-m-picklist-note' }, props.note) : null,
        props.add ? h('button', { type: 'button', className: 'bae-plainbtn bae-accent bae-m-idraft-add bae-m-picklist-add' }, h(Glyph, { set: 'mac', name: 'add', size: 'small' }), props.add) : null));
  }
  // The artist picker's people: `credits` are the field's credits, each a person row ending in ✕, with the chip a credit that adds a person carries (`Juno Vale:New`; that person has no picture yet); `suggested` are library people who share a New credit's name; `query` is what the person typed; `found` are the library people it finds, separated by semicolons, each with the other name it matched after a colon (`Mara Quill:Mara Quil`, shown as Also known as) or what their catalog record says of them after a bar (`Mara Quill Quartet|jazz quartet, NO`); `catalog` are the people MusicBrainz and Discogs find that the library doesn't hold, the same way, after the library's and drawn as the same rows. `catalogs` says where the catalogs' answer stands: `searching` draws a loading row in the catalog people's place, and `unreachable` names the catalogs bae cannot reach, in one line there. A name ending in ! has no picture. Found, catalog and suggested rows end in › and pick the person; the dropdown never opens a person's page. The Add row names the typed words.
  function MacPeoplePicker(props) {
    var person = function (item, key, mode) {
      var said = item.split('|'), head = said[0], about = said.slice(1).join('|') || null;
      var bare = /!$/.test(head.split(':')[0]), parts = head.replace('!', '').split(':'), name = parts[0], more = parts.slice(1).join(':');
      var credit = mode === 'credit';
      return h(MacLibraryRow, { key: key, title: name, chip: credit ? more || null : null, subtitle: !credit && more ? 'Also known as ' + more : about, missing: bare || (credit && !!more), chevron: !credit, remove: credit });
    };
    var group = function (str, mode) { return list(str).map(function (t, i) { return person(t, mode + i, mode); }); };
    var people = function (str, mode) { return String(str || '').split(';').map(function (t) { return t.trim(); }).filter(Boolean).map(function (t, i) { return person(t, mode + i, mode); }); };
    var found = people(props.found, 'found').concat(people(props.catalog, 'catalog'), props.catalogs === 'searching' ? [h(MacLibraryRow, { key: 'loading', loading: true })] : []);
    var note = props.catalogs === 'unreachable' ? 'bae cannot reach ' + list(props.unreachable || 'MusicBrainz,Discogs').join(' or ') + '.' : null;
    return h(MacPickList, { picked: group(props.credits, 'credit'), suggested: group(props.suggested, 'suggested'), placeholder: 'Find a person, or type a new name', query: props.query, fieldLabel: 'Person', found: found, note: note, add: props.query ? 'Add \u201c' + props.query + '\u201d as a new person' : null });
  }
  // An artist field, a button that opens the artist picker, drawn as its value until the pointer is over it, like MacInlineField: the artists (`artist`) and their chip (`chip`), New for an artist the import adds, or a count of them (1 new), in the accent, and none when every artist is in the library; `placeholder` in the tertiary colour while it names none (Album artist unless given). `inherited`: a track that takes the album's artists shows Album artist in the tertiary colour. `secondary` draws the artists in secondary text, as the album identity does; `column` fills its column, as a track row's does.
  // `picker`: the field open, with its `MacPeoplePicker` hanging from the middle of the field's bottom: the people's props as a JSON object ({"credits": "Mara Quill,Juno Vale:New", "suggested": …, "query": …, "found": …, "catalog": …, "catalogs": …}). The field then names the credits, and its chip counts the ones that carry New.
  function MacAlbumArtistField(props) {
    var picker = typeof props.picker === 'string' ? JSON.parse(props.picker) : props.picker;
    var credits = picker ? list(picker.credits).map(function (c) { return c.split(':'); }) : null;
    var artist = credits ? credits.map(function (c) { return c[0]; }).join(' & ') : props.artist;
    var added = credits ? credits.filter(function (c) { return c[1] === 'New'; }).length : 0;
    var chip = credits ? (added === 0 ? null : credits.length === 1 ? 'New' : added + ' new') : props.chip;
    var none = props.inherited || !artist;
    var field = h('button', { type: 'button', className: cx('bae-plainbtn', 'bae-m-iartist', picker && 'bae-m-iartist-on', props.column && 'bae-m-iartist-column', props.secondary && 'bae-muted') },
      none ? h('span', { className: 'bae-m-tertiary' }, props.inherited ? 'Album artist' : props.placeholder || 'Album artist')
        : [h('span', { key: 'a', className: 'bae-ellipsis' }, artist), chip ? h(StatusChip, { key: 'c', tone: 'accent' }, chip) : null]);
    return picker ? h('span', { className: cx('bae-m-iartist-open', props.column && 'bae-m-iartist-open-column') }, field, h(MacPeoplePicker, picker)) : field;
  }
  // The album the release files under (spec §3.7 step 6, §3.8): Album, then the pop-up showing the album as it stands (`album`): New album, the library album its records name, or one picked. `open` draws its menu: the album as it stands, New album when that album is the library's (`inLibrary`), Use the release’s album when the person picked another (`picked`), a line, then Choose another album…, which searches the library's albums.
  // `off`: the pop-up turned off, while a save reads a file and a pick would cancel it.
  function MacAlbumPicker(props) {
    var items = [props.album].concat(props.inLibrary ? ['New album'] : [], props.picked ? ['Use the release’s album'] : [], ['-', 'Choose another album…']).join(',');
    return h('div', { className: 'bae-m-idraft-album' }, h('span', { className: 'bae-muted' }, 'Album'), h(MacPopUpButton, { value: props.album, label: 'Album', open: props.open, items: items, off: props.off }));
  }
  // The release's cover (a plain tile when it has none) beside its identity: the album title and year as fields and the album artist; then what the card it sits in puts under them, its children: the folder's audio line and the album picker.
  function MacReleaseIdentity(props) {
    return h('div', { className: 'bae-m-idraft-head' },
      props.cover ? h('button', { type: 'button', className: 'bae-plainbtn bae-m-idraft-cover', 'aria-label': 'Change cover', disabled: !!props.coverOff }, h(Artwork, { title: props.cover, size: 132, radius: 'radius-artwork' })) : h(Artwork, { size: 132, radius: 'radius-artwork', missing: true }),
      h('div', { className: 'bae-m-idraft-id' },
        h(MacInlineField, { label: 'Album title', value: props.title, placeholder: 'Album title', large: true, fit: true }),
        h(MacAlbumArtistField, { artist: props.artist, chip: props.artistChip, picker: props.artistPicker, secondary: true }),
        h(MacInlineField, { label: 'Album year', value: props.year, placeholder: 'Album year', quiet: true, fit: true }),
        kids(props.children)));
  }
  // The folder's audio as the scan read it (spec §3.6: codec, sample rate, bit depth or bitrate, channels), the identity's line under the year.
  function audioLine(audio) { return audio ? h('div', { key: 'audio', className: 'bae-m-tertiary bae-m-idraft-audio' }, audio) : null; }
  // What Discogs says about the pressing that no other field holds: each detail with its remove button, then the menu that adds one more, named Add detail: after a detail it shows + Add in the accent, and with none, alone beside the row's name, + Add detail.
  // ⊗, which removes one entry of a list, named for the entry (`what`), as xmark.circle.fill in the editor. `off`: dimmed and disabled.
  function removeEntry(what, off) { return h(MacIconButton, { icon: 'removefill', size: 'medium', small: true, faint: true, label: 'Remove ' + what, off: off }); }
  // + and the words, in the accent: the one control every list of the Release grid adds an entry with. `menu`: it opens a menu of what can be added. `inline`: it follows entries on their line, and says Add; on its own it says what it adds. `off`: dimmed and disabled.
  function addEntry(label, menu, inline, off) {
    return h('button', { type: 'button', disabled: off || null, 'aria-haspopup': menu ? 'menu' : null, 'aria-label': label, title: label, className: 'bae-plainbtn bae-accent bae-m-idraft-add' }, h(Glyph, { set: 'mac', name: 'add', size: 'small' }), inline ? 'Add' : label);
  }
  function discogsDetails(details, off) {
    return h('span', { className: 'bae-m-idraft-details' },
      details.map(function (d) { return h('span', { key: d, className: 'bae-m-idraft-detail' }, d, removeEntry(d, off)); }),
      addEntry('Add detail', true, details.length > 0, off));
  }
  // The release's fields under a Release heading: Year, Media, Label with its catalog number, Country, Barcode, Status, Packaging and Details, the typed ones as fields and the chosen ones as pop-ups; a field or a single choice shows — while empty. `off`: every field, stepper and button is disabled, as while a save reads a file.
  function MacReleaseFields(props) {
    // A fact chosen from a menu shows its value as plain text, or the form's dash.
    var off = !!props.off;
    var face = function (label, value) { return h('button', { type: 'button', disabled: off || null, role: 'combobox', 'aria-expanded': false, 'aria-label': label, className: cx('bae-plainbtn', !value && 'bae-m-tertiary') }, value || '—'); };
    var field = function (label, value) { return h(MacInlineField, { label: label, value: value, placeholder: '—', fit: true }); };
    // A list kept one row per entry (labels, barcodes): its name on the first row only, each entry with ⊗, then Add on its own line under the last row; with none, Add alone beside the name.
    var rows = function (name, entries, draw, noun) {
      var addLine = addEntry('Add ' + name.toLowerCase(), false, false, off);
      if (!entries.length) return [[name, addLine]];
      return entries.map(function (e, i) { return [i === 0 ? name : '', h('span', { className: 'bae-m-idraft-fields' }, draw(e), removeEntry(noun(e), off))]; }).concat([['', addLine]]);
    };
    // `media`: each carrier with how many of it there are, as "2×CD", comma-separated; a carrier alone is one. Each is its name, ×count, a MacStepper and ⊗, on one line, then Add, a menu of the carriers not yet listed; with no carrier it says Add medium.
    var media = list(props.media).map(function (m) { var p = m.split('×'); return p.length > 1 ? { count: p[0], carrier: p[1] } : { count: '1', carrier: p[0] }; });
    var mediaLine = h('span', { className: 'bae-m-idraft-entry bae-m-idraft-media' },
      media.map(function (m) { return h('span', { key: m.carrier, className: 'bae-m-idraft-entry' }, h('span', null, m.carrier), h('span', { className: 'bae-muted bae-num' }, '×' + m.count), h(MacStepper, { label: 'Number of ' + m.carrier, value: m.count, off: off }), removeEntry(m.carrier, off)); }),
      addEntry('Add medium', true, media.length > 0, off));
    // `countryOpen`: the countries the Country menu lists, drawn open under its face, with the dash for none first and the countries under their heading.
    var country = props.countryOpen
      ? h('span', { className: 'bae-m-idraft-pop' }, face('Country', props.country), h('div', { className: 'bae-m-idraft-popmenu' }, h(MacMenu, null, h(MacMenuItem, null, '—'), h(MacMenuItem, { heading: true }, 'Countries'), list(props.countryOpen).map(function (c) { return h(MacMenuItem, { key: c, checked: c === props.country, highlighted: c === props.country }, c); }))))
      : face('Country', props.country);
    var grid = [['Year', field('Year', props.year)], ['Media', mediaLine]]
      // `labels`: each label with the catalog number it gives the pressing, as "Name|Catalog", comma-separated.
      .concat(rows('Label', list(props.labels), function (l) { var p = l.split('|'); return [h(React.Fragment, { key: 'n' }, field('Label', p[0])), h(React.Fragment, { key: 'c' }, field('Catalog number', p[1] || ''))]; }, function (l) { var p = l.split('|'); return p[0] || p[1]; }))
      .concat([['Country', country]])
      // `barcodes`: comma-separated, each a row.
      .concat(rows('Barcode', list(props.barcodes), function (b) { return field('Barcode', b); }, function (b) { return b; }))
      .concat([['Status', face('Status', props.status)], ['Packaging', face('Packaging', props.packaging)], ['Details', discogsDetails(list(props.details), off)]]);
    var cells = h('div', { className: 'bae-m-idraft-grid' }, grid.map(function (r, i) { return [h('span', { key: 'l' + i, className: 'bae-muted' }, r[0]), h('span', { key: 'v' + i, className: 'bae-m-idraft-cell' }, r[1])]; }));
    return h('div', { className: 'bae-m-relfields' },
      h(MacFormHeading, null, 'Release'),
      // A disabled fieldset disables every field and button in the grid, which dims the fields and the plain buttons; each ⊗ and stepper takes `off`, which dims it.
      off ? h('fieldset', { disabled: true, 'aria-disabled': true, style: { display: 'contents' } }, cells) : cells);
  }
  // The release's identity and its fields, as both cards draw them under their lead: the cover and identity with the audio line and the album picker, then the Release grid.
  function releaseHeader(props) {
    return [
      h(MacReleaseIdentity, { key: 'id', cover: props.cover, coverOff: !!props.reading, title: props.title, artist: props.artist, artistChip: props.artistChip, artistPicker: props.artistPicker, year: props.year },
        audioLine(props.audio),
        props.album ? h(MacAlbumPicker, { key: 'album', album: props.album, inLibrary: props.albumInLibrary, picked: props.albumPicked, open: props.albumOpen, off: !!props.reading }) : null),
      h(MacReleaseFields, { key: 'fields', year: props.pressingYear, media: props.media, labels: props.labels, country: props.country, countryOpen: props.countryOpen, barcodes: props.barcodes, status: props.status, packaging: props.packaging, details: props.details, off: !!props.reading })];
  }
  // The release editor, one component in the import pane and in the album's Edit release sheet; its `actions` row is the only difference. `actions` `import`: where the import goes (`cloud`, `to`) and Import, or Retry import (`retry`), or neither while the folder has nothing to import (`blank`), with the folder's `check` and the audio a picked release leaves out (`leftOut`) in warning notices under that row. `actions` `save`: Cancel once something changed (`changed`), and Save. `reading`: the file a save or an import reads before it writes, while the cover, Unlink, the Metadata menu and the album pop-up are off, since a click on any of them would cancel the save, and the identity, the fields, the track table and the Files list are off too. Everything off is dimmed but the cover. Then, in both: the release's identity and fields; the records under a rule, with Unlink; the folder's or release's images (`images`); the track table, the children (side headings, CUE captions and track rows); the Files list (`files`). `searching`: the first child, identification's results (MacFindOnline), stands in place of the card until a pick or Back, and the images, the track table and the Files list stay under it.
  function MacReleaseEditor(props) {
    var k = kids(props.children), leftOut = list(props.leftOut);
    var tracks = props.searching ? k.slice(1) : k;
    function editable(children) {
      return props.reading ? h('fieldset', { disabled: true, 'aria-disabled': true, style: { display: 'contents' } }, children) : children;
    }
    return h('div', { className: 'bae-m-reditor' },
      props.searching ? k[0] : h('div', { className: 'bae-m-card bae-m-idraft' },
        h(MacIdentifyBar, { actions: props.actions, blank: props.blank, retry: props.retry, cloud: props.cloud, to: props.to, changed: props.changed, reading: props.reading }),
        props.check && props.actions !== 'save' ? h(MacNotice, { tone: 'warning', title: props.check }) : null,
        // `leftOut`: the folder's audio files that no track of the picked release matches, comma-separated, which the import leaves out. A warning notice says so, names each file, and offers Pick another release…, which opens Search.
        leftOut.length > 0 && props.actions !== 'save' ? h(MacNotice, { tone: 'warning', title: 'Audio left out', subtitle: 'No track on this release matches ' + (leftOut.length === 1 ? 'this file, so it stays' : 'these files, so they stay') + ' out of your library. To import ' + (leftOut.length === 1 ? 'it' : 'them') + ', pick another\u00a0release.', action: 'Pick another release…' }, leftOut.map(function (f) { return h('div', { key: f, className: 'bae-mono bae-ellipsis' }, f); })) : null,
        editable(releaseHeader(props)),
        props.records ? h('div', { className: 'bae-m-idraft-records' }, h(MacRecordLinks, { records: props.records }), h('span', { style: { flex: 1 } }), h('button', { type: 'button', className: 'bae-plainbtn bae-accent', disabled: !!props.reading }, 'Unlink')) : null),
      props.images ? h(MacImportImages, { images: props.images }) : null,
      tracks.length ? editable(h(MacImportTable, null, tracks)) : null,
      props.files ? editable(h(MacReleaseFiles, { files: props.files })) : null);
  }
  // A skipped folder's card, read-only: why bae can't import it (`reason`) in a warning notice where Import would be, then its cover and what its tags call the release (`title`, `artist`), or its `folder` name when they call it nothing.
  function MacInvalidCandidateCard(props) {
    return h('div', { className: 'bae-m-card bae-m-idraft' },
      h(MacNotice, { tone: 'warning', title: props.reason }),
      h('div', { className: 'bae-m-idraft-head' },
        h(Artwork, { title: props.cover, size: 132, radius: 'radius-artwork', missing: !props.cover }),
        props.title ? h(MacImportReleaseSummary, { title: props.title, artist: props.artist }) : h('span', { className: 'bae-mono' }, props.folder)));
  }
  // The folder's images under the release: a ruled Images heading, then each image at 128pt, a button named by its file that opens the lightbox at it (`images`: "artwork title|file name", comma-separated).
  function MacImportImages(props) {
    return h('div', { className: 'bae-m-ifiles' }, h(MacFormHeading, null, 'Images'),
      h('div', { className: 'bae-m-iimages' }, list(props.images).map(function (t) { var p = t.split('|'); return h('button', { key: t, type: 'button', className: 'bae-plainbtn bae-m-iimage', 'aria-label': p[1] }, h(Artwork, { title: p[0], size: 128, radius: 'radius-artwork' })); })));
  }
  // One file of a release: its name in mono and its size at the right. `kind`: `opens` (the default), a document or a track sheet, a button named by its file that opens it; `audio`, a track that plays, with its Play button before the size; `other`, a file that opens nothing. `damaged`: why the file is damaged, marked in the warning colour; a damaged file opens nothing.
  function MacReleaseFileRow(props) {
    var kind = props.kind || 'opens', opens = kind === 'opens' && !props.damaged;
    var stack = useStackFit(), name = stack.fit('name');
    return h(opens ? 'button' : 'div', { ref: stack.ref, 'data-stack': true, type: opens ? 'button' : null, className: cx(opens && 'bae-plainbtn', 'bae-m-ifile'), 'aria-label': opens ? props.name : null },
      h('span', { className: 'bae-mono bae-m-ifile-name', 'data-cut': 'middle', 'data-key': 'name', style: name ? { width: name.width } : null }, h(CutWords, { text: props.name, cut: name && name.cut })),
      props.damaged ? h('span', { className: 'bae-m-ifile-damaged' }, h(StatusGlyph, { tone: 'warning', set: 'mac', size: 'small', weight: 'semibold' }), props.damaged) : null,
      h('span', { 'aria-hidden': true }),
      kind === 'audio' ? h(Glyph, { set: 'mac', name: 'play', size: 'chip', weight: 'bold', frame: [10, null], className: 'bae-muted bae-m-ifile-play', button: 'Play' }) : null,
      h('span', { className: 'bae-m-tertiary bae-m-ifile-size' }, props.size || ''));
  }
  // The release's files that are no track (a rip log, a track sheet that carves no tracks; never an image bae can show), or on a skipped folder's pane every file but its images: a ruled Files heading, then a row per file (`files`: "name|size[|kind]", comma-separated, where kind is `other`, `audio` or `damaged:why`, and a file with none opens).
  // A kind of `ignored:audio` is a CUE sheet the person set to Ignored, which carves no tracks, so it sits in its place in the list as its caption, its place pop-up reading Ignored and its FILE line playing from `audio`, and the person can place it back.
  function MacReleaseFiles(props) {
    return h('div', { className: 'bae-m-ifiles' }, h(MacFormHeading, null, 'Files'),
      h('div', null, list(props.files).map(function (f) {
        var p = f.split('|'), kind = p[2] || '', damaged = kind.indexOf('damaged:') === 0;
        if (kind.indexOf('ignored:') === 0) return h(MacImportSheetCaption, { key: p[0], disc: 'Ignored', sheet: p[0], bound: kind.slice('ignored:'.length) });
        return h(MacReleaseFileRow, { key: p[0], name: p[0], size: p[1], kind: damaged ? null : kind || null, damaged: damaged ? kind.slice('damaged:'.length) : null });
      })));
  }
  // The mapping table: Source | Track | Title | Artist | Length, a side's eyebrow, CUE captions and rows.
  // The table spaces each side's eyebrow, as the app's table does: 2pt above the first side and 16pt above the others, 6pt under each.
  function MacImportTable(props) {
    var side = 0;
    var rows = kids(props.children).map(function (c, i) {
      var p = inner(c);
      return p && p.type === MacEyebrow ? h('div', { key: 'side' + i, className: cx('bae-m-itable-side', side++ === 0 && 'bae-m-itable-side-first') }, c) : c;
    });
    return h('div', { className: 'bae-m-itable-scroll' }, h('div', { className: 'bae-m-itable' }, h('div', { className: 'bae-m-itable-row bae-m-itable-head' }, ['Source', 'Track', 'Title', 'Artist', 'Length'].map(function (t) { return h('span', { key: t, className: 'bae-m-eyebrowtxt' }, t); })), rows));
  }
  // `start`: a CUE image's track, its source cell where the track starts in the image (the sheet's caption names the image once). `listed`: the length the source lists, after the measured `length` in the warning colour, when the two are over 3 s apart, so the row says what disagrees. The title and the artist are fields; an artist the track inherits from the album leaves its field empty, showing Album artist.
  // `added`: a track a save adds and has not made yet, which plays nothing, so it has no Play button. Its column stays, empty, so the source keeps the other rows' edge.
  function MacImportTrackRow(props) {
    return h('div', { className: cx('bae-m-itable-row', 'bae-m-itable-track', props.playing && 'bae-m-itable-playing') },
      h('span', { className: 'bae-m-isrc' }, props.added ? h('span', { className: 'bae-m-isrc-noplay', 'aria-hidden': true }) : h(Glyph, { set: 'mac', name: props.playing ? 'stop' : 'play', size: 'chip', weight: 'bold', frame: [10, 16], className: props.playing ? 'bae-accent' : 'bae-muted', button: props.playing ? 'Stop' : 'Play' }), props.start != null ? h('span', { className: 'bae-num bae-muted' }, props.start) : h('span', { className: 'bae-mono bae-ellipsis' }, props.file)),
      h('span', { className: 'bae-num' }, props.position),
      h('span', { className: 'bae-m-itable-cell' }, h(MacInlineField, { label: 'Title', value: props.title, placeholder: 'Untitled' })),
      h('span', { className: 'bae-m-itable-cell' }, h(MacAlbumArtistField, { artist: props.artist, chip: props.artistChip, picker: props.artistPicker, inherited: props.inherited, placeholder: 'Artist', column: true })),
      h('span', { className: 'bae-num', style: { justifySelf: 'end', textAlign: 'right' } }, props.length, props.listed ? h('span', { className: 'bae-warning', title: 'Listed length' }, ' ' + props.listed) : null));
  }
  // A row of texts laid out as SwiftUI's HStack lays it out, for a board row whose app cuts its texts. The row (`data-stack`) offers its children the room its gaps leave, in turn, the least flexible first, each an equal share of what is left, and each takes what it needs of its share. A text (`data-cut`: `tail`, or `middle` for a file name) takes its whole width when it fits; otherwise AppKit cuts it to the most characters that fit with an ellipsis, at the end, or in the middle with half from each end and the end taking the odd one, and the text takes the width it then draws. A row inside the row (`data-stack`) takes what its own children take, and any other child keeps its own width.
  // `fit(key)` gives the text whose `data-key` is key its width and the cut words to draw, nil while the row draws every text whole to measure it: at first, and again once the page's fonts load.
  function useStackFit() {
    var row = React.useRef(null), fit = React.useState(null);
    React.useEffect(function () {
      var live = true;
      document.fonts.ready.then(function () { if (live) fit[1](null); });
      return function () { live = false; };
    }, []);
    React.useLayoutEffect(function () { if (!fit[0] && row.current) fit[1](stackFit(row.current)); });
    return { ref: row, fit: function (key) { return fit[0] && fit[0][key]; } };
  }
  function stackFit(row) {
    var fits = {};
    var gap = function (el) { return parseFloat(window.getComputedStyle(el).columnGap) || 0; };
    var node = function (el) {
      if (el.hasAttribute('data-cut')) return cutText(el);
      if (el.hasAttribute('data-stack')) {
        var kids = Array.prototype.map.call(el.children, node);
        return { kids: kids, gap: gap(el), flex: kids.reduce(function (sum, k) { return sum + k.flex; }, 0) };
      }
      return { width: el.getBoundingClientRect().width, flex: 0 };
    };
    var place = function (n, offer) {
      if (n.kids) {
        var room = offer - n.gap * (n.kids.length - 1), taken = n.gap * (n.kids.length - 1);
        n.kids.slice().sort(function (x, y) { return x.flex - y.flex; }).forEach(function (k, i, order) {
          var w = place(k, room / (order.length - i));
          room -= w;
          taken += w;
        });
        return taken;
      }
      if (!n.cut) return n.width;
      var shown = n.cut(offer);
      fits[n.key] = shown;
      return shown.width;
    };
    var style = window.getComputedStyle(row);
    place(node(row), row.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight));
    return fits;
  }
  // A cut text's words: the cut words drawn, named by the whole text, as AppKit names a cut label by its whole text.
  function CutWords(props) {
    if (!props.cut) return props.text;
    return h('span', { 'aria-label': props.text }, props.cut);
  }
  // A `data-cut` text as `stackFit` measures it, drawn whole: its width, and how it cuts to an offer. Words in several runs (a sourced value's catalogs) cut at the offer's edge.
  function cutText(el) {
    var range = document.createRange();
    range.selectNodeContents(el);
    var whole = range.getBoundingClientRect().width, text = el.childNodes.length === 1 && el.firstChild.nodeType === 3 ? el.firstChild : null;
    var cut = function (offer) {
      if (whole <= offer + 0.5) return { cut: null, width: whole };
      if (!text) return { cut: null, width: offer };
      var original = text.data;
      var segments = Array.from(new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment(original), function (part) { return part.segment; });
      var middle = el.getAttribute('data-cut') === 'middle';
      var words, width;
      // The glyph beside the ellipsis can kern against it. Measure the line
      // the browser will draw with the ellipsis in place.
      for (var kept = segments.length - 1; kept >= 0; kept--) {
        var head = middle ? Math.floor(kept / 2) : kept, tail = kept - head;
        // Spend space next to the ellipsis on the suffix when the prefix ends in a space.
        while (middle && head > 0 && /^\s$/u.test(segments[head - 1])) {
          head--;
          tail++;
        }
        words = segments.slice(0, head).join('') + '…' + segments.slice(segments.length - tail).join('');
        text.data = words;
        range.selectNodeContents(text);
        width = range.getBoundingClientRect().width;
        if (width <= offer) break;
      }
      text.data = original;
      return { cut: words, width: width };
    };
    return { key: el.getAttribute('data-key'), width: whole, flex: whole, cut: cut };
  }
  // What the import pane says while its import waits in line: a clock and the words, in secondary text, where a running import draws its step and bar.
  function MacImportQueuedLine(props) {
    return h('div', { className: 'bae-m-iqueued bae-muted' }, h(Glyph, { set: 'mac', name: 'clock', size: 13, frame: [15, 15] }), props.label || 'Queued to import');
  }
  // A CUE sheet's caption: the pop-up of which side or disc the sheet is on (Side A on a record or cassette, Disc 1 elsewhere), CUE, the sheet's name (a button that opens it in the viewer), → and the pop-up of the audio its FILE line is bound to.
  function MacImportSheetCaption(props) {
    var stack = useStackFit(), bound = props.bound || 'Choose audio…';
    // A name draws as `stackFit` cuts it, and its whole text names it.
    var name = function (key) { var f = stack.fit(key); return { 'data-cut': 'middle', 'data-key': key, style: { flex: 'none', overflow: 'hidden', whiteSpace: 'pre', width: f ? f.width : null } }; };
    var words = function (key, text) { var f = stack.fit(key); return h(CutWords, { text: text, cut: f && f.cut }); };
    return h('div', { ref: stack.ref, 'data-stack': true, className: 'bae-m-icue' },
      h('button', { type: 'button', role: 'combobox', 'aria-label': 'Side or disc', 'aria-expanded': false, className: 'bae-plainbtn bae-m-icue-disc' }, h('span', { className: 'bae-strong' }, props.disc), h(Glyph, { set: 'mac', name: 'down', size: 'badge' })),
      h('span', { className: 'bae-m-detail bae-muted', style: { flex: 'none' } }, 'CUE'),
      h('button', Object.assign({ type: 'button', className: 'bae-plainbtn bae-mono' }, name('s')), words('s', props.sheet)),
      h('span', { className: 'bae-m-tertiary', 'aria-hidden': true }, '→'),
      // The pop-up of an unbound sheet keeps Choose audio… whole.
      props.unbound
        ? h('button', { type: 'button', role: 'combobox', 'aria-label': 'Audio file', 'aria-expanded': false, className: 'bae-plainbtn bae-mono bae-warning', style: { flex: 'none' } }, 'Choose audio…')
        : h('button', Object.assign({ type: 'button', role: 'combobox', 'aria-label': 'Audio file', 'aria-expanded': false, className: 'bae-plainbtn bae-mono bae-muted' }, name('a')), words('a', bound)));
  }
  // Find online: Back (a button) and Identify, the Discogs bar, then Automatic and Search, each heading a button that opens its section, one open at a time; the open section's heading is the current one, as the Mac marks it selected. `automatic`: the Automatic run's state, `not-started`, `working`, `failed`, `nothing-found` or `found` (the default); `chips`, `titleSearch` and `offered`: its identifier band (MacIdentifierBand). `sentence`: why the folder waits on the person, heading Automatic over a rule. The children fill Search when it is open, and follow the band in Automatic, or follow Search manually when nothing was found.
  function MacFindOnline(props) {
    var open = props.open || 'Automatic';
    var head = function (t, status) { return h('button', { type: 'button', 'aria-label': t, 'aria-expanded': open === t, 'aria-current': open === t ? 'true' : null, className: cx('bae-plainbtn', 'bae-m-fo-sec', open !== t && props.dimmed === t && 'bae-m-fo-dim') }, h(Glyph, { set: 'mac', name: 'down', size: 'badge', square: true, className: 'bae-m-tertiary', point: open === t ? null : 'forward' }), h('span', { className: 'bae-m-eyebrowtxt' }, t), status ? h('span', { className: 'bae-m-fo-status' }, status) : null); };
    var k = kids(props.children);
    var auto = props.automatic || 'found';
    return h('div', { className: 'bae-m-card bae-m-fo' },
      h('div', { className: 'bae-m-fo-head' }, h('button', { type: 'button', className: 'bae-plainbtn bae-accent bae-m-fo-back' }, h(Glyph, { set: 'mac', name: 'down', point: 'backward', size: 'small' }), 'Back'), h('span', { className: 'bae-strong', style: { position: 'absolute', left: 0, right: 0, margin: '0 auto', textAlign: 'center', pointerEvents: 'none' } }, 'Identify')),
      h('div', { className: 'bae-divider' }),
      // The Discogs bar is the shared notice: its title, what to do, Open settings and the × that dismisses it.
      props.discogsBar ? h('div', { style: { padding: 'var(--space-group)' } }, h(MacNotice, { tone: 'info', title: 'Add Discogs to find more pressings', subtitle: 'Many regional releases, reissues and vinyl pressings are only on Discogs. Tokens are free: create one in your Discogs account settings.', action: 'Open settings', dismiss: true })) : null,
      // Automatic's header ends in what its run has to say: the spinner while it works, the warning glyph when it failed, 0 when nothing matched.
      head('Automatic', auto === 'working' ? h(MacSpinner, { size: 11 }) : auto === 'failed' || auto === 'failure-lines' || auto === 'error' ? h(StatusGlyph, { tone: 'warning', set: 'mac', size: 'small', weight: 'semibold', label: 'Failed' }) : auto === 'nothing-found' ? h(StatusChip, null, '0') : auto === 'queued' ? h(Glyph, { set: 'mac', name: 'clock', size: 'small', className: 'bae-muted', label: 'Queued' }) : auto === 'no-signals' || auto === 'awaiting-catalog' ? h('span', { className: 'bae-m-idchip-dashmark', role: 'img', 'aria-label': 'Nothing to run' }) : null),
      open === 'Automatic' && auto !== 'unread' ? h('div', { className: 'bae-m-fo-body' }, automaticContent(auto, props.sentence, props.chips ? { chips: props.chips, titleSearch: props.titleSearch, offered: props.offered, scanning: props.scanning } : null, k, props.failures)) : null,
      h('div', { className: 'bae-divider' }),
      head('Search', null),
      open === 'Search' ? h('div', { className: 'bae-m-fo-body' }, k) : null);
  }
  // Automatic's section from its run's state: before any run, Search manually alone; otherwise the sentence over a rule, the run's identifier band (`band`, the band's props) over a rule, then No results, Search manually and the children (the way to answer) when nothing matched, or else the children (what the run found).
  function automaticContent(auto, sentence, band, found, failures) {
    var searchManually = function (key) { return h(MacButton, { key: key }, 'Search manually'); };
    var zone = function (key, below, content) { return h('div', { key: key, className: cx('bae-m-fo-empty', below ? 'bae-m-fo-empty-below' : 'bae-m-fo-empty-alone') }, content); };
    if (auto === 'not-started') return zone('z', false, searchManually('s'));
    // Before the run has a band: queued waits on the identification queue, and a folder with nothing to look up offers Search manually.
    if (auto === 'queued') return zone('z', false, [h('span', { key: 'q', className: 'bae-muted' }, 'Queued to be identified'), h(MacButton, { key: 'c', size: 'small' }, 'Cancel')]);
    if (auto === 'no-signals') return zone('z', false, [sentence ? h('span', { key: 't', style: { textAlign: 'center' } }, sentence) : h('span', { key: 't', className: 'bae-muted' }, 'No Disc ID, barcode, or catalog number found'), searchManually('s'), found]);
    // A run bae broke on its own side: a quiet centred notice with Details, which opens the error's words, and Retry.
    if (auto === 'error') return h('div', { key: 'z', className: 'bae-m-fo-error' }, h(MacNotice, { layout: 'centered', quiet: true, tone: 'warning', title: 'Could not identify this folder.', secondary: 'Details', action: 'Retry' }));
    return [
      sentence ? h('div', { key: 's' }, sentence) : null,
      sentence ? h('div', { key: 'r', className: 'bae-divider' }) : null,
      band ? h(MacIdentifierBand, Object.assign({ key: 'b' }, band)) : null,
      band ? h('div', { key: 'd', className: 'bae-divider' }) : null,
      auto === 'nothing-found' ? h('div', { key: 'n', className: 'bae-m-fo-empty bae-m-fo-empty-below' }, h('span', { className: 'bae-muted' }, 'No results'), searchManually('s'), found) : null,
      // A catalog number to turn on is all the folder offers: the band's chips, and below them only the way to answer.
      auto === 'awaiting-catalog' ? h('div', { key: 'a', className: 'bae-m-fo-empty bae-m-fo-empty-below' }, found) : null,
      // A lookup failed and the ones that answered found nothing: each failure no chip shows, a line each, with one Retry beneath.
      auto === 'failure-lines' ? h('div', { key: 'l', className: 'bae-m-fo-failures' }, String(failures || '').split('|').filter(Boolean).map(function (f) { return h('div', { key: f, className: 'bae-m-fo-failure' }, h(StatusGlyph, { tone: 'warning', set: 'mac', size: 'small', weight: 'semibold', label: 'Failed' }), h('span', null, f)); }), h(MacButton, { kind: 'borderless' }, 'Retry')) : null,
      auto === 'nothing-found' || auto === 'awaiting-catalog' || auto === 'failure-lines' ? null : h(React.Fragment, { key: 'f' }, found)];
  }
  // One identifier the folder's files state, in one of three looks (`state`): `off`, an outline, for an identifier the run leaves out, struck out or not yet put in, such as a catalog number the folder offers that no release confirms; `on` (the default), the hover fill, for one the run asks about; `found`, the accent's tint, for one that found releases. `dash`: a dash after the label for an identifier the files leave out, with no fill and no ring.
  // The label is in the chip type, the value on a dark inset of the chip's fill in the detail type. A chip of several values (" · "-separated, the files' ISRCs) shows the first, then a +N button that opens a popover listing every one, a line each; `moreShown` draws that popover open, after the chip. The band sets `moreOpen` instead, which shows the button open and leaves the popover to the band.
  // `toggles`: the chip is a button that leaves its identifier out of the run or puts it back. `fields`: the title search's words, "Artist=…,Title=…", each name followed by its field in place of the label and value.
  // `trailing`: what follows the value while a lookup of it is out or has failed, in the chip's look: `searching`, Searching… in the chip type in tertiary text; `failed`, the warning status glyph (`reason` on hover) and the Retry button, arrow.clockwise in the accent, a compact space apart, both at the small icon size.
  // The words a chip carries while what feeds it is out: a catalog asked about its value (`searching`), the Disc ID or the ISRCs still being read off the folder (`reading`), the title search waiting on the identifiers' lookups (`waiting`).
  var WAITS = { searching: 'Searching…', reading: 'Reading…', waiting: 'Waiting…' };
  function MacIdentifierChip(props) {
    var st = props.state || 'on';
    var values = String(props.value || '').split(' · '), several = values.length > 1;
    // A chip that toggles is one button, which VoiceOver reads as its parts with a comma between: "Barcode, 0 41234 56789 2", then Searching… while a lookup is out.
    var name = props.toggles ? [props.label, props.value, WAITS[props.trailing]].filter(Boolean).join(', ') : null;
    var moreOpen = !!(props.moreShown || props.moreOpen);
    var label = function (key, text) { return h('span', { key: key, className: 'bae-m-idchip-name' }, text); };
    var fields = props.fields ? list(props.fields).map(function (f) { var q = f.split('='); return [label('n' + q[0], q[0]), h('input', { key: 'f' + q[0], type: 'text', className: 'bae-m-idchip-value bae-m-idchip-field', defaultValue: q[1] || '', 'aria-label': q[0], spellCheck: false, disabled: props.trailing === 'waiting' })]; }) : null;
    var content = fields || [label('l', props.label),
      st === 'dash' ? h('span', { key: 'd', className: 'bae-m-idchip-dashmark' }) : props.value ? h('span', { key: 'v', className: 'bae-m-idchip-value' }, values[0]) : null,
      several ? h('span', { key: 'm', className: cx('bae-m-idchip-more', moreOpen && 'bae-m-idchip-more-open') }, h('button', { type: 'button', className: 'bae-plainbtn', 'aria-expanded': moreOpen }, '+' + (values.length - 1))) : null];
    var trail = WAITS[props.trailing] ? h('span', { key: 't', className: 'bae-m-idchip-wait' }, WAITS[props.trailing])
      : props.trailing === 'failed' ? h('span', { key: 't', className: 'bae-m-idchip-failed' },
          h('span', { className: 'bae-m-idchip-warn', title: props.reason || null }, h(StatusGlyph, { tone: 'warning', set: 'mac', size: 'small', weight: 'semibold', label: 'Failed' })),
          h(Glyph, { set: 'mac', name: 'retry', size: 'small', className: 'bae-accent', button: 'Retry' }))
      : null;
    var look = cx('bae-m-idchip', 'bae-m-idchip-' + st);
    // A chip that toggles and offers Retry is a box holding two buttons, the toggle (its label and value) and Retry, since one button can't hold another.
    if (props.toggles && props.trailing === 'failed') return h('span', { className: look }, h('button', { type: 'button', 'aria-label': name, className: 'bae-plainbtn bae-m-idchip-toggle' }, content), trail);
    var chip = h(props.toggles ? 'button' : 'span', { type: props.toggles ? 'button' : null, 'aria-label': name, className: cx(props.toggles && 'bae-plainbtn', look) }, content, trail);
    return props.moreShown && several ? h('span', { className: 'bae-m-idchip-shown' }, chip, valuesPopover(values)) : chip;
  }
  // The popover of every value of a chip, a line each in the value's type, hanging from the chip's open +N button. It is a window of its own, so it comes after everything in the window the button is in.
  function valuesPopover(values) {
    return h('span', { className: 'bae-m-idchip-pop' }, h(MacPopover, { width: 150, top: 10, right: -75, arrow: 75 }, h('div', { className: 'bae-m-idchip-codes' }, values.map(function (v, i) { return h('div', { key: i }, v); }))));
  }
  // The identifier chips: "Label|value|state[|trailing]", comma-separated, each state `off`, `on`, `found` or `dash` and each trailing `searching` or `failed`, or `failed:reason` (MacIdentifierChip). A Disc ID, Barcode or Catalog # chip that holds a value toggles. `titleSearch`: the words the run searches by, "artist|title|state", one chip after the others that reads Artist and Title, each followed by its field, `found` unless given.
  // `offered`: the catalog numbers the folder offers that no release confirms, comma-separated, each an off Catalog # chip that puts its number into the run. The band folds them after the other chips, behind a "+N more" button with their count. `candidates`: `folded` (the default) or `shown`, which draws every one, then the button, which reads Show fewer. `open`: the label of the chip whose +N popover is drawn open, such as ISRC, after the band.
  var TOGGLED_IDENTIFIERS = ['Disc ID', 'Barcode', 'Catalog #'];
  function MacIdentifierBand(props) {
    var parts = list(props.chips).map(function (c) { return c.split('|'); });
    var chip = function (p, i) { var trail = String(p[3] || '').split(':'); return h(MacIdentifierChip, { key: i, label: p[0], value: p[1], state: p[2], trailing: trail[0] || null, reason: trail[1] || null, toggles: TOGGLED_IDENTIFIERS.indexOf(p[0]) >= 0 && !!p[1] && p[2] !== 'dash', moreOpen: p[0] === props.open }); };
    var opened = parts.filter(function (p) { return p[0] === props.open; })[0];
    var title = props.titleSearch ? String(props.titleSearch).split('|') : null;
    var offered = list(props.offered), shown = props.candidates === 'shown';
    return h('div', { className: 'bae-m-band' },
      parts.map(chip),
      title ? h(MacIdentifierChip, { key: 't', fields: 'Artist=' + title[0] + ',Title=' + (title[1] || ''), state: title[2] || 'found', trailing: title[3] || null }) : null,
      shown ? offered.map(function (n, i) { return chip(['Catalog #', n, 'off'], 'c' + i); }) : null,
      offered.length ? h('button', { type: 'button', className: 'bae-plainbtn', title: 'Catalog numbers found in the folder that no release confirms' }, h(StatusChip, null, shown ? 'Show fewer' : '+' + offered.length + ' more')) : null,
      props.scanning ? h('span', { key: 'a', className: 'bae-m-idchip-scanning' }, h('span', { className: 'bae-m-idchip-wait' }, 'Reading artwork…')) : null,
      opened ? valuesPopover(opened[1].split(' · ')) : null);
  }
  var MacRecordLinks = MAC.RecordLinks;
  // Find online's pressings as one table: each album (MacReleaseGroup, the children) and its pressings, on one grid that every row shares, so each column starts at one x on every row. The columns are the year, the label, the catalog number, the country, the format and the details, then one for each identifier kind the band found (`kinds`, comma-separated in the band's order), then the chevron. The kinds' names head their columns once, above the first album; the other columns have no headings. A title search's or a typed search's results have no identifier columns.
  // Each column but the details is as wide as its widest cell, and never narrower: the year at least 48pt (MacPressingRow's year cell holds 40pt of it, the row's inset the rest), the label at least 200pt (its cell's least width). The details column takes the spare width, at least 150pt, so a table wider than its box runs past the box's edge. The chevron's column is its 11pt frame and a section's space before it.
  var PressingKinds = React.createContext([]);
  function MacPressingTable(props) {
    var kinds = list(props.kinds);
    var tracks = ['max-content', 'minmax(max-content, 200px)', 'max-content', 'max-content', 'max-content', 'minmax(100px, 1fr)'].concat(kinds.map(function () { return 'max-content'; }), ['calc(11px + var(--space-section))']);
    return h(PressingKinds.Provider, { value: kinds }, h('div', { className: 'bae-m-ptable', style: { gridTemplateColumns: tracks.join(' ') } },
      kinds.length ? h('div', { className: 'bae-m-ptable-kinds' }, kinds.map(function (k, i) { return h('span', { key: k, className: 'bae-m-ptable-kind', style: { gridColumn: 7 + i } }, k); })) : null,
      h('div', { className: 'bae-m-ptable-groups' }, props.children)));
  }
  // A found album's header on the table's grid: its cover at 40pt (the picture `cover` names when the title is not the album's name, as a title that joins two releases' titles), as wide as the year's column at its least, then its title over its artist, starting where the label does, on a rule.
  function MacReleaseCard(props) {
    return h('div', { className: 'bae-m-rcard' },
      h('div', { className: 'bae-m-rcard-head' },
        h('span', { className: 'bae-m-rcard-cover' }, h(Artwork, { title: props.cover || props.title, size: 40, radius: 'radius-artwork' })),
        h('div', { className: 'bae-m-rcard-text' }, h('span', { className: 'bae-strong bae-ellipsis' }, props.title), props.artist ? h('span', { className: 'bae-muted bae-ellipsis' }, props.artist) : null)),
      h('div', { className: 'bae-m-rcard-rule' }));
  }
  // A found album in MacPressingTable: its header (MacReleaseCard: `title`, `artist`), then its pressings, the children (MacPressingRows).
  function MacReleaseGroup(props) {
    return h('div', { className: 'bae-m-rgroup' }, h(MacReleaseCard, { title: props.title, artist: props.artist, cover: props.cover }), props.children);
  }
  // A fact about a pressing. A fact the pressing's records state differently is every record's value, each followed by its catalog's name: "1992 MusicBrainz / 1993 Discogs", written `value` "1992:MusicBrainz|1993:Discogs". A fact one record states alone is shown as stated. It draws in the type of the text around it.
  function MacSourcedValue(props) {
    var text = props.value;
    if (String(text).indexOf('|') < 0) return text;
    return sourcedParts(text).map(function (p, i) {
      return h(React.Fragment, { key: i }, i ? h('span', { className: 'bae-m-tertiary' }, ' / ') : null, p.value, h('span', { className: 'bae-m-tertiary' }, ' ' + p.catalog));
    });
  }
  // The values of a sourced fact with the catalog each names, from "1992:MusicBrainz|1993:Discogs".
  function sourcedParts(text) {
    return String(text).split('|').map(function (v) { var at = v.lastIndexOf(':'); return { value: v.slice(0, at), catalog: v.slice(at + 1) }; });
  }
  // A found pressing, a row of MacPressingTable: `year` in strong text, `label` in secondary text, then `catalog`, `country`, `format` and `details` in tertiary text, each in its column and cut at its edge. Each but the details is a MacSourcedValue, so a fact the records state differently shows every record's value with its catalog. `details` are the lead record's words, comma-separated, each its own word a related space from the next, with no separator, and each cut on its own. `notes`: the records' notes, a release's disambiguation, in italics after the details. Then a dot in each identifier column whose kind names the pressing (`matches`, comma-separated), and the chevron. `inLibrary`: one the library has, dimmed whole, with In library after the details. `selected`: the row picked.
  // In library's check is the success status glyph in the detail text's font, regular.
  function MacPressingRow(props) {
    var kinds = React.useContext(PressingKinds), matches = list(props.matches);
    var sv = function (v) { return v ? h(MacSourcedValue, { value: v }) : null; };
    // Each value is one Text, cut at its cell's edge, so the cell lays it out as a box at its half-point width.
    var cell = function (key, className, value, extra) { return h('span', { key: key, className: cx('bae-m-prow-cell', 'bae-m-prow-text', extra) }, value ? h('span', { className: cx('bae-m-text bae-ellipsis', className) }, value) : null); };
    var words = list(props.details), stack = useStackFit();
    // A word, or the notes, draws as `stackFit` cuts it at the end: Limited e… Numbered.
    var cut = function (key, className, text) { var f = stack.fit(key); return h('span', { key: key, 'data-cut': 'tail', 'data-key': key, className: className, style: f ? { width: f.width } : null }, h(CutWords, { text: text, cut: f && f.cut })); };
    var details = [words.length ? h('span', { key: 'd', 'data-stack': true, className: 'bae-m-prow-words' }, words.map(function (w, i) { return cut('w' + i, null, w); })) : null,
      props.notes ? cut('n', 'bae-m-text bae-m-prow-notes', sv(props.notes)) : null,
      props.inLibrary ? h('span', { key: 'l', className: 'bae-m-prow-inlib' }, h(StatusGlyph, { tone: 'success', set: 'mac', size: tokenPoints('type-detail-size'), weight: 'regular' }), h('span', null, 'In library')) : null].filter(Boolean);
    return h('div', { className: cx('bae-m-prow', props.selected && 'bae-m-prow-selected', props.inLibrary && 'bae-m-prow-inlibrary') },
      cell('y', 'bae-strong bae-num', sv(props.year), 'bae-m-prow-year'),
      cell('l', 'bae-muted', sv(props.label), 'bae-m-prow-label'),
      cell('c', 'bae-m-tertiary', sv(props.catalog)),
      cell('o', 'bae-m-tertiary', sv(props.country)),
      cell('f', 'bae-m-tertiary', sv(props.format)),
      h('span', { className: 'bae-m-prow-cell bae-m-prow-details' }, details.length ? h('span', { ref: stack.ref, 'data-stack': true, className: 'bae-m-tertiary bae-m-prow-details-line' }, details) : null),
      kinds.map(function (k) { return h('span', { key: 'k' + k, className: 'bae-m-prow-mark' }, matches.indexOf(k) >= 0 ? h('span', { className: 'bae-m-prow-dot', role: 'img', 'aria-label': k }) : null); }),
      h('span', { className: 'bae-m-prow-chevron' }, h(Glyph, { set: 'mac', name: 'down', point: 'forward', size: 'small', frame: [11, null], className: props.selected ? 'bae-accent' : 'bae-m-tertiary' })),
      props.reading ? h('div', { className: 'bae-m-prow-step' }, h(MacProgress, { label: props.reading })) : null,
      props.readingFull ? h('div', { className: 'bae-m-prow-step bae-muted' }, 'Reading the release in full…') : null);
  }
  // The line closing Find online's list of a run whose agreement set releases aside: closed, it counts them ("3 more releases", `count`); open (`shown`), it reads Show fewer, and every release set aside is on its album's card above it. A disclosure's chevron leads, pointing right closed and down open.
  function MacNarrowedOut(props) {
    var n = Number(props.count || 3);
    return h('button', { type: 'button', className: 'bae-plainbtn bae-m-narrowed', 'aria-expanded': !!props.shown }, h('span', { 'aria-hidden': true, className: props.shown ? 'bae-m-narrowed-open' : 'bae-m-narrowed-closed' }, h(Glyph, { set: 'mac', name: 'down', point: 'forward', size: 'small' })), props.shown ? 'Show fewer' : n + ' more releases');
  }
  // A line of words under a found pressing's row, in the detail type, set in to the row's text: `warning` says why the release found was not picked for the folder, in the warning colour; otherwise the words are tertiary, as a source's missing results are.
  function MacPressingNote(props) {
    return h('div', { className: cx('bae-m-pnote', props.warning ? 'bae-warning' : 'bae-m-tertiary') }, props.children);
  }
  // One bulk action: its name, then how many of the selected folders it applies to (`count`), dimmed when none. `strong` sets the name in the strong type and the count in the accent, for Import and Combine. `to`: where the import goes, Import's destination pop-up, before the count; the row's button then holds only the name, so the pop-up is a control of its own.
  function MacBulkActionRow(props) {
    var n = props.count, off = !n, row = cx('bae-m-bulkrow', off && 'bae-m-bulkrow-off'), type = props.strong ? 'bae-strong' : 'bae-muted';
    var chip = h(StatusChip, { tone: props.strong ? 'accent' : 'neutral' }, String(n || 0));
    if (props.to == null) return h('button', { type: 'button', disabled: off || null, className: row }, h('span', { className: type, style: { flex: 1 } }, props.label), chip);
    return h('div', { className: row },
      h('button', { type: 'button', disabled: off || null, className: 'bae-plainbtn ' + type, 'aria-label': props.label + ' ' + props.to + ' ' + (n || 0) }, props.label),
      h('span', { style: { flex: 1 } }), h(MacImportDestination, { to: props.to, off: off }), chip);
  }
  // Several rows selected: the count, then the actions in groups, each with how many it applies to.
  function MacImportBulk(props) {
    // `to` puts Import's destination on Import's own line, before its count.
    // `offers`: "action:count" pairs, comma-separated; only these actions draw a row, with the count given, and a group with no row draws nothing, as the app draws what the selection offers. Left out, every action draws, which shows the whole card.
    var offered = props.offers == null ? null : list(props.offers).map(function (o) { var p = o.split(':'); return { label: p[0], count: Number(p[1]) }; });
    var row = function (label, n, strong, to) {
      if (offered) { var o = offered.filter(function (x) { return x.label === label; })[0]; if (!o) return null; n = o.count; }
      return h(MacBulkActionRow, { key: label, label: label, count: n, strong: strong, to: to });
    };
    var grp = function (eyebrow, rows) {
      rows = rows.filter(Boolean);
      if (!rows.length) return null;
      return h('div', { className: 'bae-m-bulkgrp' }, eyebrow ? h('div', { className: 'bae-m-eyebrowtxt', style: { padding: 'var(--space-related) var(--space-group) var(--space-line)' } }, eyebrow) : null, rows);
    };
    var n = Number(props.count || 5);
    return h('div', { className: 'bae-m-bulk' }, h('div', { className: 'bae-m-card', style: { width: 440, boxSizing: 'border-box', padding: 'var(--space-section)', display: 'flex', flexDirection: 'column', gap: 'var(--space-group)' } },
      h('div', { style: { font: 'var(--type-title-weight) var(--type-title-size)/var(--type-title-line-height) var(--font-sans)', letterSpacing: '-0.3px' } }, n + ' selected'), h('div', { className: 'bae-muted' }, 'Each action applies only to eligible selected folders.'),
      h('div', { className: 'bae-m-bulklist' },
        grp('Import', [row('Import', props.ready || 3, true, props.cloud ? props.to : null), row('Cancel import of selected', 0), row('Combine as one release', 0, true), row('Keep as separate releases', 0)]),
        grp('Metadata', [row('Identify selected', n), row('Stop identifying selected', 0), row('Retry failed identification', 1), row('Reset to file metadata', n), row('Clear metadata', n)]),
        grp(null, [row('Skip selected', n), row('Restore to pending', 0)]),
        grp(null, [row('Reveal in Finder', n)]))),
      props.running ? h('div', { style: { width: 440, display: 'flex', gap: 'var(--space-group)', alignItems: 'flex-end' } }, h('div', { style: { flex: 1 } }, h(MacProgress, { label: props.running, value: 0.4 })), h(MacButton, null, 'Cancel')) : null);
  }
