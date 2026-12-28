  // ---- Person pages (Android) ----
  var androidPersonParts = { platform: 'android', Chevron: function () { return h(Glyph, { name: 'down', size: 'small' }); }, Heading: function (a) { return h(AndroidSearchSection, a); }, Spinner: function () { return h(AndroidSpinner); }, Button: function (a) { return h(AndroidButton, Object.assign({ kind: 'text' }, a), a.children); }, TextField: function (a) { return h(AndroidTextField, { label: a.label, value: a.value }); }, Close: function () { return h(AndroidIconButton, { icon: 'close', label: 'Close', tone: 'onfill' }); }, Action: function (a) { return h(AndroidButton, Object.assign({ kind: 'text', stage: true }, a)); }, width: 412 };
  // `listsLine` is the line above the sections while what the catalogs list for the person is not saved whole, when `fetching` beside a ring filled to `listsShare`, turning without one.
  // A person's page on Android, inside `AndroidDetailScreen` (its bar shows the person's small picture and name as the header scrolls under it, on the tint the bar takes once content is under it: `titlePicture`, `titleStrength` and `tint` of `AndroidDetailScreen`): the header, the bio with its source, the sections (`AndroidSearchSection` with a count, over rows), then Links as rows. `links`, `aka`, `noImage`, `scrolled` and `pinned` as `MacPersonPage`'s.
  function AndroidPersonPage(props) {
    if (!props.listsLine) return personPagePhone(androidPersonParts, props);
    var line = h('div', { className: 'bae-pp-lists' }, props.fetching
      ? h('span', { className: 'bae-a-spinner' }, h(AndroidProgressRing, { value: props.listsShare, turns: props.listsShare == null }), h('span', null, props.listsLine))
      : props.listsLine);
    return personPagePhone(androidPersonParts, Object.assign({}, props, { children: h(React.Fragment, null, line, props.children) }));
  }
