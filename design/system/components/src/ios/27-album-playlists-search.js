  // ---- iOS: the album page's controls and lines, the gallery, and playlists ----
  // The album page's pin control for one release while a pin is under way or has failed, under the header. `state`: queued, Queued to pin with Cancel; downloading, the bar over Pinning and its bytes (`bytes`, `progress`) with Cancel pinning; waiting, the quiet notice Waiting to pin, with the file it waits for on the computer that keeps the library (`reason`) and Retry, over Cancel pinning; failed, the quiet notice Could not pin with Details and Retry, over a neutral Cancel. Pin and Unpin are items of the bar's More menu.
  function IosPinControl(props) {
    var s = props.state || 'queued';
    function line(words, button) { return h('div', { key: 'l', className: 'bae-i-pin-line' }, h('span', { className: 'bae-i-pin-words' }, words), h(IosButton, { kind: 'plain' }, button)); }
    var body =
      s === 'downloading' ? [h(IosProgress, { key: 'p', name: 'Pinning', value: Number(props.progress || 0.4) }), line('Pinning · ' + (props.bytes || '120 MB of 300 MB'), 'Cancel pinning')] :
      s === 'waiting' ? [h(IosNotice, { key: 'e', quiet: true, tone: 'warning', title: 'Waiting to pin', subtitle: props.reason, action: 'Retry' }), h('div', { key: 'c' }, h(IosButton, { kind: 'neutral' }, 'Cancel pinning'))] :
      s === 'failed' ? [h(IosNotice, { key: 'e', quiet: true, tone: 'danger', title: 'Could not pin', secondary: 'Details', action: 'Retry' }), h('div', { key: 'c' }, h(IosButton, { kind: 'neutral' }, 'Cancel'))] :
      line('Queued to pin', 'Cancel');
    return h('div', { className: 'bae-i-releasepin' }, body);
  }

  // The album page's upload line, under the header: the phase's words (`phase`), Queued to upload while the files wait; a missing original (`missing`) as a quiet warning notice that names it.
  function IosUploadLine(props) {
    return h('div', { className: 'bae-i-releasepin' }, h('span', { className: 'bae-i-pin-words' }, props.phase || 'Queued to upload'),
      props.missing ? h(IosNotice, { quiet: true, tone: 'warning', title: props.missing + ' is missing', subtitle: 'Restore it to finish uploading.' }) : null);
  }

  // The notice about data from Discogs, as `phoneDiscogsDataNotice` draws it.
  function IosDiscogsDataNotice(props) {
    return phoneDiscogsDataNotice('ios', props.stage);
  }

  // The release's details on the album page, under its last track, as `phoneReleaseDetails` draws them on iOS: the release lines (`release`), then the credits (`musicians`, `works`, `production`, `other`) under `IosListHeading`s, the musicians as `IosLibraryRow`s, then the release's links (`catalogs`), and last `IosDiscogsDataNotice` when the release has one (`discogsNotice`). Every block is 16 points in from the screen's edges, so the lines, headings and pictures start where the track numbers start, and the tracks of a credit end where the track lengths end.
  function IosReleaseDetails(props) {
    return phoneReleaseDetails({ platform: 'ios', Heading: IosListHeading, Row: IosLibraryRow }, props);
  }

  // A track's credits, the sheet its menu's Credits item opens (an `IosSheet`, with Done): the track's title in the sheet's bar, its number under it (`position`), then the work the track performs with its composers (`works`), then the Musicians and Production credits that cover it. It has no Other section and no tracks column.
  function IosTrackCredits(props) {
    return h(IosSheet, { title: props.title, done: true },
      h('div', { className: 'bae-i-trackcred' }, h('div', { className: 'bae-i-trackcred-number' }, 'Track ' + props.position), h(CreditSections, Object.assign({}, props, { platform: 'ios' }))));
  }
  IosTrackCredits.iosOverlay = true;

  // The strip of every picture of the release, grouped by source, under the caption (`groups`, `selected`, `cover` and `album` as IosLightbox takes them). Each thumbnail is a button, 44 points tall in its picture's own shape.
  function IosThumbnailStrip(props) {
    return h(GalleryStrip, { platform: 'ios', model: galleryModel(props), height: 44 });
  }
  // A release's pictures, full screen on the backdrop: Close at the top end, the shown picture in its own shape fitted to the width (`album` is the release whose art the cover stands in for), and at the foot its name over the strip of every picture grouped by source. The person swipes between pictures or taps a thumbnail; tapping anywhere that is not the picture, a thumbnail or Close closes the gallery, and so does swiping down. A lone picture goes without the strip.
  // `statusBar` draws the phone's status bar for a board of the whole screen, and lays Close and the picture out under it and over the home indicator.
  // `groups` (`Source:picture,picture;Other source:picture`), `selected` (`Source:name`), `cover` are the strip's: a phone shows only the release's own files and embedded pictures, never a catalog's. `state`: loading, a ring over Loading the image… in the picture's place, which fills as far as `share` (0 to 1) of the picture's file has come, or turns without one; failed, the centred notice Could not load image with Retry, which `details` gives Details for core's error behind it and `final` takes Retry from, for a picture file the phone cannot decode or a bug.
  // `person`, `unknown`, `message`, `detail` and the state waiting are the desktop lightbox's, for a person's pictures.
  function IosLightbox(props) {
    var empty = props.state === 'waiting' || !!props.message;
    var model = galleryModel({ groups: empty ? '' : props.groups || PHONE_GALLERY_SAMPLE, selected: props.selected, cover: props.cover, album: props.album || 'Low Tide Hours', seeds: props.seeds, unknown: props.unknown, person: props.person });
    var shown = model.shown, width = Number(props.width || 402);
    var body = props.message ? h(IosNotice, { layout: 'centered', quiet: true, stage: true, title: props.message, subtitle: props.detail, action: 'Done' })
      : props.state === 'waiting' ? h(IosSpinner, { stage: true })
      : props.state === 'loading' ? h('div', { className: 'bae-i-lightbox-wait' }, h(IosProgressRing, { value: props.share, turns: props.share == null, stage: true }), h('span', { className: 'bae-i-lightbox-secondary' }, 'Loading the image…'))
      : props.state === 'failed' ? h(IosNotice, { layout: 'centered', quiet: true, stage: true, tone: 'danger', title: 'Could not load image', secondary: props.details ? 'Details' : null, action: props.final ? null : 'Retry' })
      : h('div', { className: variantClasses(shown).on, style: { width: width, height: width / shown.ratio } }, h(Artwork, { title: shown.image, label: shown.name, className: variantClasses(shown).art, radius: 0 }));
    return h('div', { className: cx('bae-i-screen bae-i-lightbox', props.statusBar && 'bae-i-lightbox-under-bar'), role: 'dialog', 'aria-label': empty ? null : shown.name, style: { width: width, height: Number(props.height || 874) } },
      props.statusBar ? iosStatusBar() : null,
      h('button', { type: 'button', className: 'bae-i-lightbox-close', 'aria-label': 'Close' }, iosGlyph('close', 'icon-medium')),
      props.statusBar ? h('div', { className: 'bae-i-lightbox-stage' }, body) : body,
      empty ? null : h('div', { className: 'bae-i-lightbox-foot' }, h('div', { className: 'bae-i-lightbox-caption' }, shown.name, props.discogs ? phoneDiscogsDataNotice('ios', true, props.discogs === 'kept') : null), model.count < 2 ? null : h(GalleryStrip, { platform: 'ios', model: model, height: 44, spinner: function () { return h(IosSpinner, { stage: true }); } })));
  }

  // A playlist page's head, stacked and centred as the album page's: the 240-point picture (`covers`), the name, the owner on a line of their own (`owner`), the facts line (`count` and `length`), and Play across the page. `sharing`: on the person's own playlist, who sees it, as a lock (Only me) or people (Everyone) glyph at the facts line's end; a playlist someone else shared shows nothing about sharing. The playlist's options are in the bar's More menu.
  function IosPlaylistHeader(props) {
    var everyone = props.sharing === 'Everyone';
    var shared = props.sharing ? h('span', { className: 'bae-i-plhead-sharing', role: 'img', 'aria-label': props.sharing },
      iosGlyph(everyone ? 'people' : 'lock', 'icon-small', { frame: everyone ? [18.67, 12.67] : [9.33, 13] })) : null;
    return h('div', { className: 'bae-i-plhead' },
      h('div', { className: 'bae-i-plhead-picture' }, h(PlaylistPicture, { covers: props.covers, size: 240, radius: 'radius-cover' })),
      h('div', { className: 'bae-i-plhead-name' }, props.name),
      h('div', { className: 'bae-i-plhead-owner' }, h(Avatar, { name: props.owner, size: 16 }), h('span', null, props.owner)),
      h('div', { className: 'bae-i-plhead-fact' }, h('span', { className: 'bae-i-plhead-fact-words' }, [props.count, props.length].join(' · ')), shared),
      h('div', { className: 'bae-i-plhead-actions' }, h(IosButton, { large: true }, 'Play')));
  }

