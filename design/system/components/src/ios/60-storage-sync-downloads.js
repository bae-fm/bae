  // ---- iOS: notices ----
  // iOS's notice: MacNotice's parts at iOS's sizes, its `action` a plain button in the accent and `secondary` before it, neutral beside an action; centred, the action is a tinted button. `compact`, with the centred layout, takes only the height of its words and buttons, as the notice under a list that failed to load its tail; `quiet` drops the fill; `dismiss` adds the ×; `opens` makes the words a button that opens the problem, with Dismiss and the action beside it; `stage` draws it in the stage's text colours, on the gallery's dark backdrop.
  function IosNotice(props) {
    var tone = props.tone || 'neutral';
    var centered = props.layout === 'centered';
    var primary = props.action ? h(IosButton, { key: 'p', kind: centered ? 'tinted' : 'plain' }, props.action) : null;
    var secondary = props.secondary ? h(IosButton, { key: 's', kind: props.action ? 'neutral' : 'plain' }, props.secondary) : null;
    var dismiss = props.dismiss ? h('button', { key: 'x', type: 'button', className: 'bae-i-notice-dismiss', 'aria-label': 'Dismiss' }, iosGlyph('close', 'icon-small')) : null;
    if (centered) {
      var title = h(React.Fragment, null,
        h('div', { className: 'bae-notice-centered-title' }, noticeGlyph(tone, props.icon, { centered: true, ios: true }), h('div', { className: cx('bae-notice-title', props.subtitle && 'bae-notice-title-strong') }, props.title), props.children),
        props.subtitle ? h('div', { className: 'bae-notice-centered-sub' }, props.subtitle) : null);
      return NoticeBox(tone, props.icon, h('div', { className: 'bae-i-notice' }, title, primary || secondary ? h('div', { className: 'bae-notice-centered-row' }, secondary, primary) : null), { platform: 'bae-i-notice-box', quiet: props.quiet, centered: true, compact: props.compact, stage: props.stage, ios: true });
    }
    var words = h('div', { key: 'w', className: 'bae-i-notice-words' }, noticeWords(props));
    var buttons = primary || secondary ? h('div', { key: 'b', className: 'bae-i-notice-below' }, secondary, primary) : null;
    return NoticeBox(tone, props.icon, h('div', { className: 'bae-i-notice' }, h('div', { className: 'bae-i-notice-top' }, words, dismiss), buttons), { platform: 'bae-i-notice-box', quiet: props.quiet, stage: props.stage, ios: true });
  }

  // An error's details, as MacErrorDetails on iOS: the chain of causes in mono on a panel, with Copy at its corner.
  function IosErrorDetails(props) {
    return h('div', { className: 'bae-errdis-panel bae-errdis-panel-ios' }, h('div', { className: 'bae-errdis-chain' }, breakAfterSlashes(props.details)),
      h('span', { className: 'bae-errdis-copy' }, h('button', { type: 'button', className: 'bae-i-barbtn bae-muted', 'aria-label': 'Copy details' }, iosGlyph('copy', 'icon-small'))));
  }

  // A transfer in the Activity sheet: `label` and `count` over a bar filled to `progress` (none: a moving bar). `pausable` ends the line in Pause, or Resume while `paused`; `opens`: the row opens a screen when tapped, with a chevron.
  function IosTransferLine(props) {
    // The label, the count and the chevron are the line's own button when it opens a screen; Pause and the bar stand beside it, as the app draws them, because a button inside a button cannot be tapped on its own.
    return h('div', { className: 'bae-i-xfer' },
      h('div', { className: 'bae-i-xfer-line' },
        h('div', { className: 'bae-i-xfer-tap', role: props.opens ? 'button' : null }, h('span', { className: 'bae-i-xfer-label' }, props.label), props.count ? h('span', { className: 'bae-i-xfer-count' }, props.count) : null,
          props.opens ? h('span', { className: 'bae-i-row-chevron', 'aria-hidden': true }, iosGlyph('forward', 'icon-small')) : null),
        props.pausable ? h('button', { type: 'button', className: 'bae-i-barbtn', 'aria-label': props.paused ? 'Resume' : 'Pause' }, iosGlyph(props.paused ? 'play' : 'pause', 'icon-medium')) : null),
      h(IosProgress, { name: props.label, value: props.progress }));
  }

  // What the Activity sheet shows, under its bar: Needs attention, with the caller's notices (the children), bae couldn't read sync's status (`error`), and sync's own problem with Open sync settings (`attention`); then Transfers, syncing, uploading, pinning and downloading metadata, each a line with its bar, the pinning line opening the Pinning screen; or Everything is up to date.
  function IosActivity(props) {
    var problems = kids(props.children).concat([
      props.error ? h(IosNotice, { key: 'e', quiet: true, dismiss: true, opens: true, tone: 'danger', title: props.error }) : null,
      props.attention ? h(IosNotice, { key: 'f', quiet: true, dismiss: true, opens: true, tone: 'warning', title: props.attention, action: 'Open sync settings' }) : null].filter(Boolean));
    var xfers = [
      props.syncing ? h(IosTransferLine, { key: 's', label: 'Syncing changes' }) : null,
      props.uploads ? h(IosTransferLine, { key: 'u', label: 'Uploading', count: props.uploadsWait || props.uploads, progress: props.uploadProgress != null ? props.uploadProgress : 0.4 }) : null,
      props.pins ? h(IosTransferLine, { key: 'p', label: 'Pinning', count: props.downloadsWait || props.pins, progress: props.pinProgress != null ? props.pinProgress : 0.3, opens: true, pausable: true, paused: props.downloadsWait === 'Paused' }) : null,
      props.metadata ? h(IosTransferLine, { key: 'd', label: 'Downloading metadata', count: props.metadataWait || props.metadata, progress: props.metadataProgress != null ? props.metadataProgress : 0.25 }) : null].filter(Boolean);
    function cells(items) { return items.map(function (c, i) { return h('div', { key: i, className: 'bae-i-act-cell' }, c); }); }
    return h('div', { className: 'bae-i-act' },
      problems.length ? h(IosSection, { title: 'Needs attention' }, h(IosList, null, cells(problems))) : null,
      xfers.length ? h(IosSection, { title: 'Transfers' }, h(IosList, null, cells(xfers))) : null,
      !problems.length && !xfers.length ? h(IosContentUnavailable, { title: 'Everything is up to date.' }) : null);
  }
