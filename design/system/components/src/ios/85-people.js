  // ---- iOS: people and invites ----
  // A disclosure group in its own list, as SwiftUI's DisclosureGroup draws one in an inset grouped list: the row with its `label` and the chevron in the accent at its end, pointing forward while closed and down while `open`; the rows it shows (the children) follow in the same list.
  function IosDisclosure(props) {
    var head = h('div', { key: 'h', className: 'bae-i-row bae-i-disclosure', role: 'button', 'aria-expanded': !!props.open },
      h('div', { className: 'bae-i-row-lines' }, h('div', { className: 'bae-i-row-title' }, props.label)),
      h('span', { className: 'bae-i-disclosure-chevron', 'aria-hidden': true }, iosGlyph(props.open ? 'down' : 'forward', 'icon-small')));
    return h(IosList, null, [head].concat(props.open ? kids(props.children) : []));
  }

  // A segmented control, as UISegmentedControl draws one: its `options` (words joined by commas) on the control's fill, the `selected` one on a raised segment. `wide` stretches it across its space, its segments sharing the width equally and cutting a label that does not fit with "…".
  function IosSegmentedControl(props) {
    return h('div', { className: cx('bae-i-seg', props.wide && 'bae-i-seg-wide'), role: 'radiogroup', 'aria-label': props.label }, list(props.options).map(function (x) {
      var on = x === String(props.selected);
      return h('span', { key: x, role: 'radio', 'aria-checked': on, className: cx('bae-i-seg-btn', on && 'bae-i-seg-on') }, x);
    }));
  }

  // As AndroidInviteFields', in an iOS form: the email of the person's account at the storage (`storage`: dropbox, onedrive or s3), or their own S3 key with an action row that switches to yours (`keyOwner: 'mine'`) and back, then the role and how long the invite lasts, each a segmented control. `focused: false` draws the form after the keyboard closes.
  function IosInviteFields(props) {
    var storage = props.storage || 's3';
    var s3 = storage === 's3';
    var mine = s3 && (props.keyOwner || 'theirs') === 'mine';
    var email = INVITE_EMAIL[storage];
    var focused = props.focused !== false;
    // The account note wraps before "can join" when it cannot fit both words.
    var accountNote = email ? inviteWhy(storage).replace(/ (\S+)$/, '\u00a0$1') : null;
    return h('div', { className: 'bae-i-invitefields' },
      email && !s3 ? h(IosSection, { title: email, note: accountNote },
        h(IosList, null, h(IosTextField, { label: email, value: 'dan@example.com', focused: focused }))) : null,
      s3 && !mine ? h(IosSection, { note: INVITE_THEIR_KEY },
        h(IosList, null,
          h(IosTextField, { title: 'Access key ID', titleWidth: 150, value: 'AKIAEXAMPLEKEY', focused: focused, textIndent: -0.67 }),
          h(IosTextField, { title: 'Secret access key', titleWidth: 150, value: 'abcdefghijklmnop', secret: true }))) : null,
      mine ? h(IosNote, null, INVITE_MINE) : null,
      s3 ? h(IosSection, null, h(IosList, null, h(IosRow, { title: mine ? 'Use their own key instead' : 'Use my key instead', action: true }))) : null,
      h(IosSection, null,
        h(IosList, null,
          h(IosRow, { title: 'Role' }, h(IosSegmentedControl, { label: 'Role', options: 'Member,Admin', selected: 'Member' })),
          h(IosRow, { title: 'Invite lasts' }, h(IosSegmentedControl, { label: 'Invite lasts', options: '7 days,30 days', selected: '7 days' })))));
  }

  // What an invite's sheet (an `IosSheet` titled Invite, with Done) shows while the invite runs, by `stage`: sharing, a moving bar under the `message`; waiting, the `message` alone, until the code can show; code, the code to scan with Copy code and Share; held, a notice of why sync holds the invite (`message`), with Details, which opens the error behind it. Cancel invite ends the invite from any stage.
  function IosInvite(props) {
    var stage = props.stage || 'sharing';
    var body = stage === 'code'
      ? h(IosScanCode, { code: 'CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567', instruction: 'Scan or enter the code on their device.' },
        h(IosButton, { kind: 'plain', icon: 'copy' }, 'Copy code'),
        h(IosButton, { kind: 'plain', icon: 'export' }, 'Share'))
      : stage === 'waiting' ? h('p', { className: 'bae-i-invite-message' }, props.message)
      : stage === 'held' ? h(IosNotice, { quiet: true, tone: 'danger', title: props.message, secondary: 'Details' })
      : h(IosProgress, { label: props.message });
    return h('div', { className: 'bae-i-invite' },
      h('div', { className: 'bae-i-invite-body' }, body),
      h(IosButton, { kind: 'plain' }, 'Cancel invite'));
  }
