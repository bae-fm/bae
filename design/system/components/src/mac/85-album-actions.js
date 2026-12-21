  // ---- Album actions (macOS) ----
  function desktopAlbumActions(P) {
    // A modal's header: title, a second line space-line under it, its buttons on the right. The title is heading (title with `large`) and the second line detail, each a line of its token's height, as the app's MacModalHeader draws them.
    function ModalHeader(props) {
      return h('div', { className: 'bae-m-modalhead' }, h('div', { className: 'bae-m-modalhead-text' }, h('div', { className: props.large ? 'bae-m-modalhead-large' : 'bae-m-modalhead-title' }, props.title), props.subtitle ? h('div', { className: 'bae-muted bae-ellipsis bae-m-modalhead-sub' }, props.subtitle) : null), props.children);
    }
    // The lightbox's thumbnails, each source's under its name (`groups`, `selected`, `cover`, `album`, `unknown` and `loading` as the lightbox takes them), along the foot under the caption. Each thumbnail is a button named by its picture's name and is `size-thumbnail` tall in the picture's own shape; the shown one has the accent ring.
    function thumbnailStrip(model) {
      return h(GalleryStrip, { model: model, className: P.face, height: tokenPoints('size-thumbnail'), spinner: function () { return h(P.Spinner, { stage: true }); } });
    }
    function ThumbnailStrip(props) {
      return thumbnailStrip(galleryModel(props));
    }
    // Overlay the recognized words on the picture in a read-only field with transparent text.
    function lightboxText(text, box) {
      var edges = box.split(',').map(function (n) { return n + '%'; });
      return h('textarea', { className: 'bae-m-lb-text', disabled: true, defaultValue: text.split('|').join('\n'), style: { left: edges[0], top: edges[1], width: edges[2], height: edges[3] } });
    }
    // The lightbox: the picture on the backdrop in its own shape, as large as the stage holds, Close at the top, the Back and Forward buttons, then at its foot the shown picture's name over the strip of every picture grouped by source. A lone picture goes without arrows and strip. Clicking anywhere that is not the picture, a thumbnail, an arrow or Close closes the lightbox.
    // `groups`, `selected`, `cover`, `album`, `unknown` and `loading` are the strip's (the folder's lightbox is one group, Images). `text`: the words recognized in the shown picture, lines split by `|`, which the person selects by dragging across them; `textBox` is where they are, `left,top,width,height` in percent of the picture. `state`: loading or failed; `details`: the failure has causes behind it, such as core's error when the picture's tiles could not be read, so the failed notice has Details.
    function Lightbox(props) {
      var model = galleryModel({ groups: props.groups || GALLERY_SAMPLE, selected: props.selected, cover: props.cover, album: props.album || 'Low Tide Hours', seeds: props.seeds, unknown: props.unknown, loading: props.loading });
      var ratio = model.shown.ratio, alone = model.count < 2;
      // macOS draws the Close glyph at 1.1 points, thinner than its xmark symbol.
      var close = P.glyphs === 'gpui'
        ? h(Glyph, { set: P.glyphs, name: 'close', size: 'small' })
        : h('svg', { width: 14, height: 14, viewBox: '0 0 14 14', 'aria-hidden': true },
          h('path', { d: 'M2 2l10 10M12 2L2 12', stroke: 'currentColor', strokeWidth: 1.1, strokeLinecap: 'round', fill: 'none' }));
      var arrow = function (label, point) {
        return alone ? h('span') : h('button', { type: 'button', className: 'bae-plainbtn bae-m-lb-arrow', 'aria-label': label },
          h(Glyph, { set: P.glyphs, name: 'down', point: point, size: 'stageArrow' }));
      };
      var picture = props.state === 'failed'
        ? h(P.Notice, { layout: 'centered', quiet: true, stage: true, tone: 'danger', title: 'Could not load the image', secondary: props.details ? 'Details' : null, action: 'Retry' })
        : props.state === 'loading'
          ? h(P.Spinner, { stage: true, label: 'Loading the image…' })
          : h('div', { className: 'bae-m-lb-picture' },
            h('div', { className: 'bae-m-lb-fit', style: { aspectRatio: String(ratio), width: 'min(100cqw, calc(100cqh * ' + ratio + '))' } },
              h(Artwork, { title: model.shown.image, className: 'bae-gs-fill', radius: 0 }),
              props.text ? lightboxText(props.text, props.textBox) : null));
      return h('div', { className: 'bae-m-lightbox' },
        h('div', { className: 'bae-m-lb-top' }, h('button', { type: 'button', className: 'bae-plainbtn bae-m-lb-close', 'aria-label': 'Close' }, close)),
        h('div', { className: 'bae-m-lb-stage' }, arrow('Back', 'backward'), picture, arrow('Forward', 'forward')),
        h('div', { className: 'bae-m-lb-foot' },
          h('div', { className: 'bae-m-lb-cap' }, model.shown.name),
          alone ? null : thumbnailStrip(model)));
    }
    return { ModalHeader: ModalHeader, ThumbnailStrip: ThumbnailStrip, Lightbox: Lightbox };
  }
  desktopParts(MAC, desktopAlbumActions(MAC));
  var MacModalHeader = MAC.ModalHeader, MacThumbnailStrip = MAC.ThumbnailStrip, MacLightbox = MAC.Lightbox;
  // One picture in the cover gallery: the picture keeps its own shape at a fixed height (`ratio`, its width over its height, 1 unless given; a 2:1 booklet spread is twice as wide as tall), with no frame, over its name and an optional second line (`detail`, secondary text). The section names the source, so the name says only what the picture shows. `cover` puts the Cover chip after the name, on the tile of the saved cover. `image` stands for the picture (the board draws it as artwork seeded by it, the name unless given); `selected` rings the one the preview shows.
  // The tile is one button, named by the image's name; the shown one is the current one, which the Mac reads as selected.
  var COVER_TILE_HEIGHT = 112;
  function MacCoverTile(props) {
    var ratio = Number(props.ratio || 1), width = COVER_TILE_HEIGHT * ratio;
    return h('button', { type: 'button', className: 'bae-plainbtn bae-m-ctile', style: { width: width }, 'aria-label': props.name + (props.cover ? ', Cover' : ''), 'aria-current': props.selected ? 'true' : null },
      h('span', { className: cx('bae-m-ctile-img', props.selected && 'bae-m-ctile-sel'), style: { width: width, height: COVER_TILE_HEIGHT } }, h(Artwork, { title: props.image || props.name, className: 'bae-m-ctile-fill', radius: 'radius-artwork' })),
      h('span', { className: 'bae-m-ctile-title' }, h('span', { className: 'bae-ellipsis bae-m-ctile-name' }, props.name), props.cover ? h(StatusChip, null, 'Cover') : null),
      props.detail ? h('span', { className: 'bae-ellipsis bae-muted bae-m-detail' }, props.detail) : null);
  }
  // The cover gallery's preview: the picked image as large as a 300px-tall stage holds, in its own shape (`image`, seeded as a tile's; `ratio` as a tile's), a button named View in lightbox that opens it there, its name in the heading type, where it comes from (`source`) in secondary text, its place among the images (`position` of `count`) between the Previous image and Next image buttons, then Use as cover, off while the preview shows the saved cover (`saved`).
  function MacCoverPreview(props) {
    var ratio = Number(props.ratio || 1);
    return h('div', { className: 'bae-m-cpreview' },
      h('div', { className: 'bae-m-cpreview-stage' }, h('button', { type: 'button', className: 'bae-plainbtn bae-m-cpreview-pic', 'aria-label': 'View in lightbox', title: 'View in lightbox', style: { aspectRatio: String(ratio), width: 'min(100cqw, calc(100cqh * ' + ratio + '))' } }, h(Artwork, { title: props.image || props.name, className: 'bae-m-ctile-fill', radius: 'radius-artwork' }))),
      h('div', { className: 'bae-m-cpreview-cap' },
        h('div', { className: 'bae-strong', style: { fontSize: 'var(--type-heading-size)', lineHeight: 'var(--type-heading-line-height)' } }, props.name),
        h('div', { className: 'bae-muted bae-m-detail' }, props.source)),
      h('div', { style: { display: 'flex', gap: 'calc(var(--space-related) + var(--space-line))', alignItems: 'center' } }, h(Glyph, { set: 'mac', name: 'down', point: 'backward', size: 13, weight: 'regular', frame: [12, 16], button: 'Previous image' }), h('span', { className: 'bae-muted bae-num' }, (props.position || 1) + ' of ' + props.count), h(Glyph, { set: 'mac', name: 'down', point: 'forward', size: 13, weight: 'regular', frame: [12, 16], button: 'Next image' })),
      h(MacButton, { kind: 'primary', off: !!props.saved }, 'Use as cover'));
  }
  // The cover gallery: Change cover and Done over a list of sections, one per source in this order: Your files, Embedded (only when the release has embedded pictures), then one per catalog that offered pictures. Each heading is the heading type with the section's count after it in secondary text, and stays at the top of the list, on the sheet's face, while its pictures scroll under it. Beside the list, the preview with Use as cover.
  // `files`: the release files' names. `embedded`: each embedded picture as `Type/files`, the files that hold it ("Front/8"), none for a release with none. `catalogs`: each catalog and its pictures, `Catalog:Front,Back;Other catalog:Front` (a picture's name is what it shows). A name with "booklet" or "liner" is a 2:1 spread.
  // `cover`: the tile that carries the Cover chip, `Section:name` (the first release file unless given), or `orphan` for a saved cover that no listed picture matches, a tile of its own in a first section named Cover. `selected`: the tile the preview shows, as `cover` names one (the saved cover unless given). `album`: the saved cover's picture.
  // `remote`: `unlinked` (no linked release: its block stands where the catalog sections would be), `fetching`, or `failed` (the notice with Retry); each takes the catalog sections' place. `scrolled`: a section's name, to draw the list scrolled until that section's heading is stuck at the top, with the rule under it.
  function MacCoverGallery(props) {
    var album = props.album || 'Low Tide Hours';
    var files = list(props.files == null ? 'front.jpg,back.jpg,booklet.jpg,disc.jpg' : props.files);
    var embedded = list(props.embedded == null ? 'Front/8,Back/1' : props.embedded).map(function (e) { var p = e.split('/'); return { name: p[0], detail: p[1] + (p[1] === '1' ? ' file' : ' files') }; });
    var remote = props.remote;
    var catalogs = remote && props.catalogs == null ? [] : String(props.catalogs == null ? 'Cover Art Archive:Front,Back,Booklet,Booklet,Medium,Tray,Spine,Liner;Discogs:Front,Back,Booklet,Booklet,Booklet' : props.catalogs).split(';').map(function (c) { var p = c.split(':'); return { name: p[0].trim(), pictures: list(p[1]) }; }).filter(function (c) { return c.name; });
    var orphan = props.cover === 'orphan';
    var cover = orphan ? 'Cover:Picture' : props.cover || 'Your files:' + files[0];
    var sections = [];
    if (orphan) sections.push({ title: 'Cover', tiles: [{ name: 'Picture' }] });
    sections.push({ title: 'Your files', tiles: files.map(function (n) { return { name: n }; }) });
    if (embedded.length) sections.push({ title: 'Embedded', tiles: embedded });
    catalogs.forEach(function (c) { sections.push({ title: c.name, tiles: c.pictures.map(function (n) { return { name: n }; }) }); });
    var all = [];
    sections.forEach(function (sec) { sec.tiles.forEach(function (t) { t.section = sec.title; t.key = sec.title + ':' + t.name; t.isCover = t.key === cover; t.ratio = /booklet|liner/i.test(t.name) ? 2 : 1; t.image = t.isCover ? album : scanPicture(album, t.name); all.push(t); }); });
    var sel = all.filter(function (t) { return t.key === (props.selected || cover); })[0] || all[0];
    var heading = function (sec, stuck) { return h('div', { className: cx('bae-m-cgal-head', stuck && 'bae-m-cgal-stuck') }, sec.title, h('span', { className: 'bae-muted', style: { fontWeight: 'var(--type-body-weight)' } }, String(sec.tiles.length))); };
    var scroller = React.useRef(null);
    React.useLayoutEffect(function () {
      var el = scroller.current, target = props.scrolled && el && el.querySelector('[data-section="' + props.scrolled + '"]');
      if (target) el.scrollTop = target.offsetTop + COVER_TILE_HEIGHT / 2;
    });
    var block = function (title, body) { return h('div', { className: 'bae-m-cgal-sec' }, h('div', { className: 'bae-m-cgal-head' }, title), body); };
    var note = remote === 'unlinked' ? h('div', { style: { display: 'flex', flexDirection: 'column', alignItems: 'flex-start', gap: 'var(--space-related)' } }, h('div', { className: 'bae-strong', style: { fontSize: 'var(--type-heading-size)', lineHeight: 'var(--type-heading-line-height)' } }, 'No linked release'), h('div', { className: 'bae-muted', style: { textWrap: 'balance' } }, 'Link a Discogs or MusicBrainz release to browse its artwork.'), h(MacButton, null, 'Find release…'))
      : remote === 'fetching' ? h(MacSpinner, { label: 'Fetching pictures…' })
      : remote === 'failed' ? h(MacNotice, { tone: 'danger', title: 'Fetch failed', action: 'Retry' }) : null;
    return h('div', { className: 'bae-m-cgal' },
      h(MacModalHeader, { title: props.title || 'Change cover', large: true }, h(MacButton, null, 'Done')),
      h('div', { className: 'bae-m-cgal-body' },
        h('div', { className: 'bae-m-cgal-left' }, h('div', { className: 'bae-m-cgal-scroll', ref: scroller },
          sections.map(function (sec) {
            return h('div', { key: sec.title, className: 'bae-m-cgal-sec', 'data-section': sec.title },
              heading(sec, props.scrolled === sec.title),
              h('div', { className: 'bae-m-cgal-row' }, sec.tiles.map(function (t, i) { return h(MacCoverTile, { key: i, name: t.name, detail: t.detail, image: t.image, ratio: t.ratio, cover: t.isCover, selected: t === sel }); })));
          }),
          note ? h('div', { className: 'bae-m-cgal-sec bae-m-cgal-note' }, note) : null)),
        h('div', { className: 'bae-m-cgal-right' }, h(MacCoverPreview, { name: sel.name, image: sel.image, ratio: sel.ratio, source: sel.section === 'Cover' ? 'Library' : sel.section, position: all.indexOf(sel) + 1, count: all.length, saved: sel.isCover }))));
  }
  // A release's storage at rest (`state`: local, pinned or cloud): Local, Pinned or In cloud.
  function MacStorageState(props) {
    var s = props.state || 'cloud';
    return h('span', { className: 'bae-m-sband-rest' }, { local: 'Local', pinned: 'Pinned', cloud: 'In cloud' }[s]);
  }
  // The release's Storage sheet, as MacStorageBand draws it: one line, the release's state at rest (Local, Pinned, In cloud) and beside it at most one pill for a change on its way, `MacStorageChip` with `long`: Queued to upload or Uploading (`state`: waiting, uploading; the release is Local), Queued to pin or Pinning (`download`: queued, downloading), Queued to move to This Mac or Moving to This Mac… (`moveToThisDevice`: queued, moving); the moving ones fill with `progress`. A failed pin (Couldn’t pin) or move to This Mac is a danger notice under the line, with Details; an upload held by a missing original (`missing`, the file's name) is a warning notice naming it. What holds a whole queue back shows on the Storage Manager's footer, not here. Then why this Mac can't play it, and the storage actions: none while something moves; Cancel pinning in Pin's place while a pin is queued. Nothing says how many wait ahead or what holds the queue back.
  function MacStorageBand(props) {
    var s = props.state || 'cloud';
    var d = props.download, m = props.moveToThisDevice;
    var rest = s === 'uploading' || s === 'waiting' ? 'local' : s;
    var restLabel = h(MacStorageState, { state: rest });
    var pill = s === 'uploading' ? h(MacStorageChip, { state: 'uploading', progress: props.progress, long: true })
      : s === 'waiting' ? h(MacStorageChip, { state: 'uploadQueued', long: true })
      : d === 'queued' ? h(MacStorageChip, { state: 'queued', long: true })
      : d === 'downloading' ? h(MacStorageChip, { state: 'pinning', progress: props.progress, long: true })
      : m === 'queued' ? h(MacStorageChip, { state: 'moveToThisDeviceQueued', long: true })
      : m === 'moving' ? h(MacStorageChip, { state: 'detaching', progress: props.progress, long: true })
      : null;
    var missing = s === 'waiting' && props.missing ? h(MacNotice, { tone: 'warning', title: props.missing + ' is missing', subtitle: 'Restore it to finish uploading.' }) : null;
    var failed = d === 'failed' ? 'Could not pin' : m === 'failed' ? 'Could not move to This Mac' : null;
    var still = s === 'uploading' || s === 'waiting' || d === 'downloading' || m === 'queued' || m === 'moving';
    return h('div', { className: 'bae-m-sband' },
      h('div', { className: 'bae-m-sband-line' }, restLabel, pill),
      missing,
      failed ? h(MacNotice, { tone: 'danger', title: failed, secondary: 'Details' }) : null,
      props.why ? h('div', { className: 'bae-muted bae-m-detail' }, props.why) : null,
      still ? null : h('div', { style: { display: 'flex', gap: 'var(--space-related)', flexWrap: 'wrap' } }, list(props.actions || 'Pin,Move to This Mac…,Export…,Save as…').map(function (a) { return d === 'queued' && a === 'Pin' ? 'Cancel pinning' : a; }).map(function (a) { return h(MacButton, { key: a }, a); })));
  }
