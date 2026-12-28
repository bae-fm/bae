  // ---- iOS ----
  var IosSpinner = Spinner('bae-i', 20);
  var IosProgress = Progress('bae-i');
  function IosProgressRing(props) { return progressRing(20, props); }

  // The symbols SwiftUI on iPhone lays out in frames narrow or wide enough, against the Mac's, to move what is beside them: by name and size, in SF's `frames` form, measured at 3 pixels a point.
  var IOS_FRAMES = { forward: { 13: [29 / 3, 41 / 3, -0.03, 0.14] } };

  // A glyph at an iOS icon token's size (`icon-small`, `icon-large`): the SF Symbol the app draws, at the token's iOS length, in the iPhone's own frame for it where IOS_FRAMES gives one.
  function iosGlyph(name, size, extra) {
    var points = tokenPoints(size + '-ios');
    return h(Glyph, Object.assign({ set: 'mac', name: name, size: points, laid: (IOS_FRAMES[name] || {})[points] }, extra));
  }

  // Dialogs and sheets among a screen's children (each component marked `iosOverlay`) draw over the whole screen, the bars included.
  function iosOverlays(children) {
    var content = [], over = [];
    kids(children).forEach(function (c) {
      var t = inner(c) && inner(c).type;
      (t && t.iosOverlay ? over : content).push(c);
    });
    return { content: content, over: over, modal: iosModal(over) };
  }

  // A screen with the keyboard up passes `aboveKeyboard` to its overlays: a sheet then ends at the keyboard's top, with no gap under it.
  function iosAboveKeyboard(over) {
    return over.map(function (c) {
      var p = inner(c);
      return p && p.type && p.type.iosOverlay ? rewrap(c, React.cloneElement(p, { aboveKeyboard: true })) : c;
    });
  }
  // Whether a screen's overlays hold a dialog, sheet or open menu (`iosOverlay`, `IosMenu`), which iOS presents modally: VoiceOver then reaches only the overlay, so the screen hides its bars and content from readers (`aria-hidden`). `true` or null, as an attribute takes it.
  function iosModal(over) {
    return over.some(function (c) { var t = inner(c) && inner(c).type; return !!(t && (t.iosOverlay || t === IosMenu)); }) || null;
  }

  // iOS sizes truncated text to the words and ellipsis it draws. A title can
  // then centre that width, and an end value can align it to the row's edge.
  function useIosTruncatedTextWidth() {
    var words = React.useRef(null);
    React.useLayoutEffect(function () {
      var el = words.current;
      if (!el) return;
      el.style.width = '';
      if (el.scrollWidth <= el.clientWidth) return;
      var text = el.firstChild;
      if (!text || text.nodeType !== Node.TEXT_NODE) return;
      var room = el.clientWidth, context = document.createElement('canvas').getContext('2d');
      context.font = window.getComputedStyle(el).font;
      var ellipsis = context.measureText('…').width, range = document.createRange(), width = 0;
      var graphemes = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
      range.setStart(text, 0);
      for (var part of graphemes.segment(text.data)) {
        range.setEnd(text, part.index + part.segment.length);
        var fits = range.getBoundingClientRect().width + ellipsis;
        if (fits > room) break;
        width = fits;
      }
      if (width) el.style.width = Math.ceil(width) + 'px';
    });
    return words;
  }

  // The bar at a screen's top: the back button, named by where it goes (`back`, such as Library), the title inline or, `large`, under the bar at the large title's size, and the screen's own actions at the end (`trailing`). `behind`: a modal overlay covers the bar, which readers then skip.
  function IosNavBar(props) {
    var row = React.useRef(null);
    var back = React.useRef(null);
    var trailing = React.useRef(null);
    React.useLayoutEffect(function () {
      var bar = row.current, leading = back.current, end = trailing.current;
      function sizeTitle() {
        var side = Math.max(leading ? leading.getBoundingClientRect().width : 0, end.getBoundingClientRect().width);
        var gutter = tokenPoints('space-related') + tokenPoints('space-inline');
        var room = Math.max(0, bar.clientWidth - 2 * (side + gutter));
        bar.style.setProperty('--bae-i-navbar-title-room', room + 'px');
      }
      sizeTitle();
      var observer = new ResizeObserver(sizeTitle);
      observer.observe(bar);
      if (leading) observer.observe(leading);
      observer.observe(end);
      return function () { observer.disconnect(); };
    });
    var words = useIosTruncatedTextWidth();
    var picture = props.titlePicture ? barPicture(props.titlePicture, props.titleShape, 24) : null;
    if (picture && props.titleShape === 'playlist') picture = h('span', { className: 'bae-i-navbar-title-picture-playlist' }, picture);
    var bar = h('div', { className: 'bae-i-navbar-row', ref: row },
      props.back ? h('button', { type: 'button', className: 'bae-i-navbar-back', ref: back, 'aria-label': props.backLabel || props.back },
        iosGlyph('backward', 'icon-large'), h('span', null, props.back)) : h('span', { className: 'bae-i-navbar-spacer' }),
      !props.large && props.title ? h('h1', { className: cx('bae-i-navbar-title', picture && 'bae-i-navbar-title-person'), ref: picture ? null : words, style: props.titleStrength != null ? { opacity: Number(props.titleStrength) } : null }, picture, picture ? h('span', { className: 'bae-i-navbar-title-words', ref: words }, props.title) : props.title) : null,
      h('span', { className: 'bae-i-navbar-trailing', ref: trailing }, props.trailing || null));
    return h('header', { className: 'bae-i-navbar', 'aria-hidden': props.behind || null }, bar,
      props.large && props.title ? h('h1', { className: 'bae-i-navbar-large' }, props.title) : null);
  }

  // The status bar a phone draws over every screen: the time, and the signal and battery, drawn plainly. `onfill` draws them white, for a screen on black such as the picture viewer.
  function iosStatusBar(props) {
    return h('div', { className: cx('bae-i-statusbar', props && props.onfill && 'bae-i-statusbar-onfill'), 'aria-hidden': true },
      h('span', { className: 'bae-i-statusbar-time' }, '9:41'),
      h('span', { className: 'bae-i-statusbar-icons' },
        h('span', { className: 'bae-i-statusbar-signal' }, h('i'), h('i'), h('i'), h('i')),
        h('span', { className: 'bae-i-statusbar-battery' }, h('i'))));
  }

  // A screen on an iPhone: the status bar, the navigation bar when the screen has a title, the screen's content, and the home indicator. `menu` ends the bar in a pull-down button that shows the screen's current choice, such as Everyone on History. `keyboard` draws the keyboard up and fits the screen above it, and `keyboard: 'plain'` draws it with no suggestion bar, as for a secure field. `scrolled` draws the content scrolled to its foot: the content's end sits above the home indicator and what overflows at the top is clipped under the bar. `dimmed` dims the whole screen, its bars, mini player, keyboard and home indicator included, under a long-pressed track row, which `IosTrackRow` raises over the dim with its menu. An `IosAlert` or `IosSheet` among the children draws over the whole screen, or, with the keyboard up, over the space above it.
  function IosScreen(props) {
    var split = iosOverlays(props.children);
    var trailing = props.trailing || (props.menu ? h(IosPullDownButton, null, props.menu) : null);
    var nav = props.title || props.back ? h(IosNavBar, { key: 'nav', title: props.title, large: props.large, back: props.back, backLabel: props.backLabel, trailing: trailing, behind: split.modal }) : null;
    var main = h('main', { key: 'main', className: cx('bae-i-main', props.scrolled ? 'bae-i-main-foot' : !props.keyboard && 'bae-i-main-home'), 'aria-hidden': split.modal }, split.content);
    return h('div', { className: cx('bae-i-screen', props.dimmed && 'bae-i-screen-dimmed'), style: { width: Number(props.width || 402), height: Number(props.height || 874) } },
      iosStatusBar(),
      props.keyboard
        ? h(React.Fragment, null, h('div', { className: 'bae-i-screen-above' }, nav, main, split.over.length ? iosAboveKeyboard(split.over) : null), h(IosKeyboard, { plain: props.keyboard === 'plain' }))
        : h(React.Fragment, null, nav, main, h('div', { className: 'bae-i-home bae-i-home-over', 'aria-hidden': true })),
      !props.keyboard && split.over.length ? split.over : null);
  }

  // The keyboard, drawn plainly at the 328 points iOS gives it: the suggestion bar above the letters, three rows of letters, and the bottom row with the space bar and return. `over` draws it over the screen's content instead of under it, as Search's keyboard covers the results; `plain` draws it with no suggestion bar, 302 points tall, as iOS shows it for a secure field or a field with autocorrection off, such as the restore code's; `digits` draws the number pad, 302 points tall, that a field of digits opens, such as a PIN's: three rows of three digits, then 0 with delete beside it.
  function IosKeyboard(props) {
    function key(label, kind, grow) {
      return h('span', { key: label, className: cx('bae-i-key', kind && 'bae-i-key-' + kind), style: grow ? { flex: grow } : null }, label);
    }
    function row(keys, inset) {
      return h('div', { className: cx('bae-i-keys-row', inset && 'bae-i-keys-row-inset') }, keys);
    }
    var letters = function (s) { return s.split('').map(function (c) { return key(c); }); };
    if (props.digits) return h('div', { className: cx('bae-i-keyboard bae-i-keyboard-digits', props.over && 'bae-i-keyboard-over'), 'aria-hidden': true },
      row(letters('123')), row(letters('456')), row(letters('789')),
      row([key('', 'blank'), key('0'), key('⌫', 'mod')]));
    return h('div', { className: cx('bae-i-keyboard bae-i-keyboard-letters', props.plain && 'bae-i-keyboard-plain', props.over && 'bae-i-keyboard-over'), 'aria-hidden': true },
      props.plain ? null : h('div', { className: 'bae-i-keyboard-bar' }, h('i'), h('i')),
      row(letters('qwertyuiop')),
      row(letters('asdfghjkl'), true),
      row([key('⇧', 'mod', 1.4)].concat(letters('zxcvbnm'), [key('⌫', 'mod', 1.4)])),
      row([key('123', 'mod', 2.4), key('space', null, 6), key('return', 'mod', 2.4)]));
  }

  // A section's title over its list, as iOS draws a prominent header, and the note under the list (`note`). `flush` drops the space around it, for a section inside something that sets its own, such as an IosStep.
  function IosSection(props) {
    return h('section', { className: cx('bae-i-section', props.flush && 'bae-i-section-flush') },
      props.title ? h('h2', { className: 'bae-i-section-title' }, props.title) : null,
      props.children,
      props.note ? h('p', { className: 'bae-i-section-note' }, props.note) : null);
  }

  // A list of rows inset from the screen's edges on the grouped background, with no line between rows.
  function IosList(props) {
    return h('div', { className: 'bae-i-list' }, props.children);
  }

  // One row of a list: `title`, a `subtitle` under it, a `value` at its end in secondary text, and a chevron when it opens a screen (`opens`). `action` draws the title in the accent, as a row that does something, and `destructive` in red. `tone` colours the subtitle, or the value when there is no subtitle. A control at the end, such as an `IosSwitch`, comes as the row's child. `icon` leads the row with an SF Symbol, and `avatar` with a person's picture (`avatarImage`) or the initials of the name it gives. `tag` puts a status chip after the title, as Invited on an invite's row. `button` makes the whole row one to tap with no chevron, as a library on the welcome screen; a control at its end, such as its More button, stays a button of its own beside the row's. `checked` ends the row in a checkmark in the accent, as the chosen row of a list of choices; the list's other rows have `checked` false and draw none. `wrapsValue` wraps a long value beside the title, which keeps its width.
  function IosRow(props) {
    var trail = kids(props.children);
    var tap = !!(props.opens || props.action || props.destructive || props.button || props.checked != null);
    var valueRef = useIosTruncatedTextWidth();
    var title = h('div', { className: cx('bae-i-row-title', props.action && 'bae-i-row-action', props.destructive && 'bae-i-row-destructive') }, props.title);
    var inner = [
      props.icon ? h('span', { key: 'i', className: 'bae-i-row-icon' }, iosGlyph(props.icon, 'icon-medium')) : null,
      props.avatar != null ? h('span', { key: 'a', className: 'bae-i-row-lead' }, h(Avatar, { name: props.avatar, image: props.avatarImage, size: tokenPoints('size-row-artwork-ios') })) : null,
      h('div', { key: 'l', className: 'bae-i-row-lines' },
        props.tag ? h('div', { className: 'bae-i-row-tagged-title' }, title, h(StatusChip, { ios: true }, props.tag)) : title,
        props.subtitle ? h('div', { className: cx('bae-i-row-subtitle', props.tone && 'bae-tone-' + props.tone) }, props.subtitle) : null),
      props.value != null ? h('span', { key: 'v', className: cx('bae-i-row-value', props.tone && !props.subtitle && 'bae-tone-' + props.tone), ref: valueRef }, props.value) : null,
      props.checked ? h('span', { key: 'c', className: 'bae-i-row-check', 'aria-hidden': true }, iosGlyph('checkmark', 'icon-medium')) : null,
      props.opens ? h('span', { key: 'o', className: 'bae-i-row-chevron', 'aria-hidden': true }, iosGlyph('forward', 'icon-small')) : null];
    var cls = cx('bae-i-row', props.subtitle && 'bae-i-row-two', props.avatar != null && 'bae-i-row-avatar', props.off && 'bae-i-row-off', props.wrapsValue && 'bae-i-row-wraps-value');
    var state = { 'aria-selected': props.checked != null ? !!props.checked : null, 'aria-disabled': props.off ? true : null };
    // A row with a control at its end is two things, as the app draws it: the row's own button, and the control beside it.
    if (tap && trail.length) {
      return h('div', { className: cls, 'aria-disabled': state['aria-disabled'] },
        h('div', Object.assign({ className: 'bae-i-row-tap', role: 'button' }, state), inner),
        h('span', { className: 'bae-i-row-trail' }, trail));
    }
    return h('div', Object.assign({ className: cls, role: tap ? 'button' : null }, state), inner, trail.length ? h('span', { className: 'bae-i-row-trail' }, trail) : null);
  }

  // A button: `filled` (the default), a capsule in the accent for a screen's one primary action; `neutral`, words in the text colour, for a secondary action beside a button with colour; `plain`, the accent's words alone, with no coloured button beside it; `tinted`, the accent on its tint, for an action that stands alone. `destructive` draws its words in red, on danger's tint unless plain, `large` at a field's height across its space, `off` dimmed.
  function IosButton(props) {
    var kind = props.kind || 'filled';
    return h('button', { type: 'button', disabled: !!props.off, 'aria-label': props.name,
      className: cx('bae-i-btn', 'bae-i-btn-' + (kind === 'neutral' ? 'plain' : kind), kind === 'neutral' && 'bae-i-btn-neutral', props.large && 'bae-i-btn-large', props.destructive && 'bae-i-btn-destructive') },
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

  // A text field as a row of a list: its `value`, or its `placeholder` in tertiary text; `focused` draws the caret after the value, or before the placeholder. `title` names the field at the row's start, as a form row does, in a column 120 points wide, or `titleWidth` for a set of fields whose longest title needs more. `secret` draws the value as dots, `code` draws a restore code or invite in monospaced groups of four over several lines, and `off` draws the field turned off: it takes no typing, and its value looks the same.
  // As the app's field, the row is no control: the textbox is the text area alone, which the title names; the title itself is hidden from readers, and the placeholder is drawing only, named as aria-placeholder, so the field's value is what's typed.
  function IosTextField(props) {
    var empty = props.value == null || props.value === '';
    var shown = empty ? h('span', { className: 'bae-i-field-placeholder', 'aria-hidden': true }, props.placeholder)
      : props.secret ? h('span', { className: 'bae-i-field-secret' }, '\u2022'.repeat(String(props.value).length))
      : props.code ? groupCode(props.value) : props.value;
    return h('div', { className: cx('bae-i-field', props.focused && 'bae-i-field-focused', props.code && 'bae-i-field-code') },
      props.title ? h('span', { className: 'bae-i-field-title', 'aria-hidden': true, style: props.titleWidth ? { width: Number(props.titleWidth) } : null }, props.title) : null,
      h('span', { className: 'bae-i-field-text', role: 'textbox', 'aria-label': props.title || props.label || props.placeholder,
        style: props.textIndent != null ? { textIndent: Number(props.textIndent) } : null,
        'aria-placeholder': props.placeholder || null, 'aria-multiline': props.code ? true : null, 'aria-disabled': props.off ? true : null },
        props.focused && empty ? h('span', { className: 'bae-i-field-caret bae-i-field-caret-first', 'aria-hidden': true }) : null,
        shown,
        props.focused && !empty ? h('span', { className: 'bae-i-field-caret', 'aria-hidden': true }) : null));
  }

  // An alert in the middle of the screen over a dimmed screen: its `title`, the `message` under it, any content (the children) under the message, and its buttons: two are side by side when the words of each fit on one line there and stacked otherwise, the second on top, and more are stacked in their order. The page lists stacked buttons in the order they show, so they read in that order. Each button is `{ label, preferred, destructive }`: `preferred` draws in the accent and bold, `destructive` in red, and every other button in the text colour. In an alert too tall for the screen, the title, the message and the content scroll together, and the buttons stay under them; the drawing shows the alert as it opens.
  function IosAlert(props) {
    var buttons = props.buttons || [];
    var row = React.useRef(null), wrappedState = React.useState(false), fontsReady = React.useState(false);
    var wrapped = wrappedState[0], stacked = buttons.length > 2 || wrapped;
    // Measured again in the page's own fonts, from the side-by-side pair.
    useFontsReady(function () {
      fontsReady[1](true);
      wrappedState[1](false);
    });
    // The row wraps a pair whose words don't fit side by side, and the pair then stacks with the second first.
    React.useLayoutEffect(function () {
      var laid = row.current.children;
      if (!stacked && laid.length === 2 && laid[1].offsetTop > laid[0].offsetTop) wrappedState[1](true);
    });
    return h('div', { className: 'bae-i-scrim bae-i-scrim-alert' },
      h('div', { role: 'alertdialog', 'aria-label': props.title, className: 'bae-i-alert' },
        h('div', { className: 'bae-i-alert-words' },
          h('div', { className: 'bae-i-alert-title' }, props.title),
          props.message ? h('div', { className: 'bae-i-alert-message' }, props.message) : null,
          props.children),
        h('div', { ref: row, className: cx('bae-i-alert-buttons', stacked ? 'bae-i-alert-buttons-stacked' : 'bae-i-alert-buttons-row') }, (wrapped ? buttons.slice().reverse() : buttons).map(function (b, i) {
          return h('button', { key: i, type: 'button', className: cx('bae-i-alert-btn', b.preferred && 'bae-i-alert-btn-preferred', b.destructive && 'bae-i-alert-btn-destructive') }, b.label);
        }))));
  }

  // A sheet from the foot of the screen over a dimmed screen, with its grabber, its `title` between Cancel and its action (`action`), and its content. A sheet with a `height` stops that far up the screen; one with none is full height, from under the status bar to the screen's foot and sides. iOS lays a partial-height sheet out as wide as the screen and draws it scaled into the width it floats at, so its grabber, bar and content draw at 386/402 of their size; a full-height sheet draws at its own size. A sheet that only shows something has `done`: Done at the end and no Cancel. `dimmed` dims the sheet under a long-pressed track row in it, which `IosTrackRow` raises over the dim with its menu.
  function IosSheet(props) {
    var full = !props.height;
    return h('div', { className: cx('bae-i-scrim bae-i-scrim-sheet', full && 'bae-i-scrim-sheet-full', props.aboveKeyboard && 'bae-i-scrim-sheet-above') },
      h('div', { role: 'dialog', 'aria-label': props.title, className: cx('bae-i-sheet', full && 'bae-i-sheet-full', props.dimmed && 'bae-i-sheet-dimmed'), style: full ? null : { height: Number(props.height) } },
        h('div', { className: cx('bae-i-sheet-body', !full && 'bae-i-sheet-body-scaled') },
          h('div', { className: 'bae-i-sheet-grabber', 'aria-hidden': true }),
          h('div', { className: 'bae-i-sheet-bar' },
            props.done ? h('span') : h('button', { type: 'button', className: 'bae-i-sheet-cancel' }, props.cancel || 'Cancel'),
            h('h2', { className: 'bae-i-sheet-title' }, props.title),
            props.done ? h('button', { type: 'button', className: 'bae-i-sheet-action' }, 'Done')
              : props.action ? h('button', { type: 'button', className: 'bae-i-sheet-action', disabled: !!props.actionOff }, props.action) : h('span')),
          h('div', { className: 'bae-i-sheet-content' }, props.children))));
  }

  // A step of a flow that fills the screen: its `title` and the `text` under it, centred in the space, over its content (the children); `top` sets them at the top, aligned to the start.
  function IosStep(props) {
    return h('div', { className: cx('bae-i-step', props.top && 'bae-i-step-top') },
      h('div', { className: 'bae-i-step-head' },
        h('h2', { className: 'bae-i-step-title' }, props.title),
        props.text ? h('p', { className: 'bae-i-step-text' }, props.text) : null),
      props.children);
  }

  // A line of secondary text under a screen's content, in from the list's text edge.
  function IosNote(props) {
    return h('div', { className: 'bae-i-note' }, props.children);
  }

  // A pull-down menu, as iOS 26 opens one over the button that opens it: rounded, on the elevated fill, 250 points wide at least, an `IosMenuItem` per line, `title` draws it as the submenu iOS shows in place of its parent, under the parent line's words. `top` (or `bottom`, for a menu that opens upward from a button near the screen's foot) and `right` (or `left`) place it in the screen. `context` draws the menu a long press opens, as iOS draws a context menu, with less space above the first line and below the last; its lines take `IosMenuItem`'s `context`.
  function IosMenu(props) {
    var style = props.bottom != null ? { position: 'absolute', bottom: Number(props.bottom) } : { position: 'absolute', top: props.top != null ? Number(props.top) : 44 };
    if (props.left != null) style.left = Number(props.left); else style.right = Number(props.right != null ? props.right : 16);
    return h('div', { className: cx('bae-i-menu', props.context && 'bae-i-menu-context'), role: 'menu', style: style },
      props.title ? h('div', { className: 'bae-i-menu-title' }, props.title) : null,
      props.children);
  }
  // One line of an IosMenu: its words, with an SF Symbol (`icon`) before them; `destructive` in red, `check` with a checkmark before the icon and the words (false keeps its space), `divider` the space with a hairline between groups, `heading` a group's caption in secondary text (You · Ana hearted it), `opens` a chevron after the words for a line that opens a submenu, `label` the name readers hear for a line whose words are a drawing, such as stars, `pressed` the fill under the line a finger presses, `context` the line of a context menu, its words nearer the menu's side.
  function IosMenuItem(props) {
    if (props.divider) return h('div', { className: 'bae-i-menu-divider', role: 'separator' });
    if (props.heading) return h('div', { className: 'bae-i-menu-heading' }, props.children);
    return h('div', { className: cx('bae-i-menu-item', props.context && 'bae-i-menu-item-context', props.destructive && 'bae-i-menu-item-destructive', props.pressed && 'bae-i-menu-item-pressed'), role: 'button', 'aria-label': props.label || null, 'aria-selected': props.check != null ? !!props.check : null },
      props.check != null ? h('span', { className: 'bae-i-menu-check', style: { opacity: props.check ? 1 : 0 } }, iosGlyph('checkmark', 'icon-small')) : null,
      props.icon ? h('span', { className: 'bae-i-menu-icon' }, iosGlyph(props.icon, 'icon-medium')) : null,
      h('span', { className: 'bae-i-menu-words', 'aria-hidden': props.label ? true : null }, props.children),
      props.opens ? h('span', { className: 'bae-i-menu-chevron', 'aria-hidden': true }, iosGlyph('forward', 'icon-small')) : null);
  }

  // An open menu is presented modally: VoiceOver reaches only the menu, so everything else on the page is hidden from readers while the menu in `ref`'s element is open.
  function useModalMenu(ref, open) {
    React.useLayoutEffect(function () {
      var menu = ref.current && ref.current.querySelector('[role=menu]');
      if (!open || !menu) return undefined;
      var hidden = [];
      // A preview draws several rows on one page, so the climb stops in the row's own cell.
      for (var node = menu; node && node !== document.body && node.parentNode; node = node.parentNode) {
        var parent = node.parentNode, current = node;
        Array.prototype.forEach.call(parent.children, function (sibling) {
          if (sibling !== current && sibling.tagName !== 'SCRIPT' && sibling.tagName !== 'STYLE' && !sibling.hasAttribute('aria-hidden')) { sibling.setAttribute('aria-hidden', 'true'); hidden.push(sibling); }
        });
        if (parent.classList && parent.classList.contains('bae-preview-cell')) break;
      }
      return function () { hidden.forEach(function (el) { el.removeAttribute('aria-hidden'); }); };
    }, [open]);
  }

  // A row's ellipsis button in the accent, and its menu under it when `open`: `items` as words joined by commas, `-` for a divider. `off` dims it while none of its actions can run. `place` positions the open menu where iOS opens it elsewhere than under the button, as `IosMenu` takes it. VoiceOver names it More, or `label` where several show at once, such as Options for Home music on each row of a list.
  function IosMoreMenu(props) {
    var menuRef = React.useRef(null);
    useModalMenu(menuRef, props.open);
    var btn = h('button', { type: 'button', className: 'bae-i-more', 'aria-label': props.label || 'More', 'aria-haspopup': 'menu', disabled: !!props.off }, iosGlyph('ellipsis', 'icon-large'));
    if (!props.open) return btn;
    return h('span', { className: 'bae-i-moremenu', ref: menuRef }, btn, h(IosMenu, props.place || { top: 36, right: 0 }, list(props.items).map(function (t, i) {
      return t === '-' ? h(IosMenuItem, { key: i, divider: true }) : h(IosMenuItem, { key: i }, t);
    })));
  }

  // A destructive choice, as iOS asks it: a popover pointing at the control that asked, with its `title` and `message` over a pill for each button and no Cancel, since a tap outside closes it. The screen under it stays undimmed. `arrow` says which way the popover's tip points: `down` at a control under it, or `right` at a control at the screen's end. `x` and `y` are the tip on the screen. A popover beside its control centres on the tip, unless `top` gives the top iOS moves it down to, under the status bar, where the tip starts at the popover's top corner.
  function IosConfirmationDialog(props) {
    var arrow = props.arrow || 'down';
    var x = Number(props.x == null ? 201 : props.x);
    var y = Number(props.y == null ? 320 : props.y);
    var top = props.top == null ? null : Number(props.top);
    var place = arrow === 'right'
      ? (top == null
        ? { right: 'calc(100% - ' + (x - 13) + 'px)', top: y, transform: 'translateY(-50%)' }
        : { right: 'calc(100% - ' + (x - 13) + 'px)', top: top, '--bae-i-confirm-tip': (y - top) + 'px' })
      : { left: x - 120, bottom: 'calc(100% - ' + (y - 13) + 'px)' };
    return h('div', { className: 'bae-i-confirm-layer' },
      h('div', { role: 'alertdialog', 'aria-label': props.title, className: cx('bae-i-confirm', 'bae-i-confirm-' + arrow, arrow === 'right' && top != null && 'bae-i-confirm-corner'), style: place },
        props.title ? h('div', { className: 'bae-i-confirm-title' }, props.title) : null,
        props.message ? h('div', { className: 'bae-i-confirm-message' }, props.message) : null,
        h('div', { className: 'bae-i-confirm-buttons' }, (props.buttons || []).map(function (b, i) {
          return h('button', { key: i, type: 'button', className: cx('bae-i-confirm-btn', b.destructive && 'bae-i-confirm-btn-destructive') }, b.label);
        }))));
  }
  IosAlert.iosOverlay = true;
  IosSheet.iosOverlay = true;
  IosConfirmationDialog.iosOverlay = true;
