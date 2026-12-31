  // ---- Android pieces: the album, artist and playlist pages, the gallery, the side pause, and the lines they share ----

  // The notice about data from Discogs, as `phoneDiscogsDataNotice` draws it.
  function AndroidDiscogsDataNotice(props) {
    return phoneDiscogsDataNotice('android', props.stage);
  }

  // The release's details on the album page, under its last track, as `phoneReleaseDetails` draws them on Android: the release lines (`release`), then the credits (`musicians`, `works`, `production`, `other`) under `AndroidSearchSection`s, the musicians as `AndroidLibraryRow`s, then the release's links (`catalogs`), and last `AndroidDiscogsDataNotice` when the release has one (`discogsNotice`). The block spans the screen, every row 16dp in from its edges, so the lines, headings and pictures start where the page's track numbers start, and the tracks of a credit end where the track lengths end.
  function AndroidReleaseDetails(props) {
    return phoneReleaseDetails({ platform: 'android', Heading: AndroidSearchSection, Row: AndroidLibraryRow }, props);
  }

  // A track's credits, the sheet its menu's Credits item opens (an `AndroidSheet` is its host): the track's title with its number under it (`position`), then the work the track performs with its composers (`works`), then the Musicians and Production credits that cover it. It has no Other section and no tracks column.
  function AndroidTrackCredits(props) {
    return h(AndroidSheet, { title: props.title, note: 'Track ' + props.position, top: props.top },
      h('div', { className: 'bae-a-trackcred' }, h(CreditSections, Object.assign({}, props, { platform: 'android' }))));
  }

  // A playlist page's head, stacked and centred as the album page's: the 240dp picture (`covers`), the name, the owner (`owner`) on a line of their own, the facts (`facts`: track count and who sees it) under it, and Play across the page. The playlist's options are the ⋮ of the screen's top bar.
  function AndroidPlaylistHeader(props) {
    return h('div', { className: 'bae-a-plhead' },
      h('div', { className: 'bae-a-plhead-picture' }, h(PlaylistPicture, { covers: props.covers, size: 240, radius: 'radius-cover' })),
      h('div', { className: 'bae-a-plhead-name' }, props.name),
      h('div', { className: 'bae-a-plhead-owner' }, props.owner),
      h('div', { className: 'bae-a-fine bae-muted' }, props.facts),
      h('div', { className: 'bae-a-plhead-actions' }, h(AndroidButton, null, 'Play')));
  }

  // The Pinning screen's choice of how many releases pin at once: Pins at once over one button per number up to `limit` (6 unless given), `selected` checked.
  function AndroidPinsAtOnce(props) {
    var n = Number(props.limit || 6), options = [];
    for (var i = 1; i <= n; i++) options.push(i);
    return h('div', { className: 'bae-a-pinsum' }, 'Pins at once', h(AndroidSegmentedControl, { options: options.join(','), selected: props.selected || '3' }));
  }

  // The camera screen that scans a restore code or an invite: the camera's picture fills the screen (drawn black), and at its foot the `instructions` on a scrim, when given, over Cancel.
  function AndroidQRScanner(props) {
    return h('div', { className: 'bae-a-screen bae-a-qrscan', style: { width: Number(props.width || 412), height: Number(props.height || 916) } },
      h('div', { className: 'bae-a-qrscan-foot' },
        props.instructions ? h('div', { className: 'bae-a-qrscan-words' }, props.instructions) : null,
        h('div', { className: 'bae-a-qrscan-cancel' }, h(AndroidButton, null, 'Cancel'))));
  }

  // The gallery's caption, centred on the backdrop: the shown picture's name (`label`) on one line. The strip under it names the picture's source.
  function AndroidLightboxCaption(props) {
    return h('div', { className: 'bae-a-gallery-caption' }, props.label, props.discogs ? phoneDiscogsDataNotice('android', true, props.discogs === 'kept') : null);
  }
  // The strip of every picture of the release, grouped by source, under the caption (`groups`, `selected`, `cover` and `album` as AndroidLightbox takes them). Each thumbnail is a button, 44px tall in its picture's own shape.
  function AndroidThumbnailStrip(props) {
    return h(GalleryStrip, { platform: 'android', model: galleryModel(props), height: 44 });
  }

  // A release's pictures, full screen on the backdrop, as GalleryDialog draws them: close at the top end, the shown picture in its own shape fitted to the width (`album` is the release whose art the cover stands in for), and at the foot its name over the strip of every picture grouped by source. The person swipes between pictures or taps a thumbnail; tapping anywhere that is not the picture, a thumbnail or Close closes the gallery, and so does swiping down. A lone picture goes without the strip.
  // `groups` (`Source:picture,picture;Other source:picture`), `selected` (`Source:name`), `cover` are the strip's: a phone shows only the release's own files and embedded pictures, never a catalog's. `state`: `loading`, a spinner over Loading the image… in the picture's place; `failed`, the centred notice Could not load image with Retry, which `details` gives Details for core's error behind it, such as a zoom whose tiles core could not read, and `final` takes Retry from, for a picture file the phone cannot decode or a bug.
  // `person`, `unknown`, `message`, `detail` and the state waiting are the desktop lightbox's, for a person's pictures.
  function AndroidLightbox(props) {
    var close = h('span', { className: 'bae-a-lightbox-close' }, h(AndroidIconButton, { icon: 'close', label: 'Close', tone: 'onfill' }));
    if (props.state === 'waiting' || props.message) {
      return h('div', { className: 'bae-a-screen bae-a-lightbox', role: 'dialog' }, close,
        props.message ? h(AndroidNotice, { layout: 'centered', quiet: true, stage: true, title: props.message, subtitle: props.detail, action: 'Done' }) : h(AndroidSpinner, { onfill: true }));
    }
    var model = galleryModel({ groups: props.groups || PHONE_GALLERY_SAMPLE, selected: props.selected, cover: props.cover, album: props.album || 'Low Tide Hours', seeds: props.seeds, unknown: props.unknown, person: props.person });
    var shown = model.shown;
    // A picture that is not loaded or could not be loaded has no thumbnail either: both read its file.
    if (props.state) shown.missing = true;
    return h('div', { className: 'bae-a-screen bae-a-lightbox', role: 'dialog', 'aria-label': shown.name },
      close,
      props.state === 'loading' ? h('div', { className: 'bae-a-lightbox-wait' }, h(AndroidProgressRing, { value: props.share, turns: props.share == null, stage: true, size: 24 }), h('span', { className: 'bae-a-lightbox-secondary' }, 'Loading the image…'))
        : props.state === 'failed' ? h(AndroidNotice, { layout: 'centered', quiet: true, stage: true, tone: 'danger', title: 'Could not load image', secondary: props.details ? 'Details' : null, action: props.final ? null : 'Retry' })
        : h('div', { className: variantClasses(shown).on, style: { width: 412, height: 412 / shown.ratio } }, h(Artwork, { title: shown.image, label: shown.name, className: variantClasses(shown).art, radius: 0 })),
      h('div', { className: 'bae-a-lightbox-foot' }, h(AndroidLightboxCaption, { label: shown.name, discogs: props.discogs }), model.count < 2 ? null : h(GalleryStrip, { platform: 'android', model: model, height: 44, spinner: function () { return h(AndroidSpinner, { onfill: true, size: 20 }); } })));
  }

  // The dialog when playback pauses at the end of a side or disc, as MacSidePause: `kind` side or disc, `label` its name; `countdown`, the seconds until the next one starts; `unchecked` draws the box cleared, with where to turn the pause back on.
  function AndroidSidePause(props) {
    var disc = props.kind === 'disc';
    return h(AndroidDialog, { title: (disc ? 'Disc ' : 'Side ') + (props.label || (disc ? '1' : 'A')) + ' ended', width: 340 },
      h('div', { className: 'bae-a-sidepause' }, 'Playback is paused. Press Play to continue.',
        props.countdown ? h('div', { className: 'bae-a-sidepause-count' }, 'The next ' + (disc ? 'disc' : 'side') + ' starts in ' + props.countdown + ' seconds.') : null,
        h(AndroidCheckbox, { label: disc ? 'Pause between discs' : 'Pause between sides', on: !props.unchecked }),
        props.unchecked ? h('div', null, 'You can turn this back on in Settings › Playback.') : null),
      h(AndroidDialogActions, null, h(AndroidButton, { kind: 'text', neutral: true }, 'Close'), h(AndroidButton, null, 'Play')));
  }

  // A line saying what failed, in body text in the danger colour.
  function AndroidErrorLine(props) {
    return h('div', { className: 'bae-a-errline' }, props.children);
  }

  // The row piece that holds a glyph (`lead`) level with the first line of its text, as MacItem: the lead centred in a box one body line tall, which it may overhang, then the content, then `trail`.
  function AndroidItem(props) {
    var trail = kids(props.trail);
    return h('div', { className: 'bae-a-item' }, h('span', { className: 'bae-a-item-lead' }, props.lead), h('div', { className: 'bae-a-item-body' }, props.children), trail.length ? h('span', { className: 'bae-a-item-trail' }, trail) : null);
  }
