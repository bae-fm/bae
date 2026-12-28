  // ---- Person pages (iOS) ----
  var iosPersonParts = { platform: 'ios', Heading: function (a) { return h(IosListHeading, a); }, Spinner: function () { return h(IosSpinner); }, Button: function (a) { return h(IosButton, Object.assign({ kind: 'tinted' }, a)); }, TextField: function (a) { return h(IosTextField, { title: a.label, value: a.value }); }, Close: function () { return h('button', { type: 'button', className: 'bae-plainbtn bae-pp-viewer-close', 'aria-label': 'Close' }, iosGlyph('close', 'icon-large')); }, Action: function (a) { return h('button', { type: 'button', className: cx('bae-plainbtn bae-pp-viewer-act', a.off && 'bae-off'), disabled: !!a.off }, a.children); }, named: true, width: 402, StatusBar: function (a) { return iosStatusBar(a); }, Chevron: function () { return iosGlyph('down', 'icon-small'); } };
  // The words above the sections about lists of what the catalogs list that are not saved whole, a spinner beside them while bae fetches them.
  var IOS_LISTS_NOTICE = {
    fetching: 'Fetching more albums and works…',
    unreachable: 'bae cannot reach MusicBrainz or Discogs, so these lists may be missing albums and works.',
    noRecord: 'bae has no MusicBrainz or Discogs record of this person, so this page lists your library only.'
  };
  function iosListsNotice(kind) {
    return h('div', { className: 'bae-pp-lists' }, kind === 'fetching' ? h(IosSpinner, { label: IOS_LISTS_NOTICE[kind] }) : IOS_LISTS_NOTICE[kind]);
  }

  // A person's page on iOS, inside `IosDetailScreen` (its bar shows the person's small picture and name as the header scrolls under it: `titlePicture` and `titleStrength` of `IosDetailScreen`): the header, the bio with its source, the line about the catalogs' lists (`listsNotice`: fetching, unreachable or noRecord), the sections (`IosListHeading` with a count, over rows), then Links as rows. `links`, `aka`, `noImage`, `scrolled` and `pinned` as `MacPersonPage`'s.
  function IosPersonPage(props) {
    if (!props.listsNotice) return personPagePhone(iosPersonParts, props);
    var sections = h(React.Fragment, null, iosListsNotice(props.listsNotice), props.children);
    return personPagePhone(iosPersonParts, Object.assign({}, props, { children: sections }));
  }
