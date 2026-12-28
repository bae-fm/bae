  // Pictures in a large desktop sheet. The sections and the viewer use the same
  // selection (e.g. Kept:2 or Discogs:1) and the same order of picture sources.
  function desktopPersonPictures(P) {
    function PictureSections(props) {
      var sources = pictureSourceList(props);
      var names = sources.map(function (s) { return s.name; });
      var sections = [{ name: 'Kept', count: Number(props.kept || 2) }].concat(props.remote ? [] : sources);
      var selected = props.selected || 'Discogs:1';
      return h('div', { className: 'bae-m-cgal' },
        h(P.ModalHeader, { title: 'Pictures', large: true }, h(P.Button, null, 'Add picture…'), h(P.Button, null, 'Done')),
        h('div', { className: 'bae-m-cgal-body' },
          h('div', { className: 'bae-m-cgal-left' }, h('div', { className: 'bae-m-cgal-scroll' },
            sections.map(function (section, index) {
              var kept = section.name === 'Kept';
              var tiles = [];
              for (var i = 1; i <= section.count; i++) {
                var id = section.name + ':' + i;
                var added = kept && props.added && i === section.count;
                tiles.push(h(PictureTile, {
                  key: i, title: props.title || 'Juno Vale', label: kept ? 'Kept in your library' : section.name,
                  variant: pictureVariant(index, i), size: 112, main: kept && i === Number(props.main || 1),
                  chip: added ? P.addedPicture : !kept && props.copied === id ? 'Kept' : null, selected: selected === id
                }));
              }
              return h('div', { key: section.name, className: 'bae-m-cgal-sec' },
                h('div', { className: 'bae-m-cgal-head' }, section.name, h('span', { className: 'bae-muted', style: { fontWeight: 'var(--type-body-weight)' } }, String(section.count))),
                h('div', { className: 'bae-m-cgal-row' }, tiles),
                props.discogsNotice && section.name === 'Discogs' ? h('div', { className: 'bae-m-pgal-notice' }, h(P.DiscogsDataNotice)) : null);
            }),
            props.remote === 'fetching' || props.remote === 'busy' ? h('div', { className: 'bae-m-cgal-sec bae-muted bae-m-pgal-note' }, h(P.Spinner), props.remote === 'busy' ? 'MusicBrainz is busy. Waiting…' : 'Fetching pictures from ' + names.join(' and ') + '…') : null,
            props.remote === 'offline' ? h('div', { className: 'bae-m-cgal-sec bae-muted bae-m-pgal-note' }, 'bae cannot reach ' + names.join(' or ') + ' offline, so only kept pictures show.') : null)),
          h(P.PictureViewer, props)));
    }
    function PictureViewer(props) {
      var title = props.title || 'Juno Vale';
      var picture = selectedPicture(props);
      return h('div', { className: 'bae-m-cgal-right' },
        h(PictureTile, { title: title, variant: picture.variant, size: 300, preview: true }),
        h('div', { className: 'bae-strong', style: { fontSize: 'var(--type-heading-size)', lineHeight: 'var(--type-heading-line-height)' } }, title),
        picture.caption ? h('div', { className: 'bae-muted bae-m-detail' }, picture.caption) : null,
        picture.notice ? h(P.DiscogsDataNotice) : null,
        h('div', { className: 'bae-m-pgal-acts' }, picture.kept
          ? [h(P.Button, { key: 'r' }, 'Remove'), h(P.Button, { key: 'm', kind: 'primary', off: picture.main }, 'Use as main')]
          : h(P.Button, { kind: 'primary', off: picture.copied }, picture.copied ? 'Kept' : 'Keep')));
    }
    return { PictureSections: PictureSections, PictureViewer: PictureViewer };
  }
  desktopParts(MAC, desktopPersonPictures(MAC));
  var MacPictureSections = MAC.PictureSections, MacPictureViewer = MAC.PictureViewer;
