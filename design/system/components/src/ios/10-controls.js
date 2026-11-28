  // ---- iOS ----

  // A glyph at an iOS icon token's size (`icon-small`, `icon-large`): the SF Symbol the app draws, at the token's iOS length.
  function iosGlyph(name, size, extra) {
    return h(Glyph, Object.assign({ set: 'mac', name: name, size: tokenPoints(size + '-ios') }, extra));
  }

  // Dialogs and sheets among a screen's children draw over the whole screen, the bars included.
  function iosOverlays(children) {
    var content = [], over = [];
    kids(children).forEach(function (c) {
      var t = inner(c) && inner(c).type;
      (t === IosAlert || t === IosSheet ? over : content).push(c);
    });
    return { content: content, over: over };
  }

  // The bar at a screen's top: the back button, named by where it goes (`back`, such as Library), the title inline or, `large`, under the bar at the large title's size, and the screen's own actions at the end (`trailing`).
  function IosNavBar(props) {
    var bar = h('div', { className: 'bae-i-navbar-row' },
      props.back ? h('button', { type: 'button', className: 'bae-i-navbar-back', 'aria-label': props.backLabel || props.back },
        iosGlyph('backward', 'icon-large'), h('span', null, props.back)) : h('span', { className: 'bae-i-navbar-spacer' }),
      !props.large && props.title ? h('h1', { className: 'bae-i-navbar-title' }, props.title) : null,
      h('span', { className: 'bae-i-navbar-trailing' }, props.trailing || null));
    return h('header', { className: 'bae-i-navbar' }, bar,
      props.large && props.title ? h('h1', { className: 'bae-i-navbar-large' }, props.title) : null);
  }

  // The status bar a phone draws over every screen: the time, and the signal and battery, drawn plainly.
  function iosStatusBar() {
    return h('div', { className: 'bae-i-statusbar', 'aria-hidden': true },
      h('span', { className: 'bae-i-statusbar-time' }, '9:41'),
      h('span', { className: 'bae-i-statusbar-icons' },
        h('span', { className: 'bae-i-statusbar-signal' }, h('i'), h('i'), h('i'), h('i')),
        h('span', { className: 'bae-i-statusbar-battery' }, h('i'))));
  }

  // A screen on an iPhone: the status bar, the navigation bar when the screen has a title, the screen's content, and the home indicator. `keyboard` draws the keyboard up and fits the screen above it. An `IosAlert` or `IosSheet` among the children draws over the whole screen.
  function IosScreen(props) {
    var split = iosOverlays(props.children);
    var nav = props.title || props.back ? h(IosNavBar, { key: 'nav', title: props.title, large: props.large, back: props.back, backLabel: props.backLabel, trailing: props.trailing }) : null;
    var main = h('main', { key: 'main', className: 'bae-i-main' }, split.content);
    return h('div', { className: 'bae-i-screen', style: { width: Number(props.width || 402), height: Number(props.height || 874) } },
      iosStatusBar(),
      props.keyboard
        ? h(React.Fragment, null, h('div', { className: 'bae-i-screen-above' }, nav, main), h(IosKeyboard))
        : h(React.Fragment, null, nav, main, h('div', { className: 'bae-i-home', 'aria-hidden': true })),
      split.over.length ? split.over : null);
  }

  // The keyboard, drawn plainly: three rows of letters, the bottom row with the space bar and return, and the home indicator under it.
  function IosKeyboard() {
    function key(label, kind, grow) {
      return h('span', { key: label, className: cx('bae-i-key', kind && 'bae-i-key-' + kind), style: grow ? { flex: grow } : null }, label);
    }
    function row(keys, inset) {
      return h('div', { className: cx('bae-i-keys-row', inset && 'bae-i-keys-row-inset') }, keys);
    }
    var letters = function (s) { return s.split('').map(function (c) { return key(c); }); };
    return h('div', { className: 'bae-i-keyboard', 'aria-hidden': true },
      row(letters('qwertyuiop')),
      row(letters('asdfghjkl'), true),
      row([key('⇧', 'mod', 1.4)].concat(letters('zxcvbnm'), [key('⌫', 'mod', 1.4)])),
      row([key('123', 'mod', 2.4), key('space', null, 6), key('return', 'mod', 2.4)]),
      h('div', { className: 'bae-i-home bae-i-home-keyboard' }));
  }

  // A section's title over its list, as iOS draws a prominent header, and the note under the list (`note`).
  function IosSection(props) {
    return h('section', { className: 'bae-i-section' },
      props.title ? h('h2', { className: 'bae-i-section-title' }, props.title) : null,
      props.children,
      props.note ? h('p', { className: 'bae-i-section-note' }, props.note) : null);
  }

  // A list of rows inset from the screen's edges on the grouped background, with a hairline between rows from the text's left edge.
  function IosList(props) {
    return h('div', { className: 'bae-i-list' }, props.children);
  }

  // One row of a list: `title`, a `subtitle` under it, a `value` at its end in secondary text, and a chevron when it opens a screen (`opens`). `action` draws the title in the accent, as a row that does something, and `destructive` in red. A control at the end, such as an `IosSwitch`, comes as the row's child. `icon` leads the row with an SF Symbol.
  function IosRow(props) {
    var trail = kids(props.children);
    var tap = !!(props.opens || props.action || props.destructive);
    return h('div', { className: cx('bae-i-row', props.subtitle && 'bae-i-row-two', props.off && 'bae-i-row-off'), role: tap ? 'button' : null, 'aria-disabled': props.off ? true : null },
      props.icon ? h('span', { className: 'bae-i-row-icon' }, iosGlyph(props.icon, 'icon-medium')) : null,
      h('div', { className: 'bae-i-row-lines' },
        h('div', { className: cx('bae-i-row-title', props.action && 'bae-i-row-action', props.destructive && 'bae-i-row-destructive') }, props.title),
        props.subtitle ? h('div', { className: cx('bae-i-row-subtitle', props.tone && 'bae-tone-' + props.tone) }, props.subtitle) : null),
      props.value != null ? h('span', { className: 'bae-i-row-value' }, props.value) : null,
      trail.length ? h('span', { className: 'bae-i-row-trail' }, trail) : null,
      props.opens ? h('span', { className: 'bae-i-row-chevron', 'aria-hidden': true }, iosGlyph('forward', 'icon-small')) : null);
  }

  // A button: `filled` (the default), a capsule in the accent for a screen's one primary action; `tinted`, the accent on its tint; `plain`, the accent's words alone. `destructive` draws it in red, `large` at a field's height across its space, `off` dimmed.
  function IosButton(props) {
    var kind = props.kind || 'filled';
    return h('button', { type: 'button', disabled: !!props.off, 'aria-label': props.name,
      className: cx('bae-i-btn', 'bae-i-btn-' + kind, props.large && 'bae-i-btn-large', props.destructive && 'bae-i-btn-destructive') },
      props.icon ? iosGlyph(props.icon, 'icon-medium') : null,
      props.children != null ? props.children : props.label);
  }

  // A switch: on in the accent, off on the control's fill; `off` dims it while it can't change.
  function IosSwitch(props) {
    var s = React.useState(!!props.on);
    var on = s[0];
    return h('button', { type: 'button', role: 'switch', 'aria-checked': on, 'aria-label': props.label, disabled: !!props.off,
      className: cx('bae-i-switch', on && 'bae-i-switch-on', props.off && 'bae-i-switch-off'), onClick: function () { s[1](!on); } },
      h('span', { className: 'bae-i-switch-knob' }));
  }

  // A text field as a row of a list: its `value`, or its `placeholder` in tertiary text; `focused` draws the caret after the value.
  function IosTextField(props) {
    var empty = props.value == null || props.value === '';
    return h('div', { className: cx('bae-i-field', props.focused && 'bae-i-field-focused'), role: 'textbox', 'aria-label': props.label || props.placeholder },
      h('span', { className: cx('bae-i-field-text', empty && 'bae-i-field-placeholder') }, empty ? props.placeholder : props.value),
      props.focused ? h('span', { className: 'bae-i-field-caret', 'aria-hidden': true }) : null);
  }

  // An alert in the middle of the screen over a dimmed screen: its `title`, the `message` under it, and its buttons, side by side when there are two and stacked when there are more. Each button is `{ label, preferred, destructive, cancel }`.
  function IosAlert(props) {
    var buttons = props.buttons || [];
    var stacked = buttons.length > 2;
    return h('div', { className: 'bae-i-scrim bae-i-scrim-alert' },
      h('div', { role: 'alertdialog', 'aria-label': props.title, className: 'bae-i-alert' },
        h('div', { className: 'bae-i-alert-words' },
          h('div', { className: 'bae-i-alert-title' }, props.title),
          props.message ? h('div', { className: 'bae-i-alert-message' }, props.message) : null),
        h('div', { className: cx('bae-i-alert-buttons', stacked && 'bae-i-alert-buttons-stacked') }, buttons.map(function (b, i) {
          return h('button', { key: i, type: 'button', className: cx('bae-i-alert-btn', b.preferred && 'bae-i-alert-btn-preferred', b.destructive && 'bae-i-alert-btn-destructive') }, b.label);
        }))));
  }

  // A sheet from the foot of the screen over a dimmed screen, with its grabber, its `title` between Cancel and its action (`action`), and its content.
  function IosSheet(props) {
    return h('div', { className: 'bae-i-scrim bae-i-scrim-sheet' },
      h('div', { role: 'dialog', 'aria-label': props.title, className: 'bae-i-sheet', style: props.height ? { height: Number(props.height) } : null },
        h('div', { className: 'bae-i-sheet-grabber', 'aria-hidden': true }),
        h('div', { className: 'bae-i-sheet-bar' },
          h('button', { type: 'button', className: 'bae-i-sheet-cancel' }, props.cancel || 'Cancel'),
          h('h2', { className: 'bae-i-sheet-title' }, props.title),
          props.action ? h('button', { type: 'button', className: 'bae-i-sheet-action', disabled: !!props.actionOff }, props.action) : h('span')),
        h('div', { className: 'bae-i-sheet-content' }, props.children)));
  }
