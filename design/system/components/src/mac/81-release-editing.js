  // ---- Release editing and identification ----
  function desktopReleaseEditing(P) {
    var mac = P === MAC;
    // The release a folder holds, as the import pane shows it beside its cover: the title (`placeholder` when the draft has none yet, in secondary text), the artist, then the release lines: the edition line (`edition`), the copy line (`copy`) and the audio line (`audio`, written with plain spaces and hyphens, as VoiceOver speaks it; the component draws it with no-break ones, as the app does, and gives the plain words as the line's aria-label).
    function ImportReleaseSummary(props) {
      var title = props.placeholder ? 'Album title' : props.title;
      return h('div', { className: 'bae-m-isummary' },
        h('div', { className: cx('bae-m-isummary-title', props.placeholder && 'bae-muted') }, title),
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
    function AnswerAction(props) {
      return h('div', { className: 'bae-m-answer' }, h(P.Button, { size: 'small', off: props.off }, props.title), h('span', { className: 'bae-m-answer-sub' }, props.subtitle));
    }
    // One catalog a typed search still waits on, under the results: a spinner and "Searching {catalog}…", or, once it failed, the warning status glyph, the catalog's name (`reason` on hover) and Retry. The glyph takes the line's detail text, regular, as the app draws StatusGlyph with no font of its own.
    function SearchSourceLine(props) {
      var name = props.catalog || 'Discogs';
      return h('div', { className: 'bae-m-srcline' },
        props.failed
          ? [h(StatusGlyph, { key: 'g', tone: 'warning', set: P.glyphs, size: tokenPoints('type-detail-size'), weight: 'regular', label: 'Failed' }),
             h('span', { key: 'n', className: 'bae-m-tertiary', title: props.reason || null }, name),
             h('button', { key: 'r', type: 'button', className: 'bae-plainbtn bae-accent' }, 'Retry')]
          : [h(P.Spinner, { key: 's', size: 11 }), h('span', { key: 'n', className: 'bae-m-tertiary' }, 'Searching ' + name + '…')]);
    }
    // Above the right pane: the tab chip, a button that goes to that tab; the folder glyph, a button that shows the folder in the file manager, 15 by 12 as the app's folder symbol is framed; the folder's name.
    function ImportFolderLine(props) {
      var stack = useStackFit();
      return h('div', { ref: stack.ref, 'data-stack': true, className: 'bae-m-ifl' },
        h('button', { type: 'button', className: 'bae-plainbtn bae-m-ifl-tab' }, h(StatusChip, { tone: 'accent' }, props.tab || 'Found')),
        h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'small', className: 'bae-m-tertiary' }),
        h(Glyph, { set: P.glyphs, name: 'folder', size: 'medium', className: 'bae-muted', button: P.revealFolder }),
        middleName(stack, props.folder, 'bae-strong bae-m-ifl-name', P.middleCutStart));
    }
    // Where an import goes, the local device or Cloud, as the person last chose. One stored choice, shown wherever Import is (the draft card, the bulk pane's Import row) and in Settings → Import, so changing it in one place changes it in all.
    function ImportDestination(props) { return h(P.PopUpButton, { label: 'Import to', value: props.to, off: props.off }); }
    // A field drawn as the value it holds until the pointer is over it or it has focus, for the draft's values and a track's cells: `label` names it, `placeholder` shows while it is empty. `large` sets it in the album title's size; `quiet` draws its value in the tertiary colour, as the album year.
    // `fit`: as wide as its value, up to its column's edge, and 96pt while empty, for a field in a list row and the album title and year. `off`: dimmed and disabled, as a field in a disabled fieldset is.
    function InlineField(props) {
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
    function FormHeading(props) { return h('div', { className: 'bae-m-formhead' }, props.children); }
    // The release editor's top row: Identify with Automatic, Search and the Metadata menu, whose label is the ellipsis symbol in the button's body text, regular, framed to the button's height, then the action row: for `actions` `import`, how many rows nobody has named (`untitled`, in the warning colour, left out at none), where the import goes (`cloud`, `to`) and Import, or Retry import (`retry`), or neither (`blank`); for `save`, Cancel (disabled until `changed`) and Save.
    function IdentifyBar(props) {
      var save = props.actions === 'save', measuring = props.measured != null || !!props.reading;
      var off = !!(measuring || props.applying);
      return h('div', { className: 'bae-m-idraft-actions' },
        h('span', { className: 'bae-strong bae-muted' }, 'Identify'), h(P.Button, { off: off }, 'Automatic'), h(P.Button, { off: off }, 'Search'), h(P.Button, { menu: true, label: 'Metadata', off: off }, h(Glyph, { set: P.glyphs, name: 'ellipsis', weight: 'regular', size: tokenPoints('type-body-size'), frame: [null, tokenPoints('size-control')] })),
        h('span', { className: 'bae-m-idraft-trail' },
        props.untitled && !save ? h('span', { className: 'bae-m-idraft-untitled' }, props.untitled === 1 ? '1 row still has no name' : props.untitled + ' rows still have no name') : null,
        props.cloud && !save ? h(P.ImportDestination, { to: props.to, off: off }) : null,
        // `measured`: the share of the release's audio a save has measured, on a ring before the buttons, which are off until the save ends, as the Metadata menu is; the ring turns while the save reads the sheets, before it has a share. `reading`: the line beside the ring while the save reads a file first (the audio file a CUE sheet is newly bound to).
        measuring ? h('span', { key: 'r', className: 'bae-m-idraft-reading bae-muted' }, h(P.ProgressRing, { value: props.measured, turns: props.measured == null, label: props.reading || 'Saving' }), props.reading ? h('span', null, props.reading) : null) : null,
        save ? [h(P.Button, { key: 'c', off: !props.changed || off }, 'Cancel'), h(P.Button, { key: 's', kind: 'primary', off: off }, 'Save')] : props.blank ? null : h(P.Button, { kind: 'primary', off: off }, props.retry ? 'Retry import' : 'Import')));
    }
    // The artist picker's people: `credits` are the field's credits, each a person row ending in ✕, with the chip a credit that adds a person carries (`Juno Vale:New`; that person has no picture yet); `suggested` are library people who share a New credit's name; `query` is what the person typed; `found` are the library people it finds, separated by semicolons, each with the other name it matched after a colon (`Mara Quill:Mara Quil`, shown as Also known as) or what their catalog record says of them after a bar (`Mara Quill Quartet|jazz quartet, NO`); `catalog` are the people MusicBrainz and Discogs find that the library doesn't hold, the same way, after the library's and drawn as the same rows. `discogsNotice`: Discogs found one of the catalog people, so Discogs' data notice, a link and no choice of the list, is the last line of their part. `catalogs` says where the catalogs' answer stands: `searching` draws a loading row in the catalog people's place, `busy` the line that says MusicBrainz is busy there, `unreachable` names the catalogs bae cannot reach, in one line there, and `failed` draws there why the read failed, with Details. A name ending in ! has no picture. Found, catalog and suggested rows end in › and pick the person; the dropdown never opens a person's page. The Add row names the typed words. `focused`: the search field has the keyboard, as the Windows and Linux app gives it when the dropdown opens.
    function PeoplePicker(props) {
      var person = function (item, key, mode) {
        var said = item.split('|'), head = said[0], about = said.slice(1).join('|') || null;
        var bare = /!$/.test(head.split(':')[0]), parts = head.replace('!', '').split(':'), name = parts[0], more = parts.slice(1).join(':');
        var credit = mode === 'credit';
        return h(P.LibraryRow, { key: key, title: name, chip: credit ? more || null : null, subtitle: !credit && more ? 'Also known as ' + more : about, missing: bare || (credit && !!more), chevron: !credit, remove: credit });
      };
      var group = function (str, mode) { return list(str).map(function (t, i) { return person(t, mode + i, mode); }); };
      var people = function (str, mode) { return String(str || '').split(';').map(function (t) { return t.trim(); }).filter(Boolean).map(function (t, i) { return person(t, mode + i, mode); }); };
      var found = people(props.found, 'found').concat(people(props.catalog, 'catalog'), props.discogsNotice ? [h('div', { key: 'discogs', className: 'bae-m-picklist-notice' }, h(P.DiscogsDataNotice))] : [], props.catalogs === 'searching' ? [h(P.LibraryRow, { key: 'loading', loading: true })] : [], props.catalogs === 'busy' ? [h('div', { key: 'busy', className: 'bae-m-picklist-notice' }, h(P.Progress, { label: 'MusicBrainz is busy. Waiting…' }))] : [], props.catalogs === 'failed' ? [h(P.Notice, { key: 'failed', quiet: true, tone: 'danger', title: 'Something went wrong reading your library.', secondary: 'Details' })] : []);
      var note = props.catalogs === 'unreachable' ? 'bae cannot reach ' + list(props.unreachable || 'MusicBrainz,Discogs').join(' or ') + '.' : null;
      return h(P.PickList, { picked: group(props.credits, 'credit'), suggested: group(props.suggested, 'suggested'), placeholder: 'Find a person, or type a new name', query: props.query, fieldLabel: 'Person', found: found, note: note, add: props.query ? 'Add \u201c' + props.query + '\u201d as a new person' : null, focused: props.focused });
    }
    // An artist field, a button that opens the artist picker, drawn as its value until the pointer is over it, like MacInlineField: the artists (`artist`) and their chip (`chip`), New for an artist the import adds, or a count of them (1 new), in the accent, and none when every artist is in the library; `placeholder` in the tertiary colour while it names none (Album artist outside track columns unless given). `inherited`: a track that takes the album's artists shows Album artist in the tertiary colour. `secondary` draws the artists in secondary text, as the album identity does; `column` fills its column, as a track row's does. `off`: the field turned off, which shows its artists and opens no picker.
    // `picker`: the field open, with its `MacPeoplePicker` hanging from the middle of the field's bottom: the people's props as a JSON object ({"credits": "Mara Quill,Juno Vale:New", "suggested": …, "query": …, "found": …, "catalog": …, "catalogs": …}). The field then names the credits, and its chip counts the ones that carry New.
    function AlbumArtistField(props) {
      var picker = typeof props.picker === 'string' ? JSON.parse(props.picker) : props.picker;
      var credits = picker ? list(picker.credits).map(function (c) { return c.split(':'); }) : null;
      var artist = credits ? credits.map(function (c) { return c[0]; }).join(' & ') : props.artist;
      var added = credits ? credits.filter(function (c) { return c[1] === 'New'; }).length : 0;
      var chip = credits ? (added === 0 ? null : credits.length === 1 ? 'New' : added + ' new') : props.chip;
      var none = props.inherited || !artist;
      var emptyLabel = props.inherited ? 'Album artist' : props.placeholder ?? (props.column ? null : 'Album artist');
      var field = h('button', { type: 'button', disabled: props.off, 'aria-label': none && !emptyLabel ? 'Artist' : null, className: cx('bae-plainbtn', 'bae-m-iartist', picker && 'bae-m-iartist-on', props.column && 'bae-m-iartist-column', props.secondary && 'bae-muted') },
        none ? h('span', { className: 'bae-m-tertiary' }, emptyLabel)
          : [h('span', { key: 'a', className: 'bae-ellipsis' }, artist), chip ? h(StatusChip, { key: 'c', tone: 'accent' }, chip) : null]);
      return picker ? h('span', { className: cx('bae-m-iartist-open', props.column && 'bae-m-iartist-open-column') }, field, h(P.PeoplePicker, picker)) : field;
    }
    // The album the release files under (spec §3.7 step 6, §3.8): Album, then the pop-up showing the album as it stands (`album`): New album, the library album its records name, or one picked. `open` draws its menu: the album as it stands, New album when that album is the library's (`inLibrary`), Use the release’s album when the person picked another (`picked`), a line, then Choose another album…, which searches the library's albums.
    // `off`: the pop-up turned off, while a save reads a file and a pick would cancel it.
    function AlbumPicker(props) {
      var items = [props.album].concat(props.inLibrary ? ['New album'] : [], props.picked ? ['Use the release’s album'] : [], ['-', 'Choose another album…']).join(',');
      return h('div', { className: 'bae-m-idraft-album' }, h('span', { className: 'bae-muted' }, 'Album'), h(P.PopUpButton, { value: props.album, label: 'Album', open: props.open, items: items, off: props.off }));
    }
    // The release's cover (a plain tile when it has none) beside its identity: the album title and year as fields and the album artist; then what the card it sits in puts under them, its children: the folder's audio line and the album picker.
    function ReleaseIdentity(props) {
      return h('div', { className: 'bae-m-idraft-head' },
        props.cover ? h('button', { type: 'button', className: 'bae-plainbtn bae-m-idraft-cover', 'aria-label': 'Change cover', disabled: !!props.coverOff }, h(Artwork, { title: props.cover, size: 132, radius: 'radius-artwork' })) : h(Artwork, { size: 132, radius: 'radius-artwork', missing: true }),
        h('div', { className: 'bae-m-idraft-id' },
          h(P.InlineField, { label: 'Album title', value: props.title, placeholder: 'Album title', large: true, fit: true }),
          h(P.AlbumArtistField, { artist: props.artist, chip: props.artistChip, picker: props.artistPicker, secondary: true }),
          h(P.InlineField, { label: 'Album year', value: props.year, placeholder: 'Album year', quiet: true, fit: true }),
          kids(props.children)));
    }
    // The folder's audio as the scan read it (spec §3.6: codec, sample rate, bit depth or bitrate, channels), the identity's line under the year.
    function audioLine(audio) { return audio ? h('div', { key: 'audio', className: 'bae-m-tertiary bae-m-idraft-audio' }, audio) : null; }
    // What Discogs says about the pressing that no other field holds: each detail with its remove button, then the menu that adds one more, named Add detail: after a detail it shows + Add in the accent, and with none, alone beside the row's name, + Add detail.
    // ⊗, which removes one entry of a list, named for the entry (`what`), as xmark.circle.fill in the editor. `off`: dimmed and disabled.
    function removeEntry(what, off) { return h(P.IconButton, { icon: 'removefill', size: 'medium', small: true, faint: mac, destructive: !mac, label: 'Remove ' + what, off: off }); }
    // + and the words, in the accent: the one control every list of the Release grid adds an entry with. `menu`: it opens a menu of what can be added. `inline`: it follows entries on their line, and says Add; on its own it says what it adds. `off`: dimmed and disabled.
    function addEntry(label, menu, inline, off) {
      return h('button', { type: 'button', disabled: off || null, 'aria-haspopup': menu ? 'menu' : null, 'aria-label': label, title: label, className: 'bae-plainbtn bae-accent bae-m-idraft-add' }, h(Glyph, { set: P.glyphs, name: 'add', size: 'small' }), inline ? 'Add' : label);
    }
    function discogsDetails(details, off) {
      return h('span', { className: 'bae-m-idraft-details' },
        details.map(function (d) { return h('span', { key: d, className: 'bae-m-idraft-detail' }, d, removeEntry(d, off)); }),
        addEntry('Add detail', true, details.length > 0, off));
    }
    // The release's fields under a Release heading: Year, Media, Label with its catalog number, Country, Barcode, Status, Packaging and Details, the typed ones as fields and the chosen ones as pop-ups; a field or a single choice shows — while empty. `off`: every field, stepper and button is disabled, as while a save reads a file.
    function ReleaseFields(props) {
      // A fact chosen from a menu shows its value as plain text, or the form's dash.
      var off = !!props.off;
      var face = function (label, value) { return h('button', { type: 'button', disabled: off || null, role: 'combobox', 'aria-expanded': false, 'aria-label': label, className: cx('bae-plainbtn', !value && 'bae-m-tertiary') }, value || '—'); };
      var field = function (label, value) { return h(P.InlineField, { label: label, value: value, placeholder: '—', fit: true }); };
      // A list kept one row per entry (labels, barcodes): its name on the first row only, each entry with ⊗, then Add on its own line under the last row; with none, Add alone beside the name.
      var rows = function (name, entries, draw, noun) {
        var addLine = addEntry('Add ' + name.toLowerCase(), false, false, off);
        if (!entries.length) return [[name, addLine]];
        return entries.map(function (e, i) { return [i === 0 ? name : '', h('span', { className: 'bae-m-idraft-fields' }, draw(e), removeEntry(noun(e), off))]; }).concat([['', addLine]]);
      };
      // `media`: each carrier with how many of it there are, as "2×CD", comma-separated; a carrier alone is one. Each is its name, ×count, a MacStepper and ⊗, on one line, then Add, a menu of the carriers not yet listed; with no carrier it says Add medium.
      var media = list(props.media).map(function (m) { var p = m.split('×'); return p.length > 1 ? { count: p[0], carrier: p[1] } : { count: '1', carrier: p[0] }; });
      var mediaLine = h('span', { className: 'bae-m-idraft-entry bae-m-idraft-media' },
        media.map(function (m) { return h('span', { key: m.carrier, className: 'bae-m-idraft-entry' }, h('span', null, m.carrier), h('span', { className: 'bae-muted bae-num' }, '×' + m.count), h(P.Stepper, { label: 'Number of ' + m.carrier, value: m.count, off: off }), removeEntry(m.carrier, off)); }),
        addEntry('Add medium', true, media.length > 0, off));
      // `countryOpen`: the countries the Country menu lists, drawn open under its face, with the dash for none first and the countries under their heading.
      var country = props.countryOpen
        ? h('span', { className: 'bae-m-idraft-pop' }, face('Country', props.country), h('div', { className: 'bae-m-idraft-popmenu' }, h(P.Menu, null, h(P.MenuItem, null, '—'), h(P.MenuItem, { heading: true }, 'Countries'), list(props.countryOpen).map(function (c) { return h(P.MenuItem, { key: c, checked: c === props.country, highlighted: c === props.country }, c); }))))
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
        h(P.FormHeading, null, 'Release'),
        // A disabled fieldset disables every field and button in the grid, which dims the fields and the plain buttons; each ⊗ and stepper takes `off`, which dims it.
        off ? h('fieldset', { disabled: true, 'aria-disabled': true, style: { display: 'contents' } }, cells) : cells);
    }
    // The release's identity and its fields, as both cards draw them under their lead: the cover and identity with the audio line and the album picker, then the Release grid.
    function releaseHeader(props, off) {
      return [
        h(P.ReleaseIdentity, { key: 'id', cover: props.cover, coverOff: off, title: props.title, artist: props.artist, artistChip: props.artistChip, artistPicker: props.artistPicker, year: props.year },
          audioLine(props.audio),
          props.album ? h(P.AlbumPicker, { key: 'album', album: props.album, inLibrary: props.albumInLibrary, picked: props.albumPicked, open: props.albumOpen, off: off }) : null),
        h(P.ReleaseFields, { key: 'fields', year: props.pressingYear, media: props.media, labels: props.labels, country: props.country, countryOpen: props.countryOpen, barcodes: props.barcodes, status: props.status, packaging: props.packaging, details: props.details, off: off })];
    }
    // The release editor, one component in the import pane and in the album's Edit release sheet; its `actions` row is the only difference. `actions` `import`: where the import goes (`cloud`, `to`) and Import, or Retry import (`retry`), or neither while the folder has nothing to import (`blank`), with the folder's `check` and the audio a picked release leaves out (`leftOut`) in warning notices under that row. `actions` `save`: Cancel once something changed (`changed`), and Save. `reading`: the file a save or an import reads before it writes, while the cover, Unlink, the Metadata menu and the album pop-up are off, since a click on any of them would cancel the save, and the identity, the fields, the track table and the Files list are off too. `applying`: the line that names the read of a picked release before the editor applies it, under the action row, with the editor off as while it reads a file. Everything off is dimmed but the cover. Then, in both: the release's identity and fields; the records under a rule, with Unlink, and under them the Discogs data notice (`discogsNotice`); the folder's or release's images (`images`); the track table, the children (side headings, CUE captions and track rows); the Files list (`files`). `searching`: the first child, identification's results (MacFindOnline), stands in place of the card until a pick or Back, and the images, the track table and the Files list stay under it.
    function ReleaseEditor(props) {
      var k = kids(props.children), leftOut = list(props.leftOut);
      var tracks = props.searching ? k.slice(1) : k;
      // A save that measures audio, or a read of a release before it applies, turns the editor off.
      var off = !!(props.measured != null || props.reading || props.applying);
      function editable(children) {
        return off ? h('fieldset', { disabled: true, 'aria-disabled': true, style: { display: 'contents' } }, children) : children;
      }
      return h('div', { className: 'bae-m-reditor' },
        props.searching ? k[0] : h('div', { className: 'bae-m-card bae-m-idraft' },
          h(P.IdentifyBar, { actions: props.actions, blank: props.blank, retry: props.retry, cloud: props.cloud, to: props.to, changed: props.changed, reading: props.reading, measured: props.measured, applying: props.applying }),
          // `applying`: the line a library release's editor shows while it reads a picked release before it applies it.
          props.applying && props.actions === 'save' ? h(P.Progress, { label: props.applying }) : null,
          props.check && props.actions !== 'save' ? h(P.Notice, { tone: 'warning', title: props.check }) : null,
          // `leftOut`: the folder's audio files that no track of the picked release matches, comma-separated, which the import leaves out. A warning notice says so, names each file, and offers Pick another release…, which opens Search.
          leftOut.length > 0 && props.actions !== 'save' ? h(P.Notice, { tone: 'warning', title: 'Audio left out', subtitle: omittedAudioAdvice(leftOut.length), action: 'Pick another release…' }, leftOut.map(function (f) { return h(OmittedFileName, { key: f, name: f }); })) : null,
          editable(releaseHeader(props, off)),
          props.records || props.discogsNotice ? h('div', { className: 'bae-m-idraft-records' },
            props.records ? h(React.Fragment, null, h(P.RecordLinks, { records: props.records }), h('span', { style: { flex: 1 } }), h('button', { type: 'button', className: 'bae-plainbtn bae-accent', disabled: off }, 'Unlink')) : null,
            // `discogsNotice`: the release shows values or a cover from Discogs, so the Discogs data notice goes under the records, or alone under the rule where the release has none.
            props.discogsNotice ? h('div', { className: 'bae-m-idraft-notice' }, h(P.DiscogsDataNotice)) : null) : null),
        props.images ? h(P.ImportImages, { images: props.images }) : null,
        tracks.length ? editable(h(P.ImportTable, null, tracks)) : null,
        props.files ? editable(h(P.ReleaseFiles, { files: props.files })) : null);
    }
    // The warning notice shows the skip reason and repair advice before the folder's cover and release details.
    function InvalidCandidateCard(props) {
      return h('div', { className: 'bae-m-card bae-m-idraft' },
        h(P.Notice, { tone: 'warning', title: 'Folder skipped', subtitle: props.reason + ' ' + props.advice }),
        h('div', { className: 'bae-m-idraft-head' },
          h(Artwork, { title: props.cover, size: 132, radius: 'radius-artwork', missing: !props.cover }),
          props.title ? h(P.ImportReleaseSummary, { title: props.title, artist: props.artist }) : h('span', { className: 'bae-mono' }, props.folder)));
    }
    // The folder's images under the release: a ruled Images heading, then each image at 128pt, a button named by its file that opens the lightbox at it (`images`: "artwork title|file name", comma-separated).
    function ImportImages(props) {
      return h('div', { className: 'bae-m-ifiles' }, h(P.FormHeading, null, 'Images'),
        h('div', { className: 'bae-m-iimages' }, list(props.images).map(function (t) { var p = t.split('|'); return h('button', { key: t, type: 'button', className: 'bae-plainbtn bae-m-iimage', 'aria-label': p[1] }, h(Artwork, { title: p[0], size: 128, radius: 'radius-artwork' })); })));
    }
    // One file of a release: its name in mono and its size at the right. `kind`: `opens` (the default), a document or a track sheet, a button named by its file that opens it; `audio`, a track that plays, with its Play button before the size; `other`, a file that opens nothing. `damaged`: why the file is damaged, marked in the warning colour; a damaged file opens nothing.
    function ReleaseFileRow(props) {
      var kind = props.kind || 'opens', opens = kind === 'opens' && !props.damaged;
      var stack = useStackFit(), name = stack.fit('name');
      return h(opens ? 'button' : 'div', { ref: stack.ref, 'data-stack': true, type: opens ? 'button' : null, className: cx(opens && 'bae-plainbtn', 'bae-m-ifile'), 'aria-label': opens ? props.name : null },
        h('span', { className: 'bae-mono bae-m-ifile-name', 'data-cut': 'middle', 'data-cut-start': P.middleCutStart, 'data-key': 'name', style: name ? { width: name.width } : null }, h(CutWords, { text: props.name, cut: name && name.cut })),
        props.damaged ? h('span', { className: 'bae-m-ifile-damaged' }, h(StatusGlyph, { tone: 'warning', set: P.glyphs, size: 'small', weight: 'semibold' }), props.damaged) : null,
        h('span', { 'aria-hidden': true }),
        kind === 'audio' && !props.damaged ? h(Glyph, { set: P.glyphs, name: 'play', size: 'chip', weight: 'bold', frame: [10, null], className: 'bae-muted bae-m-ifile-play', button: 'Play' }) : null,
        h('span', { className: 'bae-m-tertiary bae-m-ifile-size' }, props.size || ''));
    }
    // The release's files that are no track (a rip log, a track sheet that carves no tracks; never an image bae can show), or on a skipped folder's pane every file but its images: a ruled Files heading, then a row per file (`files`: "name|size[|kind]", comma-separated, where kind is `other`, `audio` or `damaged:why`, and a file with none opens).
    // A kind of `ignored:audio` is a CUE sheet the person set to Ignored, which carves no tracks, so it sits in its place in the list as its caption, its place pop-up reading Ignored and its FILE line playing from `audio`, and the person can place it back.
    function ReleaseFiles(props) {
      return h('div', { className: 'bae-m-ifiles' }, h(P.FormHeading, null, 'Files'),
        h('div', null, list(props.files).map(function (f, i) {
          var p = f.split('|'), kind = p[2] || '', damaged = kind.indexOf('damaged:') === 0;
          if (kind.indexOf('ignored:') === 0) return h(P.ImportSheetCaption, { key: p[0], disc: 'Ignored', sheet: p[0], bound: kind.slice('ignored:'.length) });
          return [
            // The line is the list's, so a row that is off dims without it. A sheet's caption draws its own.
            i > 0 ? h('div', { key: 'line ' + p[0], className: 'bae-divider' }) : null,
            h(P.ReleaseFileRow, { key: p[0], name: p[0], size: p[1], kind: damaged ? null : kind || null, damaged: damaged ? kind.slice('damaged:'.length) : null })];
        })));
    }
    // The mapping table: Source | Track | Title | Artist | Length, a side's eyebrow, CUE captions and rows.
    // The table spaces each side's eyebrow, as the app's table does: 2pt above the first side and 16pt above the others, 6pt under each.
    function ImportTable(props) {
      var side = 0;
      var rows = kids(props.children).map(function (c, i) {
        var p = inner(c);
        return p && p.type === P.Eyebrow ? h('div', { key: 'side' + i, className: cx('bae-m-itable-side', side++ === 0 && 'bae-m-itable-side-first') }, c) : c;
      });
      return h('div', { className: 'bae-m-itable-scroll' }, h('div', { className: 'bae-m-itable' }, h('div', { className: 'bae-m-itable-row bae-m-itable-head' }, ['Source', 'Track', 'Title', 'Artist', 'Length'].map(function (t) { return h('span', { key: t, className: 'bae-m-eyebrowtxt' }, t); })), rows));
    }
    // `start`: a CUE image's track, its source cell where the track starts in the image (the sheet's caption names the image once). `listed`: the length the source lists, after the measured `length` in the warning colour, when the two are over 3 s apart, so the row says what disagrees. The title and the artist are fields; an artist the track inherits from the album leaves its field empty, showing Album artist.
    // `added`: a track a save adds and has not made yet, which plays nothing, so it has no Play button. Its column stays, empty, so the source keeps the other rows' edge. The save keeps only such a track's title, so its artist field is turned off.
    function ImportTrackRow(props) {
      var source = useStackFit();
      return h('div', { className: cx('bae-m-itable-row', 'bae-m-itable-track', props.playing && 'bae-m-itable-playing') },
        h('span', { ref: source.ref, 'data-stack': true, className: 'bae-m-isrc' }, props.added ? h('span', { className: 'bae-m-isrc-noplay', 'aria-hidden': true }) : h(Glyph, { set: P.glyphs, name: props.playing ? 'stop' : 'play', size: 'chip', weight: 'bold', frame: [10, 16], className: props.playing ? 'bae-accent' : 'bae-muted', button: props.playing ? 'Stop' : 'Play' }), props.start != null ? h('span', { className: 'bae-num bae-muted' }, props.start) : middleName(source, props.file, 'bae-mono', P.middleCutStart)),
        h('span', { className: 'bae-num' }, props.position),
        h('span', { className: 'bae-m-itable-cell' }, h(P.InlineField, { label: 'Title', value: props.title, placeholder: 'Untitled' })),
        h('span', { className: 'bae-m-itable-cell' }, h(P.AlbumArtistField, { artist: props.artist, chip: props.artistChip, picker: props.artistPicker, inherited: props.inherited, placeholder: 'Artist', column: true, off: props.added })),
        h('span', { className: 'bae-num', style: { justifySelf: 'end', textAlign: 'right' } }, props.length, props.listed ? h('span', { className: 'bae-warning', title: 'Listed length' }, ' ' + props.listed) : null));
    }
    function OmittedFileName(props) {
      var stack = useStackFit();
      return h('div', { ref: stack.ref, 'data-stack': true, className: 'bae-m-omitted-file' }, middleName(stack, props.name, 'bae-mono', P.middleCutStart));
    }
    function omittedAudioAdvice(count) {
      if (mac) {
        return count === 1
          ? 'No track on this release matches this file, so it stays out of your library. To import it, pick another release.'
          : 'No track on this release matches these files, so they stay out of your library. To import them, pick another release.';
      }
      return count === 1 ? 'The release has no track that matches this file.' : 'The release has no tracks that match these files.';
    }
    // What the import pane says while its import waits in line: a clock and the words, in secondary text, where a running import draws its step and bar.
    function ImportQueuedLine(props) {
      var clock = h(Glyph, { set: P.glyphs, name: 'clock', size: 13, frame: [15, 15] });
      var label = props.label || 'Queued to import';
      return h('div', { className: 'bae-m-iqueued bae-muted' },
        mac ? clock : null,
        mac ? label : h(P.Item, { lead: clock, centerLead: true }, label));
    }
    // A CUE sheet's caption: the pop-up of which side or disc the sheet is on (Side A on a record or cassette, Disc 1 elsewhere), CUE, the sheet's name (a button that opens it in the viewer), → and the pop-up of the audio its FILE line is bound to.
    function ImportSheetCaption(props) {
      var stack = useStackFit(), bound = props.bound || 'Choose audio…';
      // A name draws as `stackFit` cuts it, and its whole text names it.
      var name = function (key) { var f = stack.fit(key); return { 'data-cut': 'middle', 'data-cut-start': P.middleCutStart, 'data-key': key, style: { flex: 'none', overflow: 'hidden', whiteSpace: 'pre', width: f ? f.width : null } }; };
      var words = function (key, text) { var f = stack.fit(key); return h(CutWords, { text: text, cut: f && f.cut }); };
      return h('div', { ref: stack.ref, 'data-stack': true, className: 'bae-m-icue' },
        h('button', { type: 'button', role: 'combobox', 'aria-label': 'Side or disc', 'aria-expanded': false, className: 'bae-plainbtn bae-m-icue-disc' }, h('span', { className: 'bae-strong' }, props.disc), h(Glyph, { set: P.glyphs, name: 'down', size: 'badge' })),
        h('span', { className: 'bae-m-detail bae-muted', style: { flex: 'none' } }, 'CUE'),
        h('button', Object.assign({ type: 'button', className: 'bae-plainbtn bae-mono' }, name('s')), words('s', props.sheet)),
        h('span', { className: 'bae-m-tertiary', 'aria-hidden': true }, '→'),
        // The pop-up of an unbound sheet keeps Choose audio… whole.
        props.unbound
          ? h('button', { type: 'button', role: 'combobox', 'aria-label': 'Audio file', 'aria-expanded': false, className: 'bae-plainbtn bae-mono bae-warning', style: { flex: 'none' } }, 'Choose audio…')
          : h('button', Object.assign({ type: 'button', role: 'combobox', 'aria-label': 'Audio file', 'aria-expanded': false, className: 'bae-plainbtn bae-mono bae-muted' }, name('a')), words('a', bound)));
    }
    // Find online: Back (a button) and Identify, the Discogs bar, `commandFailure` (why the pane's last command failed), `busy` (MusicBrainz keeps the identification run or the typed search waiting), then Automatic and Search, each heading a button that opens its section, one open at a time; the open section's heading is the current one, as the Mac marks it selected. `automatic`: the Automatic run's state, `not-started`, `working`, `failed`, `nothing-found` or `found` (the default); `chips`, `titleSearch` and `offered`: its identifier band (MacIdentifierBand). `sentence`: why the folder waits on the person, heading Automatic over a rule. The children fill Search when it is open, and follow the band in Automatic, or follow Search manually when nothing was found. `coverFailure` and `coverError`: why the cover of the picked pressing could not be fetched, under what the run found, with a Retry of that fetch: `coverFailure`, a catalog that did not answer, as a warning line, and `coverError`, any other failure, in a notice with Details. `runFailure`, `matchesFailure` and `searchFailure`: why the read of the run's state, of the matches or of the typed search failed, in a notice with Details in that read's place. `pane`: on Windows and Linux, the form an editor shows it in, at a set height.
    function FindOnline(props) {
      var open = props.open || 'Automatic';
      var disclose = function (label, trailing, body) {
        return h(P.Disclosure, {
          embedded: true, label: label, open: open === label, dimmed: open !== label && props.dimmed === label, trailing: trailing
        }, body);
      };
      var k = kids(props.children);
      var auto = props.automatic || 'found';
      // The picked pressing's cover that could not be fetched.
      var cover = props.coverFailure ? failureLines('cover', [props.coverFailure])
        : props.coverError ? h(P.Notice, { key: 'cover', tone: 'danger', title: props.coverError, secondary: 'Details', action: 'Retry' })
        : null;
      // A read that failed, stated where what it reads would show.
      var readFailure = function (why) { return why ? h(P.Notice, { key: 'read', tone: 'danger', title: why, secondary: 'Details' }) : null; };
      // Above the sections, one block: the Discogs bar, the shared notice with its title, what to do, Open settings and the × that dismisses it; then the pane's failed command, the shared notice with Details; then, while MusicBrainz turns everyone away, the progress line that says so.
      var notices = [
        props.discogsBar ? h(P.Notice, { key: 'discogs', tone: 'info', title: 'Add Discogs to find more pressings', subtitle: 'Many regional releases, reissues and vinyl pressings are only on Discogs. Tokens are free: create one in your Discogs account settings.', action: 'Open settings', dismiss: true }) : null,
        props.commandFailure ? h(P.Notice, { key: 'command', tone: 'danger', title: props.commandFailure, secondary: 'Details' }) : null,
        props.busy ? h(P.Progress, { key: 'busy', label: 'MusicBrainz is busy. Waiting…' }) : null
      ].filter(Boolean);
      return h('div', { className: cx('bae-m-card bae-m-fo', props.pane && 'bae-m-fo-pane') },
        h('div', { className: 'bae-m-fo-head' }, h('button', { type: 'button', className: 'bae-plainbtn bae-accent bae-m-fo-back' }, h(Glyph, { set: P.glyphs, name: 'down', point: 'backward', size: 'small' }), 'Back'), h('span', { className: 'bae-strong', style: { position: 'absolute', left: 0, right: 0, margin: '0 auto', textAlign: 'center', pointerEvents: 'none' } }, 'Identify')),
        h('div', { className: 'bae-divider' }),
        notices.length ? h('div', { className: 'bae-m-fo-notices' }, notices) : null,
        // Automatic's header ends in what its run has to say: the spinner while it works, the warning glyph when it failed, 0 when nothing matched.
        disclose('Automatic', auto === 'working' ? h(P.Spinner, { size: 11 }) : auto === 'failed' || auto === 'failure-lines' || auto === 'error' ? h(StatusGlyph, { tone: 'warning', set: P.glyphs, size: 'small', weight: 'semibold', label: 'Failed' }) : auto === 'nothing-found' ? h(StatusChip, null, '0') : auto === 'queued' ? h(Glyph, { set: P.glyphs, name: 'clock', size: 'small', className: 'bae-muted', label: 'Queued' }) : auto === 'no-signals' || auto === 'awaiting-catalog' ? h('span', { className: 'bae-m-idchip-dashmark', role: 'img', 'aria-label': 'Nothing to run' }) : null,
        open !== 'Automatic' ? null : props.runFailure ? h('div', { className: 'bae-m-fo-body' }, readFailure(props.runFailure)) : auto !== 'unread' ? h('div', { className: 'bae-m-fo-body' }, automaticContent(auto, props.sentence, props.chips ? { chips: props.chips, titleSearch: props.titleSearch, offered: props.offered, scanning: props.scanning } : null, readFailure(props.matchesFailure) || k, props.failures, cover)) : null),
        h('div', { className: 'bae-divider' }),
        disclose('Search', null, h('div', { className: 'bae-m-fo-body' }, k, readFailure(props.searchFailure))));
    }
    // Automatic's section from its run's state: before any run, Search manually alone; otherwise the sentence over a rule, the run's identifier band (`band`, the band's props) over a rule, then No results, Search manually and the children (the way to answer) when nothing matched, or else the children (what the run found).
    function automaticContent(auto, sentence, band, found, failures, cover) {
      var searchManually = function (key) { return h(P.Button, { key: key }, 'Search manually'); };
      var zone = function (key, below, content) { return h('div', { key: key, className: cx('bae-m-fo-empty', below ? 'bae-m-fo-empty-below' : 'bae-m-fo-empty-alone') }, content); };
      if (auto === 'not-started') return zone('z', false, searchManually('s'));
      // Before the run has a band: queued waits on the identification queue, and a folder with nothing to look up offers Search manually.
      if (auto === 'queued') return zone('z', false, [h('span', { key: 'q', className: 'bae-muted' }, 'Queued to be identified'), h(P.Button, { key: 'c', size: 'small' }, 'Cancel')]);
      if (auto === 'no-signals') return zone('z', false, [sentence ? h('span', { key: 't', style: { textAlign: 'center' } }, sentence) : h('span', { key: 't', className: 'bae-muted' }, 'No Disc ID, barcode, or catalog number found'), searchManually('s'), found]);
      // A run bae broke on its own side: a quiet centred notice with Details, which opens the error's words, and Retry.
      if (auto === 'error') return h('div', { key: 'z', className: 'bae-m-fo-error' }, h(P.Notice, { layout: 'centered', quiet: true, tone: 'warning', title: 'Could not identify this folder.', secondary: 'Details', action: 'Retry' }));
      return [
        sentence ? h('div', { key: 's' }, sentence) : null,
        sentence ? h('div', { key: 'r', className: 'bae-divider' }) : null,
        band ? h(P.IdentifierBand, Object.assign({ key: 'b' }, band)) : null,
        band ? h('div', { key: 'd', className: 'bae-divider' }) : null,
        auto === 'nothing-found' ? h('div', { key: 'n', className: 'bae-m-fo-empty bae-m-fo-empty-below' }, h('span', { className: 'bae-muted' }, 'No results'), searchManually('s'), found) : null,
        // A catalog number to turn on is all the folder offers: the band's chips, and below them only the way to answer.
        auto === 'awaiting-catalog' ? h('div', { key: 'a', className: 'bae-m-fo-empty bae-m-fo-empty-below' }, found) : null,
        // A lookup failed and the ones that answered found nothing: each failure no chip shows, a line each, with one Retry beneath.
        auto === 'failure-lines' ? failureLines('l', String(failures || '').split('|').filter(Boolean)) : null,
        auto === 'nothing-found' || auto === 'awaiting-catalog' || auto === 'failure-lines' ? null : h(React.Fragment, { key: 'f' }, found),
        cover];
    }
    // Why lookups failed, a warning line each, with one Retry beneath.
    function failureLines(key, lines) {
      return h('div', { key: key, className: 'bae-m-fo-failures' }, lines.map(function (f) { return h('div', { key: f, className: 'bae-m-fo-failure' }, h(StatusGlyph, { tone: 'warning', set: P.glyphs, size: 'small', weight: 'semibold', label: 'Failed' }), h('span', null, f)); }), h(P.Button, { kind: 'borderless' }, 'Retry'));
    }
    // One identifier the folder's files state, in one of three looks (`state`): `off`, an outline, for an identifier the run leaves out, struck out or not yet put in, such as a catalog number the folder offers that no release confirms; `on` (the default), the hover fill, for one the run asks about; `found`, the accent's tint, for one that found releases. `dash`: a dash after the label for an identifier the files leave out, with no fill and no ring.
    // The label is in the chip type, the value on a dark inset of the chip's fill in the detail type. A chip of several values (" · "-separated, the files' ISRCs) shows the first, then a +N button that opens a popover listing every one, a line each; `moreShown` draws that popover open, after the chip. The band sets `moreOpen` instead, which shows the button open and leaves the popover to the band.
    // `toggles`: the chip is a button that leaves its identifier out of the run or puts it back. `fields`: the title search's words, "Artist=…,Title=…", each name followed by its field in place of the label and value.
    // `trailing`: what follows the value while a lookup of it is out or has failed, in the chip's look: `searching`, Searching… in the chip type in tertiary text; `failed`, the warning status glyph (`reason` on hover) and the Retry button, arrow.clockwise in the accent, a compact space apart, both at the small icon size.
    // The words a chip carries while what feeds it is out: a catalog asked about its value (`searching`), the Disc ID or the ISRCs still being read off the folder (`reading`), the title search waiting on the identifiers' lookups (`waiting`).
    var WAITS = { searching: 'Searching…', reading: 'Reading…', waiting: 'Waiting…' };
    function IdentifierChip(props) {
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
            h('span', { className: 'bae-m-idchip-warn', title: props.reason || null }, h(StatusGlyph, { tone: 'warning', set: P.glyphs, size: 'small', weight: 'semibold', label: 'Failed' })),
            h(Glyph, { set: P.glyphs, name: 'retry', size: 'small', className: 'bae-accent', button: 'Retry' }))
        : null;
      var look = cx('bae-m-idchip', 'bae-m-idchip-' + st);
      // A chip that toggles and offers Retry is a box holding two buttons, the toggle (its label and value) and Retry, since one button can't hold another.
      if (props.toggles && props.trailing === 'failed') return h('span', { className: look }, h('button', { type: 'button', 'aria-label': name, className: 'bae-plainbtn bae-m-idchip-toggle' }, content), trail);
      var chip = h(props.toggles ? 'button' : 'span', { type: props.toggles ? 'button' : null, 'aria-label': name, className: cx(props.toggles && 'bae-plainbtn', look) }, content, trail);
      return props.moreShown && several ? h('span', { className: 'bae-m-idchip-shown' }, chip, valuesPopover(values)) : chip;
    }
    // The popover of every value of a chip, a line each in the value's type, hanging from the chip's open +N button. It is a window of its own, so it comes after everything in the window the button is in.
    function valuesPopover(values) {
      return h('span', { className: 'bae-m-idchip-pop' }, h(P.Popover, { width: 150, top: 10, right: -75, arrow: 75 }, h('div', { className: 'bae-m-idchip-codes' }, values.map(function (v, i) { return h('div', { key: i }, v); }))));
    }
    // The identifier chips: "Label|value|state[|trailing]", comma-separated, each state `off`, `on`, `found` or `dash` and each trailing `searching` or `failed`, or `failed:reason` (MacIdentifierChip). A Disc ID, Barcode or Catalog # chip that holds a value toggles. `titleSearch`: the words the run searches by, "artist|title|state", one chip after the others that reads Artist and Title, each followed by its field, `found` unless given.
    // `offered`: the catalog numbers the folder offers that no release confirms, comma-separated, each an off Catalog # chip that puts its number into the run. The band folds them after the other chips, behind a "+N more" button with their count. `candidates`: `folded` (the default) or `shown`, which draws every one, then the button, which reads Show fewer. `open`: the label of the chip whose +N popover is drawn open, such as ISRC, after the band.
    var TOGGLED_IDENTIFIERS = ['Disc ID', 'Barcode', 'Catalog #'];
    function IdentifierBand(props) {
      var parts = list(props.chips).map(function (c) { return c.split('|'); });
      var chip = function (p, i) { var trail = String(p[3] || '').split(':'); return h(P.IdentifierChip, { key: i, label: p[0], value: p[1], state: p[2], trailing: trail[0] || null, reason: trail[1] || null, toggles: TOGGLED_IDENTIFIERS.indexOf(p[0]) >= 0 && !!p[1] && p[2] !== 'dash', moreOpen: p[0] === props.open }); };
      var opened = parts.filter(function (p) { return p[0] === props.open; })[0];
      var title = props.titleSearch ? String(props.titleSearch).split('|') : null;
      var offered = list(props.offered), shown = props.candidates === 'shown';
      return h('div', { className: 'bae-m-band' },
        parts.map(chip),
        title ? h(P.IdentifierChip, { key: 't', fields: 'Artist=' + title[0] + ',Title=' + (title[1] || ''), state: title[2] || 'found', trailing: title[3] || null }) : null,
        shown ? offered.map(function (n, i) { return chip(['Catalog #', n, 'off'], 'c' + i); }) : null,
        offered.length ? h('button', { type: 'button', className: 'bae-plainbtn', title: 'Catalog numbers found in the folder that no release confirms' }, h(StatusChip, null, shown ? 'Show fewer' : '+' + offered.length + ' more')) : null,
        props.scanning ? h('span', { key: 'a', className: 'bae-m-idchip-scanning' }, h('span', { className: 'bae-m-idchip-wait' }, props.scanning === true ? 'Reading artwork…' : 'Reading artwork, ' + props.scanning + '…')) : null,
        opened ? valuesPopover(opened[1].split(' · ')) : null);
    }
    // Find online's pressings as one table: each album (MacReleaseGroup, the children) and its pressings, on one grid that every row shares, so each column starts at one x on every row. The columns are the year, the label, the catalog number, the country, the format and the details, then one for each identifier kind the band found (`kinds`, comma-separated in the band's order), then the chevron. The kinds' names head their columns once, above the first album; the other columns have no headings. A title search's or a typed search's results have no identifier columns.
    // Each column but the details is as wide as its widest cell, and never narrower: the year at least 48pt (MacPressingRow's year cell holds 40pt of it, the row's inset the rest), the label at least 200pt (its cell's least width). The details column takes the spare width, at least 150pt, so a table wider than its box runs past the box's edge. The chevron's column is its 11pt frame and a section's space before it.
    var PressingKinds = React.createContext([]);
    function PressingTable(props) {
      var kinds = list(props.kinds);
      var tracks = ['max-content', 'minmax(max-content, 200px)', 'max-content', 'max-content', 'max-content', 'minmax(100px, 1fr)'].concat(kinds.map(function () { return 'max-content'; }), ['calc(11px + var(--space-section))']);
      return h(PressingKinds.Provider, { value: kinds }, h('div', { className: 'bae-m-ptable', style: { gridTemplateColumns: tracks.join(' ') } },
        kinds.length ? h('div', { className: 'bae-m-ptable-kinds' }, kinds.map(function (k, i) { return h('span', { key: k, className: 'bae-m-ptable-kind', style: { gridColumn: 7 + i } }, k); })) : null,
        h('div', { className: 'bae-m-ptable-groups' }, props.children)));
    }
    // A found album's header on the table's grid: its cover at 40pt (the picture `cover` names when the title is not the album's name, as a title that joins two releases' titles), as wide as the year's column at its least, then its title over its artist, starting where the label does, on a rule.
    function ReleaseCard(props) {
      return h('div', { className: 'bae-m-rcard' },
        h('div', { className: 'bae-m-rcard-head' },
          h('span', { className: 'bae-m-rcard-cover' }, h(Artwork, { title: props.cover || props.title, size: 40, radius: 'radius-artwork' })),
          h('div', { className: 'bae-m-rcard-text' }, h('span', { className: 'bae-strong bae-ellipsis' }, props.title), props.artist ? h('span', { className: 'bae-muted bae-ellipsis' }, props.artist) : null)),
        h('div', { className: 'bae-m-rcard-rule' }));
    }
    // A found album in MacPressingTable: its header (MacReleaseCard: `title`, `artist`), then its pressings, the children (MacPressingRows), and under them the Discogs data notice when one of them is from Discogs (`discogsNotice`), starting where the rows' text starts.
    function ReleaseGroup(props) {
      return h('div', { className: 'bae-m-rgroup' }, h(P.ReleaseCard, { title: props.title, artist: props.artist, cover: props.cover }), props.children,
        props.discogsNotice ? h('div', { className: 'bae-m-rgroup-notice' }, h(P.DiscogsDataNotice)) : null);
    }
    // A fact about a pressing. A fact the pressing's records state differently is every record's value, each followed by its catalog's name: "1992 MusicBrainz / 1993 Discogs", written `value` "1992:MusicBrainz|1993:Discogs". A fact one record states alone is shown as stated. It draws in the type of the text around it.
    function SourcedValue(props) {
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
    function PressingRow(props) {
      var kinds = React.useContext(PressingKinds), matches = list(props.matches);
      var sv = function (v) { return v ? h(P.SourcedValue, { value: v }) : null; };
      // Each value is one Text, cut at its cell's edge, so the cell lays it out as a box at its half-point width.
      var cell = function (key, className, value, extra) { return h('span', { key: key, className: cx('bae-m-prow-cell', 'bae-m-prow-text', extra) }, value ? h('span', { className: cx('bae-m-text bae-ellipsis', className) }, value) : null); };
      var words = list(props.details), stack = useStackFit();
      // A word, or the notes, draws as `stackFit` cuts it at the end: Limited e… Numbered.
      var cut = function (key, className, text) { var f = stack.fit(key); return h('span', { key: key, 'data-cut': 'tail', 'data-key': key, className: className, style: f ? { width: f.width } : null }, h(CutWords, { text: text, cut: f && f.cut })); };
      var details = [words.length ? h('span', { key: 'd', 'data-stack': true, className: 'bae-m-prow-words' }, words.map(function (w, i) { return cut('w' + i, null, w); })) : null,
        props.notes ? cut('n', 'bae-m-text bae-m-prow-notes', sv(props.notes)) : null,
        props.inLibrary ? h('span', { key: 'l', className: 'bae-m-prow-inlib' }, h(StatusGlyph, { tone: 'success', set: P.glyphs, size: tokenPoints('type-detail-size'), weight: 'regular' }), h('span', null, 'In library')) : null].filter(Boolean);
      return h('div', { className: cx('bae-m-prow', props.selected && 'bae-m-prow-selected', props.inLibrary && 'bae-m-prow-inlibrary') },
        cell('y', 'bae-strong bae-num', sv(props.year), 'bae-m-prow-year'),
        cell('l', 'bae-muted', sv(props.label), 'bae-m-prow-label'),
        cell('c', 'bae-m-tertiary', sv(props.catalog)),
        cell('o', 'bae-m-tertiary', sv(props.country)),
        cell('f', 'bae-m-tertiary', sv(props.format)),
        h('span', { className: 'bae-m-prow-cell bae-m-prow-details' }, details.length ? h('span', { ref: stack.ref, 'data-stack': true, className: 'bae-m-tertiary bae-m-prow-details-line' }, details) : null),
        kinds.map(function (k) { return h('span', { key: 'k' + k, className: 'bae-m-prow-mark' }, matches.indexOf(k) >= 0 ? h('span', { className: 'bae-m-prow-dot', role: 'img', 'aria-label': k }) : null); }),
        h('span', { className: 'bae-m-prow-chevron' }, h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'small', frame: [11, null], className: props.selected ? 'bae-accent' : 'bae-m-tertiary' })),
        props.reading ? h('div', { className: 'bae-m-prow-step' }, h(P.Progress, { label: props.reading })) : null,
        props.readingFull ? h('div', { className: 'bae-m-prow-step bae-muted' }, 'Reading the release in full…') : null);
    }
    // The line closing Find online's list of a run whose agreement set releases aside: closed, it counts them ("3 more releases", `count`); open (`shown`), it reads Show fewer, and every release set aside is on its album's card above it. A disclosure's chevron leads, pointing right closed and down open.
    function NarrowedOut(props) {
      var n = Number(props.count || 3);
      return h('button', { type: 'button', className: 'bae-plainbtn bae-m-narrowed', 'aria-expanded': !!props.shown }, h('span', { 'aria-hidden': true, className: props.shown ? 'bae-m-narrowed-open' : 'bae-m-narrowed-closed' }, h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'small' })), props.shown ? 'Show fewer' : n + ' more releases');
    }
    // A line of words under a found pressing's row, in the detail type, set in to the row's text: `warning` says why the release found was not picked for the folder, in the warning colour; otherwise the words are tertiary, as a source's missing results are.
    function PressingNote(props) {
      return h('div', { className: cx('bae-m-pnote', props.warning ? 'bae-warning' : 'bae-m-tertiary') }, props.children);
    }
    return {
      AlbumArtistField: AlbumArtistField, AlbumPicker: AlbumPicker, AnswerAction: AnswerAction, FindOnline: FindOnline,
      FormHeading: FormHeading, IdentifierBand: IdentifierBand, IdentifierChip: IdentifierChip, IdentifyBar: IdentifyBar,
      ImportDestination: ImportDestination, ImportFolderLine: ImportFolderLine, ImportImages: ImportImages, ImportQueuedLine: ImportQueuedLine,
      ImportReleaseSummary: ImportReleaseSummary, ImportSheetCaption: ImportSheetCaption, ImportTable: ImportTable, ImportTrackRow: ImportTrackRow,
      InlineField: InlineField, InvalidCandidateCard: InvalidCandidateCard, NarrowedOut: NarrowedOut, PeoplePicker: PeoplePicker,
      PressingNote: PressingNote, PressingRow: PressingRow, PressingTable: PressingTable, ReleaseCard: ReleaseCard,
      ReleaseEditor: ReleaseEditor, ReleaseFields: ReleaseFields, ReleaseFileRow: ReleaseFileRow, ReleaseFiles: ReleaseFiles,
      ReleaseGroup: ReleaseGroup, ReleaseIdentity: ReleaseIdentity, SearchSourceLine: SearchSourceLine, SourcedValue: SourcedValue
    };
  }
  desktopParts(MAC, desktopReleaseEditing(MAC));
  var MacAlbumArtistField = MAC.AlbumArtistField, MacAlbumPicker = MAC.AlbumPicker, MacAnswerAction = MAC.AnswerAction;
  var MacFindOnline = MAC.FindOnline, MacFormHeading = MAC.FormHeading, MacIdentifierBand = MAC.IdentifierBand;
  var MacIdentifierChip = MAC.IdentifierChip, MacIdentifyBar = MAC.IdentifyBar, MacImportDestination = MAC.ImportDestination;
  var MacImportFolderLine = MAC.ImportFolderLine, MacImportImages = MAC.ImportImages, MacImportQueuedLine = MAC.ImportQueuedLine;
  var MacImportReleaseSummary = MAC.ImportReleaseSummary, MacImportSheetCaption = MAC.ImportSheetCaption, MacImportTable = MAC.ImportTable;
  var MacImportTrackRow = MAC.ImportTrackRow, MacInlineField = MAC.InlineField, MacInvalidCandidateCard = MAC.InvalidCandidateCard;
  var MacNarrowedOut = MAC.NarrowedOut, MacPeoplePicker = MAC.PeoplePicker, MacPressingNote = MAC.PressingNote;
  var MacPressingRow = MAC.PressingRow, MacPressingTable = MAC.PressingTable, MacReleaseCard = MAC.ReleaseCard;
  var MacReleaseEditor = MAC.ReleaseEditor, MacReleaseFields = MAC.ReleaseFields, MacReleaseFileRow = MAC.ReleaseFileRow;
  var MacReleaseFiles = MAC.ReleaseFiles, MacReleaseGroup = MAC.ReleaseGroup, MacReleaseIdentity = MAC.ReleaseIdentity;
  var MacSearchSourceLine = MAC.SearchSourceLine, MacSourcedValue = MAC.SourcedValue;
