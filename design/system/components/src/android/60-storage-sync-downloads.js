  // ---- Android: sync activity and Downloads ----
  // MacErrorDetails on Android: the panel with a copy icon button at its corner, in a dialog.
  function AndroidErrorDetails(props) {
    return h('div', { className: 'bae-errdis-panel bae-errdis-panel-android' }, h('div', { className: 'bae-errdis-chain' }, props.details), h('span', { className: 'bae-errdis-copy' }, h(AndroidIconButton, { icon: 'copy', label: 'Copy details', size: 'small', box: 40, tone: 'muted' })));
  }
  // Android's notice: MacNotice's parts from Android's own, both buttons text buttons; centred, the primary is an outlined button. Details opens an AndroidDialog holding `AndroidErrorDetails`.
  function AndroidNotice(props) {
    var tone = props.tone || 'neutral';
    var centered = props.layout === 'centered';
    var stage = !!props.stage;
    var primary = props.action ? h(AndroidButton, { key: 'p', kind: centered ? 'tonal' : 'text', stage: stage }, props.action) : null;
    var secondary = props.secondary ? h(AndroidButton, { key: 's', kind: 'text', neutral: true, stage: stage }, props.secondary) : null;
    var dismiss = props.dismiss ? h('span', { key: 'x', className: 'bae-a-notice-dismiss' }, h(AndroidInlineIconButton, { icon: 'close', label: 'Dismiss' })) : null;
    if (centered) {
      // The glyph sits beside the title only; a subtitle is its own smaller, grey line under them, so the two lines read as a heading and what to do.
      var title = h(React.Fragment, null,
        h('div', { className: 'bae-notice-centered-title' }, noticeGlyph(tone, props.icon, { centered: true, android: true }), h('div', { className: cx('bae-notice-title', props.subtitle && 'bae-notice-title-strong') }, props.title), props.children),
        props.subtitle ? h('div', { className: 'bae-notice-centered-sub' }, props.subtitle) : null);
      // With no button there is no row, so no gap lifts the words off the centre.
      return NoticeBox(tone, props.icon, h('div', { className: 'bae-a-notice' }, title, primary || secondary ? h('div', { className: 'bae-notice-centered-row' }, secondary, primary) : null), { platform: 'bae-a-notice-box', quiet: props.quiet, centered: true, stage: props.stage });
    }
    // As on Mac: the buttons sit on the text's line at the right; `buttons: 'below'` puts them under the text.
    var below = props.buttons === 'below';
    var words = h('div', { key: 'w', className: 'bae-a-notice-words' }, noticeWords(props));
    var buttons = primary || secondary ? h('div', { key: 'b', className: below ? 'bae-a-notice-below' : 'bae-a-notice-buttons' }, secondary, primary) : null;
    // One top row, aligned to the title's line: the words, inline buttons, the ×; `below` buttons are a second row.
    var top = h('div', { className: 'bae-a-notice-top' }, words, below ? null : buttons, dismiss);
    var body = h('div', { className: 'bae-a-notice' }, top, below ? buttons : null);
    return NoticeBox(tone, props.icon, body, { platform: 'bae-a-notice-box', android: true, quiet: props.quiet, centered: false, stage: props.stage });
  }

  // A transfer in the Activity sheet, as MacTransferLine on Mac: `label`, `count`, a bar filled to `progress` (none: a moving bar). `pausable` ends the line in a tonal Pause, or Resume while `paused`; a phone never uploads release files, so Uploading has none. `opens`: the line opens a screen when tapped (Pinning opens the Pinning screen).
  function AndroidTransferLine(props) {
    return h('div', { className: cx('bae-a-actxfer', props.opens && 'bae-a-act-tap') },
      h('div', { className: 'bae-a-actxfer-line' }, h('span', null, props.label), h('span', { className: 'bae-a-actxfer-end' }, props.count ? h('span', { className: 'bae-muted' }, props.count) : null,
        props.pausable ? h(AndroidIconButton, { icon: props.paused ? 'play' : 'pause', size: 'medium', tonal: true, label: props.paused ? 'Resume' : 'Pause' }) : null)),
      h(AndroidProgress, { name: props.label, value: props.progress }));
  }
  // The Activity sheet (SyncActivity.kt's, grown to hold every problem): the title, Needs attention with the caller's notices (children), bae couldn't read sync's status (no button), and sync's own with Open sync settings; nothing retries in place; then the transfers (the downloads line opens Downloads), or up to date.
  function AndroidActivity(props) {
    var problems = props.children || props.error || props.attention;
    // Only the problems' rows start their words on the text edge, past the glyphs; the title, the Needs attention label and the transfers sit at the sheet's edge.
    var t = function (s, c) { return h('div', { className: c || 'bae-a-act-line' }, s); };
    // `held` as on Mac: only the pinning line has Pause or Resume.
    var xfer = function (key, label, count, progress, tap, held) {
      return h(AndroidTransferLine, { key: key, label: label, count: count, progress: progress, opens: tap, pausable: held != null, paused: held });
    };
    return h('div', { className: 'bae-a-act' },
      h('div', { className: 'bae-a-act-title' }, 'Activity'),
      // Each problem is a quiet notice, a line between rows.
      problems ? h('div', { className: 'bae-a-act-block' }, h(AndroidEyebrow, null, 'Needs attention'),
        h('div', { className: 'bae-a-actproblems' }, divided(kids(props.children).concat([
          props.error ? h(AndroidNotice, { key: 'e', quiet: true, dismiss: true, tone: 'danger', title: props.error }) : null,
          props.attention ? h(AndroidNotice, { key: 'f', quiet: true, dismiss: true, tone: 'warning', title: props.attention, action: 'Open sync settings', buttons: 'below' }) : null].filter(Boolean))))) : null,
      // As on Mac: Transfers is its own labelled group; each transfer is its words, how far it has got, and a bar; the pinning line opens the Pinning screen.
      props.syncing || props.uploads || props.pins || props.metadata ? h(AndroidEyebrow, null, 'Transfers') : null,
      props.syncing ? xfer('s', 'Syncing changes', null, null) : null,
      props.uploads ? xfer('u', 'Uploading', props.uploadsWait || props.uploads, props.uploadProgress != null ? props.uploadProgress : 0.4) : null,
      props.pins ? xfer('p', 'Pinning', props.downloadsWait || props.pins, props.pinProgress != null ? props.pinProgress : 0.3, true, props.downloadsWait === 'Paused') : null,
      props.metadata ? xfer('d', 'Downloading metadata', props.metadataWait || props.metadata, props.metadataProgress != null ? props.metadataProgress : 0.25) : null,
      !(problems || props.syncing || props.uploads || props.pins || props.metadata) ? t('Everything is up to date.', 'bae-a-act-sub') : null);
  }
  function AndroidSegmentedControl(props) {
    var o = list(props.options);
    // TalkBack reads only the buttons: the group is unnamed, as Compose's segmented row is, and the label over it is hidden from TalkBack.
    var seg = h('div', { className: 'bae-a-seg', role: 'radiogroup' }, o.map(function (x) {
      var on = x === String(props.selected);
      return h('span', { key: x, role: 'radio', 'aria-checked': on, className: cx('bae-a-seg-btn', on && 'bae-a-seg-on') },
        h('span', { className: 'bae-a-seg-content' }, on ? h(Glyph, { name: 'check', size: 'medium' }) : null, x));
    }));
    // `label`: what the choice is, in the secondary text over the buttons, as a form names it. `helper`: what the chosen option means, in smaller secondary text under them.
    if (!props.label && !props.helper) return seg;
    return h('div', { className: 'bae-a-seg-field' },
      props.label ? h('div', { className: 'bae-a-seg-label', 'aria-hidden': true }, props.label) : null,
      seg,
      props.helper ? h('div', { className: 'bae-a-seg-helper' }, props.helper) : null);
  }
  var AndroidUsageKey = usageKey('a');
  function AndroidStorageUsage(props) { return storageUsage(props, 'a', AndroidUsageKey, 'on this phone'); }
  // The Pinning screen's bar: Back, the title, Retry and Pause or Resume.
  function AndroidPinningBar(props) {
    return h('header', { className: 'bae-a-dlbar' }, h(AndroidIconButton, { icon: 'back', label: 'Back' }), h('span', { className: 'bae-a-dlbar-title' }, 'Pinning'),
      h(AndroidButton, { kind: 'text', off: !props.failed }, 'Retry'), h(AndroidButton, { kind: 'text', off: !!props.idle }, props.paused ? 'Resume' : 'Pause'));
  }
  // One entry of the Pinning screen: the release's name with Cancel (×) on its line, its files and size, then its state: Queued to pin, a bar with bytes, or Couldn’t pin with Details and Retry. A release since removed from the library is named in secondary text, so it doesn't read as a title.
  function AndroidPinningRow(props) {
    var s = props.state || 'queued';
    var state = s === 'queued' ? h('div', { className: 'bae-a-librow-sub' }, 'Queued to pin')
      : s === 'active' ? h('div', null, h('div', { className: 'bae-a-pinrow-bar' }, h(AndroidProgress, { name: 'Pinning', value: props.progress || 0.4 })), h('div', { className: 'bae-a-fine bae-muted' }, props.bytes || '120 MB of 300 MB'))
      : props.state === 'waiting' ? h(AndroidNotice, { quiet: true, tone: 'warning', title: 'Waiting to pin', subtitle: props.reason, action: 'Retry' })
      : h(AndroidNotice, { quiet: true, tone: 'danger', title: 'Could not pin', secondary: 'Details', action: 'Retry' });
    return h('div', { className: 'bae-a-dlrow2' },
      h('div', { className: 'bae-a-dlrow2-head' },
        h('div', { className: cx('bae-a-librow-title', !props.title && 'bae-a-dlrow2-gone') }, props.title || 'Release no longer in library'),
        h(AndroidInlineIconButton, { icon: 'close', label: 'Cancel' })),
      h('div', { className: 'bae-a-librow-sub' }, props.detail),
      state);
  }
