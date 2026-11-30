  // ---- Android pieces: the album, artist and playlist pages, the gallery, the side pause, and the lines they share ----

  // An album's credits at the foot of its page: the Credits eyebrow, then one line per credit, its role in secondary text at the start and its names at the end. `credits`: "Role:Names", comma separated.
  function AndroidAlbumCredits(props) {
    return h('div', { className: 'bae-a-credits' }, h('div', { className: 'bae-a-credits-head' }, h(AndroidEyebrow, null, 'Credits')),
      list(props.credits).map(function (c, i) { var at = c.indexOf(':'); return h('div', { key: i, className: 'bae-a-credit' }, h('span', { className: 'bae-muted' }, c.slice(0, at)), h('span', { className: 'bae-a-credit-names' }, c.slice(at + 1))); }));
  }

  // The release's audio as bae read it from its files (`children`, such as FLAC · 44.1 kHz · 16-bit · Stereo), one line in tertiary text at the foot of the album page, after its credits (decision #1232).
  function AndroidAlbumAudio(props) {
    return h('div', { className: 'bae-a-albumaudio' }, props.children);
  }

  // The other names an artist's tracks credit them by, under the artist's row: the Also credited as eyebrow over the names (`names`, comma separated), joined by middle dots in secondary text.
  function AndroidArtistOtherNames(props) {
    return h('div', { className: 'bae-a-othernames' }, h('div', { className: 'bae-a-othernames-head' }, h(AndroidEyebrow, null, 'Also credited as')),
      h('div', { className: 'bae-a-othernames-list' }, list(props.names).join(' · ')));
  }

  // A playlist page's head: its picture (`covers`), its name over the owner, track count and sharing (`facts`), and Play under them. The playlist's options are the ⋮ of the screen's top bar.
  function AndroidPlaylistHeader(props) {
    return h('div', { className: 'bae-a-plhead' },
      h('div', { className: 'bae-a-plhead-top' }, h(PlaylistPicture, { covers: props.covers, size: 96, radius: 'radius-cover' }),
        h('div', null, h('div', { className: 'bae-a-plhead-name' }, props.name), h('div', { className: 'bae-a-fine bae-muted' }, props.facts),
          h('div', { className: 'bae-a-plhead-actions' }, h(AndroidButton, null, 'Play')))));
  }

  // The Pinning screen's choice of how many releases pin at once: Pins at once over one button per number up to `limit` (6 unless given), `selected` checked.
  function AndroidPinsAtOnce(props) {
    var n = Number(props.limit || 6), options = [];
    for (var i = 1; i <= n; i++) options.push(i);
    return h('div', { className: 'bae-a-pinsum' }, 'Pins at once', h(AndroidSegmentedControl, { options: options.join(','), selected: props.selected || '3' }));
  }

  // The choice of which of an album's releases its page shows, under the header: one chip per release (`releases`, comma separated), the one shown (`selected`) on the accent's tint, the others outlined.
  function AndroidReleasePicker(props) {
    return h('div', { className: 'bae-a-relpick', role: 'radiogroup', 'aria-label': 'Release' }, list(props.releases).map(function (r) {
      var on = r === props.selected;
      return h('span', { key: r, role: 'radio', 'aria-checked': on, className: cx('bae-a-relchip', on && 'bae-a-relchip-on') }, r);
    }));
  }

  // The release's Files on the album page: the files no track plays from (`files`: "name|kind" entries separated by semicolons), under the Files eyebrow, each a hairline over its name at the start and its kind at the end.
  function AndroidReleaseFiles(props) {
    var files = String(props.files || '').split(';').map(function (f) { return f.split('|').map(function (x) { return x.trim(); }); }).filter(function (f) { return f[0]; });
    return h('div', { className: 'bae-a-relfiles' },
      h('div', { className: 'bae-a-relfiles-head' }, h(AndroidEyebrow, null, 'Files')),
      files.map(function (f, i) {
        return h(React.Fragment, { key: i }, h(AndroidDivider), h('div', { className: 'bae-a-relfiles-row' }, h('span', { className: 'bae-a-relfiles-name' }, f[0]), h('span', { className: 'bae-muted bae-a-relfiles-kind' }, f[1])));
      }));
  }

  // The camera screen that scans a restore code or an invite: the camera's picture fills the screen (drawn black), and at its foot the `instructions` on a scrim, when given, over Cancel.
  function AndroidQRScanner(props) {
    return h('div', { className: 'bae-a-screen bae-a-qrscan', style: { width: Number(props.width || 412), height: Number(props.height || 916) } },
      h('div', { className: 'bae-a-qrscan-foot' },
        props.instructions ? h('div', { className: 'bae-a-qrscan-words' }, props.instructions) : null,
        h('div', { className: 'bae-a-qrscan-cancel' }, h(AndroidButton, null, 'Cancel'))));
  }

  // The gallery's caption, centred on the backdrop: the shown picture's name (`label`) on one line. The strip under it names the picture's source.
  function AndroidGalleryCaption(props) {
    return h('div', { className: 'bae-a-gallery-caption' }, props.label);
  }
  // The strip of every picture of the release, grouped by source, under the caption (`groups`, `selected`, `cover`, `album`, `unknown` and `loading` as AndroidLightbox takes them). Each thumbnail is a button, 44px tall in its picture's own shape.
  function AndroidGalleryStrip(props) {
    return h(GalleryStrip, { platform: 'android', model: galleryModel(props), height: 44, spinner: function () { return h(AndroidSpinner, { onfill: true }); } });
  }

  // A release's pictures, full screen on the backdrop, as GalleryDialog draws them: close at the top end, the shown picture in its own shape fitted to the width (`album` is the release whose art the cover stands in for), and at the foot its name over the strip of every picture grouped by source. The person swipes between pictures or taps a thumbnail; tapping anywhere that is not the picture, a thumbnail or Close closes the gallery, and so does swiping down. A lone picture goes without the strip.
  // `groups` (`Source:picture,picture;Other source:picture`), `selected` (`Source:name`), `cover`, `unknown` (sources with no stored list) and `loading` are the strip's. `state`: `loading`, a spinner over Loading the image… in the picture's place; `failed`, the centred notice Could not load image with Retry, which `details` gives Details for core's error behind it, such as a zoom whose tiles core could not read, and `final` takes Retry from, for a picture file the phone cannot decode or a bug.
  function AndroidLightbox(props) {
    var model = galleryModel({ groups: props.groups || GALLERY_SAMPLE, selected: props.selected, cover: props.cover, album: props.album || 'Low Tide Hours', seeds: props.seeds, unknown: props.unknown, loading: props.loading });
    var shown = model.shown;
    return h('div', { className: 'bae-a-screen bae-a-lightbox', role: 'dialog', 'aria-label': shown.name },
      h('span', { className: 'bae-a-lightbox-close' }, h(AndroidIconButton, { icon: 'close', label: 'Close', tone: 'onfill' })),
      props.state === 'loading' ? h('div', { className: 'bae-a-lightbox-wait' }, h(AndroidSpinner, { onfill: true }), h('span', { className: 'bae-a-lightbox-secondary' }, 'Loading the image…'))
        : props.state === 'failed' ? h(AndroidNotice, { layout: 'centered', quiet: true, stage: true, tone: 'danger', title: 'Could not load image', secondary: props.details ? 'Details' : null, action: props.final ? null : 'Retry' })
        : h('div', { style: { width: 412, height: 412 / shown.ratio } }, h(Artwork, { title: shown.image, label: shown.name, className: 'bae-gs-fill', radius: 0 })),
      h('div', { className: 'bae-a-lightbox-foot' }, h(AndroidGalleryCaption, { label: shown.name }), model.count < 2 ? null : h(GalleryStrip, { platform: 'android', model: model, height: 44, spinner: function () { return h(AndroidSpinner, { onfill: true }); } })));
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

  // Every catalog that describes a release, as a wrapped row of chips that each open the catalog's page, in the order core lists them (`records`: catalog names, comma separated).
  function AndroidRecordLinks(props) {
    // Each chip is a button that opens the catalog's page.
    return h('div', { className: 'bae-a-reclinks' }, list(props.records).map(function (r) { return h('button', { key: r, type: 'button', className: 'bae-plainbtn bae-a-reclink' }, h(StatusChip, { android: true }, r + ' ↗')); }));
  }
