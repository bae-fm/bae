  // ---- iOS: the album page's controls and lines, the gallery, and playlists ----
  // The choice of which of an album's releases its page shows, under the header: a segmented control across the page of the releases (`releases`, comma separated), the one shown (`selected`) raised.
  function IosReleasePicker(props) {
    return h('div', { className: 'bae-i-relpick' }, h(IosSegmentedControl, { options: props.releases, selected: props.selected, label: 'Release', wide: true }));
  }

  // The album page's pin control for one release while a pin is under way or has failed, under the header. `state`: queued, Queued to pin with Cancel; downloading, the bar over Pinning and its bytes (`bytes`, `progress`) with Cancel pinning; failed, the quiet notice Could not pin with Details and Retry, over Cancel. Pin and Unpin are items of the bar's More menu.
  function IosPinControl(props) {
    var s = props.state || 'queued';
    function line(words, button) { return h('div', { key: 'l', className: 'bae-i-pin-line' }, h('span', { className: 'bae-i-pin-words' }, words), h(IosButton, { kind: 'plain' }, button)); }
    var body =
      s === 'downloading' ? [h(IosProgress, { key: 'p', name: 'Pinning', value: Number(props.progress || 0.4) }), line('Pinning · ' + (props.bytes || '120 MB of 300 MB'), 'Cancel pinning')] :
      s === 'failed' ? [h(IosNotice, { key: 'e', quiet: true, tone: 'danger', title: 'Could not pin', secondary: 'Details', action: 'Retry' }), h('div', { key: 'c' }, h(IosButton, { kind: 'plain' }, 'Cancel'))] :
      line('Queued to pin', 'Cancel');
    return h('div', { className: 'bae-i-pin' }, body);
  }

  // The album page's upload line, under the header: the phase's words (`phase`), Queued to upload while the files wait; a missing original (`missing`) as a quiet warning notice that names it.
  function IosUploadLine(props) {
    return h('div', { className: 'bae-i-pin' }, h('span', { className: 'bae-i-pin-words' }, props.phase || 'Queued to upload'),
      props.missing ? h(IosNotice, { quiet: true, tone: 'warning', title: props.missing + ' is missing', subtitle: 'Restore it to finish uploading.' }) : null);
  }

  // The release's details on the Details page, a page under the back bar (an `IosDetailScreen`): the album's title with its artist under it, then the release's facts (`release`), catalogs (`catalogs`) and files (`files`), then the credits (`musicians`, `works`, `production`, `other`), one section under another, each as `ReleaseFacts` and `CreditSections` take it. `hover` draws one link underlined, as it is under the pointer. A section with nothing in it is left out.
  function IosReleaseDetails(props) {
    var shared = Object.assign({}, props, { platform: 'ios' });
    return h('div', { className: 'bae-i-reldet' },
      h('h1', { className: 'bae-i-reldet-title' }, props.title), props.artist ? h('div', { className: 'bae-i-reldet-artist' }, props.artist) : null,
      h(ReleaseFacts, shared), h(CreditSections, shared));
  }

  // A track's credits, the sheet its menu's Credits item opens (an `IosSheet`, with Done): the track's title in the sheet's bar, its number under it (`position`), then the work the track performs with its composers (`works`), then the Musicians and Production credits that cover it. It has no Other section and no tracks column.
  function IosTrackCredits(props) {
    return h(IosSheet, { title: props.title, done: true, height: props.height },
      h('div', { className: 'bae-i-trackcred' }, h('div', { className: 'bae-i-trackcred-number' }, 'Track ' + props.position), h(CreditSections, Object.assign({}, props, { platform: 'ios', track: true }))));
  }
  IosTrackCredits.iosOverlay = true;

  // The strip of every picture of the release, grouped by source, under the caption (`groups`, `selected`, `cover`, `album`, `unknown` and `loading` as IosLightbox takes them). Each thumbnail is a button, 44 points tall in its picture's own shape.
  function IosGalleryStrip(props) {
    return h(GalleryStrip, { platform: 'ios', model: galleryModel(props), height: 44, spinner: function () { return h(IosSpinner); } });
  }
  // A release's pictures, full screen on the backdrop: Close at the top end, the shown picture in its own shape fitted to the width (`album` is the release whose art the cover stands in for), and at the foot its name over the strip of every picture grouped by source. The person swipes between pictures or taps a thumbnail; tapping anywhere that is not the picture, a thumbnail or Close closes the gallery, and so does swiping down. A lone picture goes without the strip.
  // `groups` (`Source:picture,picture;Other source:picture`), `selected` (`Source:name`), `cover`, `unknown` (sources with no stored list) and `loading` are the strip's. `state`: loading, a spinner over Loading the image… in the picture's place; failed, the centred notice Could not load image with Retry, which `details` gives Details for core's error behind it and `final` takes Retry from, for a picture file the phone cannot decode or a bug.
  function IosLightbox(props) {
    var model = galleryModel({ groups: props.groups || GALLERY_SAMPLE, selected: props.selected, cover: props.cover, album: props.album || 'Low Tide Hours', seeds: props.seeds, unknown: props.unknown, loading: props.loading });
    var shown = model.shown, width = Number(props.width || 402);
    var body = props.state === 'loading' ? h('div', { className: 'bae-i-lightbox-wait' }, h(IosSpinner), h('span', { className: 'bae-i-lightbox-secondary' }, 'Loading the image…'))
      : props.state === 'failed' ? h(IosNotice, { layout: 'centered', quiet: true, stage: true, tone: 'danger', title: 'Could not load image', secondary: props.details ? 'Details' : null, action: props.final ? null : 'Retry' })
      : h('div', { style: { width: width, height: width / shown.ratio } }, h(Artwork, { title: shown.image, label: shown.name, className: 'bae-gs-fill', radius: 0 }));
    return h('div', { className: 'bae-i-screen bae-i-lightbox', role: 'dialog', 'aria-label': shown.name, style: { width: width, height: Number(props.height || 874) } },
      h('button', { type: 'button', className: 'bae-i-lightbox-close', 'aria-label': 'Close' }, iosGlyph('close', 'icon-medium')),
      body,
      h('div', { className: 'bae-i-lightbox-foot' }, h('div', { className: 'bae-i-lightbox-caption' }, shown.name), model.count < 2 ? null : h(GalleryStrip, { platform: 'ios', model: model, height: 44, spinner: function () { return h(IosSpinner); } })));
  }

  // A playlist page's head, laid out as the album page's: its 150-point picture (`covers`) beside a column of its name, the owner on a line of their own (`owner`), the facts line (`count` and `length`), and Play at the column's foot. `sharing`: on the person's own playlist, who sees it, as a lock (Only me) or people (Everyone) glyph at the facts line's end; a playlist someone else shared shows nothing about sharing. The playlist's options are in the bar's More menu.
  function IosPlaylistHeader(props) {
    var shared = props.sharing ? h('span', { className: 'bae-i-plhead-sharing', role: 'img', 'aria-label': props.sharing }, iosGlyph(props.sharing === 'Everyone' ? 'people' : 'lock', 'icon-small')) : null;
    return h('div', { className: 'bae-i-albumhead' },
      h(PlaylistPicture, { covers: props.covers, size: 150, radius: 'radius-cover' }),
      h('div', { className: 'bae-i-albumhead-text' },
        h('div', { className: 'bae-i-albumhead-title' }, props.name),
        h('div', { className: 'bae-i-plhead-owner' }, h(Avatar, { name: props.owner, size: 16 }), h('span', null, props.owner)),
        h('div', { className: 'bae-i-albumhead-fact' }, [props.count, props.length].join(' · '), shared),
        h('div', { className: 'bae-i-albumhead-actions' }, h(IosButton, null, 'Play'))));
  }

