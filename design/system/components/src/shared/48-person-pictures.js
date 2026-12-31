  // The sources the pictures screen lists, from `sources`.
  function pictureSourceList(props) {
    return String(props.sources || 'Wikimedia Commons:3,Discogs:4').split(',').map(function (s) { var q = s.split(':'); return { name: q[0], count: Number(q[1]) }; });
  }

  // The `PictureTile` variant of the picture at `place` (from 1) of the pictures screen's section `section` (0 the kept pictures, then each source), which the screen's tile and the picture opened from it both show. The first kept picture is unfiltered.
  function pictureVariant(section, place) {
    var VARIANTS = [null, '2', '9', '4', '5', '6', '7', '3', '8'];
    var variant = VARIANTS[(section * 3 + place - 1) % VARIANTS.length];
    return section === 0 && place === 1 ? null : (variant || '2');
  }

  // A phone's `props`. A phone has no choice of server, so its pictures screen lists Wikimedia Commons alone unless `sources` says otherwise.
  function phonePictureProps(props) { return Object.assign({}, props, { sources: props.sources || 'Wikimedia Commons:3', selected: props.selected || 'Wikimedia Commons:1' }); }

  // The pictures of a phone's pictures screen: a section of three pictures to a row for the kept pictures and one for each linked source (`sources`, `Wikimedia Commons:3`), which bae fetches as the screen opens and never stores; `kept`, `main`, `copied`, `added`, `remote` as `MacPictureSections`'s. A tap opens a picture (`PersonPictureViewer`). Where the platform's tiles are buttons with names (`named`, on iOS), each tile is a button named as the app names it: Kept in your library, Kept for a source's picture the library keeps, else From <source>, not kept.
  function pictureSectionsPhone(p, given, Tile) {
    var props = phonePictureProps(given);
    var title = props.title || 'Juno Vale';
    var kept = Number(props.kept || 2), main = Number(props.main || 1);
    var sources = pictureSourceList(props);
    var copied = props.copied ? String(props.copied).split(':') : null;
    var sections = [{ name: 'Kept', n: kept }].concat(!props.remote ? sources.map(function (s) { return { name: s.name, n: s.count }; }) : []);
    var names = sources.map(function (s) { return s.name; });
    return h('div', { className: cx('bae-pp-pics', 'bae-pp-' + p.platform) },
      sections.map(function (s, si) {
        var tiles = [];
        for (var i = 1; i <= s.n; i++) {
          var isKept = s.name === 'Kept';
          tiles.push(h(Tile, { key: i, title: title, variant: pictureVariant(si, i), size: 116, platform: p.platform, label: p.named ? (isKept ? 'Kept in your library' : copied && copied[0] === s.name && Number(copied[1]) === i ? 'Kept' : 'From ' + s.name + ', not kept') : null, main: isKept && i === main, chip: !isKept && copied && copied[0] === s.name && Number(copied[1]) === i ? 'Kept' : (isKept && i === kept && props.added ? 'From this Mac' : null) }));
        }
        return h(React.Fragment, { key: s.name }, h(p.Heading, { title: s.name, count: s.n }), h('div', { className: 'bae-pp-pics-grid' }, tiles),
          props.discogsNotice && s.name === 'Discogs' ? phoneDiscogsDataNotice(p.platform) : null);
      }),
      props.remote === 'fetching' || props.remote === 'busy' ? h('div', { className: 'bae-pp-pics-note' }, h(p.Spinner), props.remote === 'busy' ? 'MusicBrainz is busy. Waiting…' : 'Fetching pictures from ' + names.join(' and ') + '…') : null,
      props.remote === 'offline' ? h('div', { className: 'bae-pp-pics-note' }, 'bae cannot reach ' + names.join(' or ') + ' offline, so only kept pictures show.') : null);
  }

  // The desktop and phone viewers show the same picture, caption and actions.
  function selectedPicture(props) {
    var selected = props.selected || 'Discogs:1';
    var sel = selected.split(':');
    var kept = sel[0] === 'Kept';
    var section = kept ? 0 : 1 + pictureSourceList(props).map(function (s) { return s.name; }).indexOf(sel[0]);
    // Discogs' data notice shows under a picture from Discogs: a source's picture, where it takes the caption's place, or the kept picture copied from Discogs (`discogsCopy`).
    var notice = !!props.discogsNotice && (kept ? selected === props.discogsCopy : sel[0] === 'Discogs');
    return {
      variant: pictureVariant(section, Number(sel[1])),
      notice: notice,
      caption: kept ? 'Kept in your library' : notice ? null : 'From ' + sel[0] + ', not kept',
      kept: kept, main: kept && Number(sel[1]) === Number(props.main || 1),
      copied: !kept && selected === props.copied
    };
  }

  // A picture opened from the pictures screen, over black, filling the screen's width (with square corners on iOS), with where it is from under it (Kept in your library, or From Wikimedia Commons, not kept) and its actions at the foot: a kept picture offers Remove and Use as main (off on the main picture), a source's picture offers Keep (Kept, off, once the library holds a copy). The parts' `StatusBar`, where a platform gives one, draws the phone's status bar, white, across the top of the black.
  function pictureViewerPhone(p, given) {
    var props = phonePictureProps(given);
    var picture = selectedPicture(props);
    var where = picture.caption ? h('div', { className: 'bae-pp-viewer-where' }, picture.caption) : null;
    var from = picture.notice ? h('div', { className: 'bae-pp-viewer-from' }, where, phoneDiscogsDataNotice(p.platform, true)) : where;
    return h('div', { className: cx('bae-pp-viewer', 'bae-pp-' + p.platform, picture.kept && 'bae-pp-viewer-kept') },
      p.StatusBar ? h('div', { className: 'bae-pp-viewer-status' }, h(p.StatusBar, { onfill: true })) : null,
      h('div', { className: 'bae-pp-viewer-top' }, h(p.Close)),
      h(PictureTile, { title: props.title || 'Juno Vale', variant: picture.variant, size: Number(p.width), square: p.platform === 'ios' }),
      from,
      h('div', { className: 'bae-pp-viewer-acts' }, picture.kept ? [h(p.Action, { key: 'r', destructive: true, alignTo: 'text' }, 'Remove'), h(p.Action, { key: 'm', neutral: true, off: picture.main }, 'Use as main')] : h(p.Action, { off: picture.copied }, picture.copied ? 'Kept' : 'Keep')));
  }
