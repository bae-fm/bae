  // ---- iOS: settings and storage ----
  // The accent's swatches in the Appearance settings, `selected` ringed.
  var IosAccentPicker = accentPicker('bae-i-accents', true, true);

  // The Storage settings' head, as AndroidStorageUsage on iOS: the total on this iPhone, a bar of its parts, and a key of each part's size.
  var IosUsageKey = usageKey('i');
  function IosStorageUsage(props) { return storageUsage(props, 'i', IosUsageKey, 'on this iPhone'); }

  // The Pinning screen: an IosScreen titled Pinning, back to the library (`back`, Albums unless given), with Retry and Pause at the bar's end. Retry works only after a pin `failed`; Pause reads Resume while `paused`, and neither works while nothing pins (`idle`).
  function IosPinningScreen(props) {
    var trailing = h(React.Fragment, null,
      h(IosButton, { kind: 'plain', off: !props.failed }, 'Retry'),
      h(IosButton, { kind: 'plain', off: !!props.idle }, props.paused ? 'Resume' : 'Pause'));
    return h(IosScreen, { title: 'Pinning', back: props.back || 'Albums', trailing: trailing, width: props.width, height: props.height }, props.children);
  }

  // The Pinning screen's choice of how many releases pin at once: Pins at once over a wide IosSegmentedControl of each number up to `limit` (8 unless given), `selected` raised.
  function IosPinsAtOnce(props) {
    var n = Number(props.limit || 8), options = [];
    for (var i = 1; i <= n; i++) options.push(i);
    return h('div', { className: 'bae-i-pinsum' }, h('span', null, 'Pins at once'), h(IosSegmentedControl, { label: 'Pins at once', wide: true, options: options.join(','), selected: props.selected || '3' }));
  }

  // One entry of the Pinning screen: the release's name with Cancel (the circled ×) on its line, its files and size, then its state: Queued to pin, a bar with bytes (`active`), Waiting to pin with the file it waits for on the computer that keeps the library (`waiting`, `reason`), or Could not pin with Details and Retry (`failed`). A release since removed from the library is named in secondary text, so it doesn't read as a title.
  function IosPinningRow(props) {
    var s = props.state || 'queued';
    var state = s === 'queued' ? h('div', { className: 'bae-i-pinrow-sub' }, 'Queued to pin')
      : s === 'active' ? h('div', { className: 'bae-i-pinrow-bar' }, h(IosProgress, { name: 'Pinning', value: props.progress || 0.4 }), h('div', { className: 'bae-i-pinrow-sub' }, props.bytes || '120 MB of 300 MB'))
      : props.state === 'waiting' ? h(IosNotice, { quiet: true, tone: 'warning', title: 'Waiting to pin', subtitle: props.reason, action: 'Retry' })
      : h(IosNotice, { quiet: true, tone: 'danger', title: 'Could not pin', secondary: 'Details', action: 'Retry' });
    return h('div', { className: 'bae-i-pinrow' },
      h('div', { className: 'bae-i-pinrow-head' },
        h('div', { className: cx('bae-i-pinrow-title', !props.title && 'bae-i-pinrow-gone') }, props.title || 'Release no longer in library'),
        h('button', { type: 'button', className: 'bae-i-barbtn bae-muted', 'aria-label': 'Cancel' }, iosGlyph('xcircle', 'icon-medium'))),
      h('div', { className: 'bae-i-pinrow-sub' }, props.detail),
      state);
  }
