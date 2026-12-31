  // ==== part: album ====
  // The gallery's pictures grouped by source, which the Mac lightbox and the Android and iOS galleries draw. `groups`: `Source:picture,picture;Other source:picture`, in the order the Change cover sheet lists its sections; a picture is its name (Front, front.jpg), and a name with "booklet" is a 2:1 spread. `selected`: the shown picture as `Source:name` (the first picture unless given). `cover`: the picture that is the release's cover, as `selected` names one; the board draws it as artwork seeded by `album`, and every other picture as artwork seeded by its source and name, unless `seeds` names each picture's seed in order (a board whose other lists draw the same files under their own seeds). `unknown`: sources whose picture list this device has not stored, each drawn as its name and a spinner, and the shown picture first when it is in one. `loading`: sources whose pictures are still downloading, each picture but the shown one a grey tile that pulses. `person`: the gallery is this person's pictures, whose groups are Kept, Wikimedia Commons and Discogs, and each picture's name its place in its group (`Kept:1,2;Wikimedia Commons:1`), drawn as the pictures screen draws that picture and named by where it is from.
  // The picture a scan or a catalog's image of `album` draws: the album's own back, disc or booklet when the set has it, and its cover when it does not.
  function scanPicture(album, name) {
    var kind = /booklet|liner/i.test(name) ? ' booklet' : /disc|medium/i.test(name) ? ' disc' : /back|tray|spine|inlay/i.test(name) ? ' back' : '';
    return Object.hasOwn(boardArtwork, album + kind) ? album + kind : album;
  }
  // Turns the picture `p`, whose name is its place in the group `source` (`Kept:1`), into the one the pictures screen draws of `person` at that place: the same variant, named by where it is from.
  function personPicture(p, source, person) {
    p.variant = pictureVariant(['Kept', 'Wikimedia Commons', 'Discogs'].indexOf(source), Number(p.name));
    p.name = source === 'Kept' ? 'Kept in your library' : 'From ' + source;
    p.image = person;
  }
  // The classes that draw `picture` as its variant: `on` for the element around its artwork, `art` for the artwork.
  function variantClasses(picture) {
    return { on: picture.variant && 'bae-picvar-' + picture.variant, art: cx('bae-gs-fill', 'bae-picturetile-art') };
  }
  function galleryModel(props) {
    var album = props.album || 'Low Tide Hours';
    var unknown = list(props.unknown), loading = list(props.loading);
    var groups = String(props.groups).split(';').map(function (g) {
      var at = g.indexOf(':'), name = g.slice(0, at).trim();
      return { name: name, unknown: unknown.indexOf(name) >= 0, loading: loading.indexOf(name) >= 0, pictures: list(g.slice(at + 1)).map(function (n) { return { name: n, ratio: /booklet|liner/i.test(n) ? 2 : 1 }; }) };
    }).filter(function (g) { return g.name; });
    var first = groups[0] && groups[0].pictures[0];
    groups.forEach(function (g) { g.pictures.forEach(function (p) { p.key = g.name + ':' + p.name; p.group = g; }); });
    if (props.person) groups.forEach(function (g) { g.pictures.forEach(function (p) { personPicture(p, g.name, props.person); }); });
    var all = [];
    groups.forEach(function (g) { g.pictures.forEach(function (p) { all.push(p); }); });
    var shown = all.filter(function (p) { return p.key === (props.selected || (first && first.key)); })[0] || all[0];
    var seeds = list(props.seeds);
    if (!props.person) all.forEach(function (p, i) { p.image = seeds[i] || (p.key === (props.cover || (first && first.key)) ? album : scanPicture(album, p.name)); });
    return { groups: groups, shown: shown, count: all.filter(function (p) { return !p.group.unknown || p === shown; }).length + groups.filter(function (g) { return g.unknown; }).length };
  }
  // The strip under the shown picture: each source's name in secondary text over its thumbnails, the sources `space-section` apart and the thumbnails `space-compact`, each thumbnail `height` tall in its picture's shape, the shown one with the accent ring. The strip scrolls so the shown thumbnail is at its centre. `platform` (android or ios) sets the label's type, the Mac's when absent. `spinner()` draws the platform's spinner.
  function GalleryStrip(props) {
    var model = props.model, height = props.height, scroller = React.useRef(null);
    React.useLayoutEffect(function () {
      var el = scroller.current, on = el && el.querySelector('[data-shown]');
      if (on) el.scrollLeft = on.offsetLeft + on.offsetWidth / 2 - el.clientWidth / 2;
    });
    return h('div', { className: cx('bae-gs', props.className, props.platform && 'bae-gs-' + props.platform), ref: scroller },
      h('div', { className: 'bae-gs-run' }, model.groups.map(function (g) {
        var pictures = g.unknown ? g.pictures.filter(function (p) { return p === model.shown; }) : g.pictures;
        return h('div', { key: g.name, className: 'bae-gs-group' },
          h('span', { className: 'bae-gs-label' }, g.name),
          h('div', { className: 'bae-gs-thumbs', style: { height: height } },
            pictures.map(function (p, i) {
              var on = p === model.shown;
              // A picture still downloading, or one that cannot be shown (`missing`), is a grey tile in the thumbnail's button, which the person can pick as any other. Its shape is unknown until it arrives, so the tile is square.
              var waiting = p.missing || (g.loading && !on), width = waiting ? height : height * p.ratio;
              return h('button', { key: i, type: 'button', 'aria-label': p.name, 'aria-current': on ? 'true' : null, 'data-shown': on ? 'true' : null, className: cx('bae-plainbtn bae-gs-thumb', on && 'bae-gs-on', waiting && 'bae-gs-sk', variantClasses(p).on), style: { width: width, height: height } }, waiting ? null : h(Artwork, { title: p.image, className: variantClasses(p).art, radius: 'radius-artwork' }));
            }),
            g.unknown ? h('span', { className: 'bae-gs-spin', style: { width: height, height: height } }, props.spinner()) : null));
      })));
  }
  // The pictures the lightboxes draw when a board names none: the Change cover sheet's sample release on the Mac, and on a phone, which downloads no catalog's pictures, its release files and embedded pictures.
  var PHONE_GALLERY_SAMPLE = 'Your files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back';
  var GALLERY_SAMPLE = 'Your files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;Cover Art Archive:Front,Back,Booklet,Booklet,Medium,Tray,Spine,Liner;Discogs:Front,Back,Booklet,Booklet,Booklet';
