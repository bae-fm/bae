  // ---- iOS: notices ----
  // iOS's notice: MacNotice's parts at iOS's sizes, its buttons plain buttons in the accent; centred, the primary is a tinted button. `quiet` drops the fill; `dismiss` adds the ×.
  function IosNotice(props) {
    var tone = props.tone || 'neutral';
    var centered = props.layout === 'centered';
    var primary = props.action ? h(IosButton, { key: 'p', kind: centered ? 'tinted' : 'plain' }, props.action) : null;
    var secondary = props.secondary ? h(IosButton, { key: 's', kind: 'plain' }, props.secondary) : null;
    var dismiss = props.dismiss ? h('button', { key: 'x', type: 'button', className: 'bae-i-notice-dismiss', 'aria-label': 'Dismiss' }, iosGlyph('close', 'icon-small')) : null;
    if (centered) {
      var title = h(React.Fragment, null,
        h('div', { className: 'bae-notice-centered-title' }, noticeGlyph(tone, props.icon, { centered: true, ios: true }), h('div', { className: cx('bae-notice-title', props.subtitle && 'bae-notice-title-strong') }, props.title), props.children),
        props.subtitle ? h('div', { className: 'bae-notice-centered-sub' }, props.subtitle) : null);
      return NoticeBox(tone, props.icon, h('div', { className: 'bae-i-notice' }, title, primary || secondary ? h('div', { className: 'bae-notice-centered-row' }, secondary, primary) : null), { platform: 'bae-i-notice-box', quiet: props.quiet, centered: true, ios: true });
    }
    var words = h('div', { key: 'w', className: 'bae-i-notice-words' }, noticeWords(props));
    var buttons = primary || secondary ? h('div', { key: 'b', className: 'bae-i-notice-below' }, secondary, primary) : null;
    return NoticeBox(tone, props.icon, h('div', { className: 'bae-i-notice' }, h('div', { className: 'bae-i-notice-top' }, words, dismiss), buttons), { platform: 'bae-i-notice-box', quiet: props.quiet, ios: true });
  }
