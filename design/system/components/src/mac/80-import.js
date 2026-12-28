  // ---- Import (macOS) ----
  // The Import components that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopImport(P) {
    // A search or filter field: the magnifier, in a square its icon size wide as the app frames it, then the text. `kind`: `search` (the default), the title bar's rounded field, 300pt wide; `filter`, a toolbar's 160pt field; `inline`, a field with no box that fills the rest of its row. `label` names it and shows while it is empty (Search unless given); `value` is the text typed. `focused` rings the search field in the accent; `off` dims a field that has nothing to filter and takes no typing.
    function SearchField(props) {
      var kind = props.kind || 'search', label = props.label || 'Search';
      var input = h('input', { type: 'text', className: 'bae-m-bareinput', defaultValue: props.value || '', placeholder: label, 'aria-label': label, spellCheck: false, disabled: props.off ? true : null });
      if (P.face && props.focused && !props.off) input = gpuiFieldWithCaret(input, props.value, false);
      return h('span', { className: cx('bae-m-sfield', 'bae-m-sfield-' + kind, props.focused && 'bae-m-sfield-focused', props.off && 'bae-off') },
        h(Glyph, { set: P.glyphs, name: 'search', size: kind === 'search' ? 'medium' : 'small', square: true, className: kind === 'filter' ? null : 'bae-m-tertiary' }),
        input);
    }
    // A progress line shows the phase, a bar and an optional count. No `value` means the wait has no known length. `inline` draws the line in the detail style.
    function ProgressLine(props) {
      var value = props.value == null || props.value === '' ? NaN : Number(props.value);
      return h('div', { className: cx('bae-m-pline', props.inline && 'bae-m-pline-inline') },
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
    // A dropdown for picking several things and adding new ones, as the artist field's picker does for people: the picked rows (`picked`, each a row that ends in ✕), then a label (`suggestedLabel`, Suggested) over rows the person may pick instead (`suggested`), then the label `searchLabel` (Search) over the search field (`placeholder`, `query`), then what the search found (`found`, rows that pick), then `note`, one line in secondary text where more found rows would be (what the search could not ask), and last the Add row (`add`: the words of the new thing, as typed). `focused`: the search field has the keyboard. The caller supplies the rows. The dropdown hangs from the middle of the bottom of what opens it (`Popover`'s `center`). The labels, the note and the Add row start where the rows' pictures start.
    function PickList(props) {
      var label = function (t) { return h(P.SearchSection, { key: t, title: t }); };
      var rows = function (nodes) { return kids(nodes); };
      return h(P.Popover, { center: true, flush: true, width: 360 },
        h('div', { className: 'bae-m-picklist' },
          rows(props.picked),
          props.suggested && rows(props.suggested).length ? [label(props.suggestedLabel || 'Suggested'), rows(props.suggested)] : null,
          label(props.searchLabel || 'Search'),
          h('div', { className: 'bae-m-picklist-field' }, h(P.TextField, { placeholder: props.placeholder, value: props.query, label: props.fieldLabel || 'Search', labelHidden: true, state: props.focused ? 'focused' : undefined })),
          rows(props.found),
          props.note ? h('div', { className: 'bae-m-picklist-note' }, props.note) : null,
          props.add ? h('button', { type: 'button', className: 'bae-plainbtn bae-accent bae-m-idraft-add bae-m-picklist-add' }, h(Glyph, { set: P.glyphs, name: 'add', size: 'small' }), props.add) : null));
    }
    // Found, Imported and Skipped, each a tab named with its count, `tab` the one open (Found unless given).
    function ImportTabs(props) {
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
    function ImportFilterRow(props) {
      var ind = function (label, className, child, extra) { return h('button', Object.assign({ type: 'button', className: cx('bae-plainbtn', 'bae-m-isb-ind', className), 'aria-label': label, title: label }, extra), child); };
      return h('div', { className: 'bae-m-isb-filter' },
        h(P.SearchField, { kind: 'inline', label: 'Filter', value: props.filter }),
        props.narrowed ? h('span', { className: 'bae-muted bae-num bae-m-detail' }, props.narrowed) : null,
        // Once text is typed, ⓧ empties the field.
        props.filter ? ind('Clear filter', 'bae-m-tertiary', h(Glyph, { set: P.glyphs, name: 'removefill', size: 'medium' })) : null,
        props.identifying ? ind('Identifying', null, identifyingRing(props.identifying)) : null,
        props.importing ? ind('Importing…', 'bae-muted', h(Glyph, { set: P.glyphs, name: 'saveAs', size: 'medium' })) : null,
        // The button's name says what the spinner shows, so the spinner is not read on its own, as the app's button reads.
        props.scanning ? ind('Scanning folders', null, h('span', { 'aria-hidden': true, style: { display: 'flex' } }, h(P.Spinner, { size: 12 }))) : null,
        // `problem`: a watched folder has a problem, which marks the button instead of the filter's dot.
        ind('Sorting, filtering and watched folders', 'bae-muted', [h(Glyph, { key: 'g', set: P.glyphs, name: 'ellipsis', size: 'medium' }),
          props.problem ? h('span', { key: 'p', className: 'bae-m-isb-problem' }, h(StatusGlyph, { tone: 'danger', set: P.glyphs, size: 'badge', weight: 'regular' }))
            : props.filtered ? h('span', { key: 'd', className: 'bae-m-isb-dot' }) : null], { 'aria-haspopup': 'menu' }));
    }
    // The left column: the tabs, the filter row, then the rows, or `empty`, the line an empty list shows.
    function ImportSidebar(props) {
      return h('div', { className: 'bae-m-isb', style: props.narrow ? { width: 410 } : null },
        h(P.ImportTabs, { tab: props.tab, found: props.found, imported: props.imported, skipped: props.skipped }),
        h('div', { className: 'bae-divider' }),
        h(P.ImportFilterRow, { filter: props.filter, narrowed: props.narrowed, identifying: props.identifying, importing: props.importing, scanning: props.scanning, filtered: props.filtered, problem: props.problem }),
        h('div', { className: 'bae-divider' }),
        props.empty ? h(P.ContentUnavailable, { title: props.empty }) : h('div', { className: 'bae-m-isb-list' }, props.children));
    }
    // The Import section before any folder is added: the line that says what to do, Import folder…, and Add Discogs key… while bae has no Discogs key it can use (`discogs` hides it).
    function ImportEmptyState(props) {
      return h('div', { className: 'bae-m-iempty' },
        h('div', { className: 'bae-m-iempty-line' }, 'Add a folder to import music from'),
        h('div', { className: 'bae-m-iempty-actions' }, h(P.Button, null, 'Import folder…'), props.discogs ? null : h(P.Button, null, 'Add Discogs key…')));
    }
    // The first child is an ImportSidebar. A divider line follows it. The pane shows the other children or an empty state when `noSelection` is set.
    function ImportWindow(props) {
      var k = kids(props.children);
      return h('div', { className: 'bae-m-isplit' }, k[0], h('div', { className: 'bae-m-isplit-line' }),
        props.noSelection ? h('div', { className: 'bae-m-ipane-empty' }, h(P.ContentUnavailable, { title: 'Select a folder', description: 'Choose a scanned folder to search for metadata.' }))
          : h('div', { className: 'bae-m-ipane' }, k.slice(1)));
    }
    function ImportFolderName(props) {
      var stack = useStackFit();
      return h('span', { ref: stack.ref, 'data-stack': true, className: 'bae-m-import-folder-name' },
        middleName(stack, props.name, props.mono && 'bae-mono', P.middleCutStart));
    }
    // A group of folders, a button that folds the group: chevron and the folder's name.
    function ImportGroupHeader(props) {
      return h('button', { type: 'button', className: 'bae-plainbtn bae-m-igh', 'aria-expanded': !props.closed, 'aria-label': props.name },
        h(Glyph, { set: P.glyphs, name: 'down', size: 'small', square: true, className: 'bae-m-tertiary', point: props.closed ? 'forward' : null }),
        h(ImportFolderName, { key: props.name, name: props.name }));
    }
    // One candidate: cover, title over artist (or the folder's name), then while it imports or uploads the step or the upload with its bar, the trailing badge or wait mark. `busy`: MusicBrainz keeps the row's identification waiting, which a line says. `error` is a skipped folder's reason, under the title and artist or the folder's name.
    function ImportRow(props) {
      var trail = props.badge ? h(StatusChip, { tone: props.badgeTone || 'warning' }, props.badge)
        : props.state === 'identifyQueued' || props.state === 'importQueued' ? h(Glyph, { set: P.glyphs, name: 'clock', size: 'small', frame: [12, 12], className: 'bae-muted', label: props.state === 'importQueued' ? 'Queued to import' : 'Queued to identify' })
        : props.state === 'identifying' ? h(P.Spinner, { size: 12 }) : null;
      var line1 = props.folder ? h('div', { className: 'bae-m-irow-folder' },
        h(Glyph, { set: P.glyphs, name: 'folder', size: 'medium', frame: [13, null], className: 'bae-muted' }),
        h(ImportFolderName, { key: props.folder, name: props.folder, mono: true }))
        : h('div', { className: 'bae-m-irow-t' }, h('span', { className: cx('bae-ellipsis', !props.title && 'bae-muted') }, props.title || 'Album title'), props.record ? h(Glyph, { set: P.glyphs, name: 'external', size: 'medium', frame: [13, 13], className: 'bae-muted', label: 'Identified' }) : h('span', { className: 'bae-m-irow-noarrow' }));
      var line2 = props.folder ? null : h('div', { className: 'bae-m-irow-sub bae-ellipsis' }, props.artist);
      var step = props.state === 'importing' ? h(P.ProgressLine, { inline: true, label: props.step || 'Reading files…', value: props.progress == null ? 0.4 : props.progress })
        : props.state === 'uploading' ? h(P.ProgressLine, { inline: true, label: 'Uploading', value: props.progress == null ? 0.4 : props.progress })
        : props.busy ? h('div', { className: 'bae-m-irow-sub bae-ellipsis' }, 'MusicBrainz is busy. Waiting…')
        : null;
      var line3 = props.error ? h('div', { className: 'bae-m-irow-sub bae-ellipsis' }, props.error) : null;
      return h('div', { className: cx('bae-m-irow', props.grouped && 'bae-m-irow-grouped', props.selected && 'bae-m-irow-selected') },
        props.grouped ? h('span', { className: 'bae-m-irow-rail' }) : null,
        h(Artwork, { title: props.cover || props.title || props.folder, size: 'size-row-artwork', radius: 'radius-artwork', missing: props.noCover }),
        h('div', { className: 'bae-m-irow-text' }, line1, line2, step, line3), h('span', { style: { flex: 'none', marginLeft: 'auto' } }, trail));
    }
    // One bulk action: its name, then how many of the selected folders it applies to (`count`), dimmed when none. `strong` sets the name in the strong type and the count in the accent, for Import and Combine. `to`: where the import goes, Import's destination pop-up, before the count; the row's button then holds only the name, so the pop-up is a control of its own.
    function BulkActionRow(props) {
      var n = props.count, off = !n, row = cx('bae-m-bulkrow', off && 'bae-m-bulkrow-off'), type = props.strong ? 'bae-strong' : 'bae-muted';
      var chip = h(StatusChip, { tone: props.strong ? 'accent' : 'neutral' }, String(n || 0));
      if (props.to == null) return h('button', { type: 'button', disabled: off || null, className: row }, h('span', { className: type, style: { flex: 1 } }, props.label), chip);
      return h('div', { className: row },
        h('button', { type: 'button', disabled: off || null, className: 'bae-plainbtn ' + type, 'aria-label': props.label + ' ' + props.to + ' ' + (n || 0) }, props.label),
        h('span', { style: { flex: 1 } }), h(P.ImportDestination, { to: props.to, off: off }), chip);
    }
    // Several rows selected: the count, then the actions in groups, each with how many it applies to.
    function ImportBulk(props) {
      // `to` puts Import's destination on Import's own line, before its count.
      // `offers`: "action:count" pairs, comma-separated; only these actions draw a row, with the count given, and a group with no row draws nothing, as the app draws what the selection offers. Left out, every action draws, which shows the whole card.
      var offered = props.offers == null ? null : list(props.offers).map(function (o) { var p = o.split(':'); return { label: p[0], count: Number(p[1]) }; });
      var row = function (label, n, strong, to) {
        if (offered) { var o = offered.filter(function (x) { return x.label === label; })[0]; if (!o) return null; n = o.count; }
        return h(P.BulkActionRow, { key: label, label: label, count: n, strong: strong, to: to });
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
          grp(null, [row(P.revealFolder, n)]))),
        props.running ? h('div', { style: { width: 440, display: 'flex', gap: 'var(--space-group)', alignItems: 'flex-end' } }, h('div', { style: { flex: 1 } }, h(P.Progress, { label: props.running, value: 0.4 })), h(P.Button, null, 'Cancel')) : null);
    }
    return {
      RecordLinks: RecordLinks, SearchField: SearchField, ProgressLine: ProgressLine, PickList: PickList,
      ImportTabs: ImportTabs, ImportFilterRow: ImportFilterRow, ImportSidebar: ImportSidebar,
      ImportEmptyState: ImportEmptyState, ImportWindow: ImportWindow, ImportGroupHeader: ImportGroupHeader,
      ImportRow: ImportRow, BulkActionRow: BulkActionRow, ImportBulk: ImportBulk
    };
  }
  desktopParts(MAC, desktopImport(MAC));
  var MacPickList = MAC.PickList, MacRecordLinks = MAC.RecordLinks;
  var MacSearchField = MAC.SearchField, MacProgressLine = MAC.ProgressLine;
  var MacImportTabs = MAC.ImportTabs, MacImportFilterRow = MAC.ImportFilterRow, MacImportSidebar = MAC.ImportSidebar;
  var MacImportEmptyState = MAC.ImportEmptyState, MacImportWindow = MAC.ImportWindow, MacImportGroupHeader = MAC.ImportGroupHeader;
  var MacImportRow = MAC.ImportRow, MacBulkActionRow = MAC.BulkActionRow, MacImportBulk = MAC.ImportBulk;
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
      var measured = function (run) {
        text.data = run;
        range.selectNodeContents(text);
        return range.getBoundingClientRect().width;
      };
      var share = Number(el.getAttribute('data-cut-start'));
      if (share) {
        // Each end takes whole characters, each at its own width, until the next would pass its share.
        var room = offer - measured('…');
        var taken = function (run, budget) {
          var used = 0, count = 0;
          while (count < run.length && used + measured(run[count]) <= budget) used += measured(run[count++]);
          return count;
        };
        var start = taken(segments, room * share), end = taken(segments.slice().reverse(), room * (1 - share));
        words = segments.slice(0, start).join('') + '…' + segments.slice(segments.length - end).join('');
        width = measured(words);
      } else for (var kept = segments.length - 1; kept >= 0; kept--) {
        // The glyph beside the ellipsis can kern against it. Measure the line
        // the browser will draw with the ellipsis in place.
        var head = middle ? Math.floor(kept / 2) : kept, tail = kept - head;
        // Spend space next to the ellipsis on the suffix when the prefix ends in a space.
        while (middle && head > 0 && /^\s$/u.test(segments[head - 1])) {
          head--;
          tail++;
        }
        var start = segments.slice(0, head).join('');
        words = start + '…' + segments.slice(segments.length - tail).join('');
        width = measured(words);
        if (width <= offer) break;
      }
      text.data = original;
      return { cut: words, width: share ? offer : width };
    };
    return { key: el.getAttribute('data-key'), width: whole, flex: whole, cut: cut };
  }
  // A row of texts laid out as SwiftUI's HStack lays it out, for a board row whose app cuts its texts. The row (`data-stack`) offers its children the room its gaps leave, in turn, the least flexible first, each an equal share of what is left, and each takes what it needs of its share. A text (`data-cut`: `tail`, or `middle` for a file name) takes its whole width when it fits; otherwise AppKit cuts it to the most characters that fit with an ellipsis, at the end, or in the middle with half from each end and the end taking the odd one, and the text takes the width it then draws. GPUI's middle cut (`data-cut-start`) keeps that share of the room at the start, and the text keeps the whole room, which GPUI's layout gives its box before it cuts. A row inside the row (`data-stack`) takes what its own children take, and any other child keeps its own width.
  // `fit(key)` gives the text whose `data-key` is key its width and the cut words to draw, nil while the row draws every text whole to measure it: at first, and again once the page's fonts load.
  function useStackFit() {
    var row = React.useRef(null), fit = React.useState(null);
    useFontsReady(function () { fit[1](null); });
    React.useLayoutEffect(function () {
      var element = row.current;
      if (!element) return;
      var width = element.clientWidth;
      var observer = new ResizeObserver(function () {
        if (width === element.clientWidth) return;
        width = element.clientWidth;
        fit[1](null);
      });
      observer.observe(element);
      return function () { observer.disconnect(); };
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
  function middleName(stack, text, className, start) {
    var fit = stack.fit('name');
    return h('span', { className: cx('bae-m-middle-name', className), 'data-cut': 'middle', 'data-cut-start': start, 'data-key': 'name', style: fit ? { width: fit.width } : null },
      h(CutWords, { text: text, cut: fit && fit.cut }));
  }
