  // ---- macOS ----
  // The Mac app's components are also the Windows and Linux app's (Gpui…, in gpui/): that app is a port of the Mac app, and draws each component as the Mac app does except where Windows and Linux differ. Each desktop file makes its components once for each platform (desktopControls, desktopLibrary and the rest), and each draws the platform's own components as P.<Name>.
  // What sets the platforms apart: `glyphs`, the Glyph set (SF Symbols on macOS, Material Symbols on Windows and Linux, since Apple licenses SF Symbols for its own platforms only); `appIcon`, the platform whose icon the alert shows, and `alertIconSize`, that icon's size in points; `sheetClass`, the system or in-window sheet style; `face`, the class on each component's root that sets its text face (none on macOS, whose styles draw SF); `windowControls`, the traffic lights at the window's top left (`lights`) or the app's own window buttons at the title bar's right (`buttons`); `passwordAutoFill`, whether the system offers saved passwords under an empty field; `qrCodes`, the QR symbols the app's encoder makes (MAC_QR or GPUI_QR); `movesWordDown`, whether the system's text moves a word down to a short last word (MacWrappedText); `noticesDiscogsPictures`, whether the cover gallery and the lightbox show Discogs' data notice beside its pictures; `everyHeadingIsAButton`, whether a table heading that sorts nothing is still a button, as AppKit's header cells are; `widensTallAlert`, whether an alert with a message too tall to show whole takes a wider layout with the icon beside the words, as NSAlert's does; `middleCutStart`, the share of the room beside the ellipsis that a file name cut in the middle gives its start, where GPUI's text divides the room rather than the characters.
  var MAC = { glyphs: 'mac', localDevice: 'This Mac', revealFolder: 'Reveal in Finder', addedPicture: 'From this Mac', appIcon: 'macos', alertIconSize: 52, sheetClass: 'bae-m-scrim-sheet', face: null, windowControls: 'lights', passwordAutoFill: true, movesWordDown: true, everyHeadingIsAButton: true, widensTallAlert: true, noticesDiscogsPictures: true };
  Object.assign(MAC, {
    deviceName: 'this Mac',
    cameraDenied: 'Camera access is off. Turn it on in System Settings.',
    cameraUnavailable: 'No camera available.',
    selectedPaneChip: 'on-accent'
  });
  // <el> with the face class on each host element at its root, or at a fragment's: a component's own root, so the face reaches its parts and never a component that another passes in.
  function withFace(el, face) {
    if (!el || typeof el !== 'object') return el;
    if (el.type === React.Fragment) return React.cloneElement(el, null, React.Children.map(el.props.children, function (c) { return withFace(c, face); }));
    if (typeof el.type !== 'string') return el;
    return React.cloneElement(el, { className: cx(face, el.props.className) });
  }
  // Sets each of <parts> on the platform P as P.<Name>, drawn with the platform's face on its root.
  function desktopParts(P, parts) {
    Object.keys(parts).forEach(function (name) {
      var draw = parts[name];
      P[name] = P.face ? function (props) { return withFace(draw(props), P.face); } : draw;
    });
  }
  // A still caret follows the advance of the field's value at the field's text style.
  function gpuiFieldWithCaret(input, value, boxed) {
    return h('span', { className: cx('bae-g-field-with-caret', boxed && 'bae-g-field-with-caret-boxed') },
      input,
      h('span', { className: 'bae-g-field-caret-line', 'aria-hidden': true },
        h('span', { className: 'bae-g-field-caret-value' }, value)));
  }
  // `text` with each paragraph's lines broken as SwiftUI's Text breaks them on macOS (NSParagraphStyle's `pushOut` line break strategy): when a paragraph takes exactly two lines and the second is one word of at most 10 characters, punctuation included, the word before moves down to it. Measured on macOS 27.2: longer last words and paragraphs of three or more lines keep the word alone, at each width and type size.
  function MacWrappedText(props) {
    var words = React.useRef(null);
    React.useLayoutEffect(function () {
      var measure = function () {
        var node = words.current.firstChild, range = document.createRange(), broken = props.text, start = 0;
        // Lines are counted with an ordinary space before the last word.
        node.data = props.text;
        var lineTops = function (from, to) {
          range.setStart(node, from);
          range.setEnd(node, to);
          return Array.from(new Set(Array.from(range.getClientRects(), function (r) { return r.top; })));
        };
        props.text.split('\n').forEach(function (paragraph) {
          var space = paragraph.lastIndexOf(' '), end = start + paragraph.length;
          if (space > 0 && paragraph.length - space - 1 <= 10) {
            var tops = lineTops(start, end);
            if (tops.length === 2 && lineTops(start + space + 1, end)[0] === tops[1]) broken = broken.slice(0, start + space) + '\u00a0' + broken.slice(start + space + 1);
          }
          start = end + 1;
        });
        node.data = broken;
      };
      measure();
      var observer = new ResizeObserver(measure);
      observer.observe(words.current.closest('div'));
      return function () { observer.disconnect(); };
    }, [props.text]);
    return h('span', { ref: words }, props.text);
  }
  // The controls that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopControls(P) {
    // `code`: a field for a restore code or an invite, typed or pasted: several lines tall, monospaced on the Mac, the code in groups of four as Settings shows it.
    function TextField(props) {
      var state = props.state || 'normal';
      var hidden = !!props.labelHidden;
      var bare = hidden || props.label == null;
      // `labelWidth: 'auto'`: a lone field sizes its label to its words, in any language, rather than to a column shared with other fields.
      var auto = props.labelWidth === 'auto';
      var lw = auto ? null : props.labelWidth != null ? Number(props.labelWidth) : 90;
      var isError = state === 'error';
      var line = isError ? props.error : props.note;
      // A hidden label names the field for screen readers. Pass an empty placeholder when the row already shows the label.
      var placeholder = props.placeholder != null ? props.placeholder : (hidden ? props.label : null);
      var focused = state === 'focused';
      var inputClass = cx('bae-m-input', props.tabular && 'bae-m-input-tabular',
        (focused || state === 'selected') && P.face);
      // `selected`: focused with its whole value selected, as AppKit selects a sheet's first field when the sheet opens, so typing replaces it. An input can't hold a selection that a still picture shows, so the field is a textbox drawn by hand, as a code field is.
      var selected = state === 'selected' && !props.code;
      // A typed secret draws as AppKit's secure field draws it: a 6-point dot for each character, 8.11 points apart. A browser's password box draws smaller dots closer together at every size, so the box's own dots are hidden and these are drawn over it, while the box still names the field and holds its value.
      var dots = props.secret && props.value && !selected && !props.code;
      // The code field draws its placeholder beside the caret and names it with aria-placeholder so it stays out of the value.
      var input = selected ? h('div', { role: 'textbox', 'aria-label': props.label, className: cx(inputClass, 'bae-m-input-focused', 'bae-m-input-selected') },
        h('span', { className: 'bae-m-selection' }, props.value || '')) : props.code ? h('div', { role: 'textbox', 'aria-multiline': true, 'aria-label': props.label, 'aria-placeholder': placeholder || null,
        className: cx(inputClass, 'bae-m-codetext', focused && 'bae-m-input-focused', isError && 'bae-m-input-error') },
        props.value ? [groupCode(props.value), focused && P.face ? h('span', { key: 'caret', className: 'bae-m-caret bae-g-codetext-caret', 'aria-hidden': true }) : null] : [focused ? h('span', { key: 'caret', className: 'bae-m-caret', 'aria-hidden': true }) : null,
          h('span', { key: 'hint', className: 'bae-m-codetext-placeholder', 'aria-hidden': true }, placeholder)]) : h('input', {
        className: cx(inputClass, dots && 'bae-m-input-dotted', focused && 'bae-m-input-focused', isError && 'bae-m-input-error'),
        id: props.inputId, type: props.secret ? 'password' : 'text',
        defaultValue: props.value || '',
        placeholder: placeholder,
        'aria-label': props.label,
        disabled: state === 'off',
        spellCheck: false
      });
      // A secret's still caret follows its dots, so their row draws it.
      if (dots) input = h('span', { className: 'bae-m-secret' }, input,
        h('span', { className: 'bae-m-secret-dots', 'aria-hidden': true }, Array.from(props.value, function (_, i) { return h('span', { key: i, className: 'bae-m-secret-dot' }); }),
          P.face && focused ? h('span', { className: 'bae-g-secret-caret' }) : null));
      if (P.face && focused && !props.code && !dots) input = gpuiFieldWithCaret(input, props.value, true);
      // A secret field that has focus and holds nothing shows macOS's AutoFill button under it, which opens the Mac's saved passwords. macOS draws the button, so readers skip the drawing.
      if (P.passwordAutoFill && props.secret && !props.value && state === 'focused' && !props.code) input = h('span', { className: 'bae-m-secret' }, input,
        h('span', { className: 'bae-m-autofill', 'aria-hidden': true }, 'Passwords\u2026'));
      return h('div', { className: cx('bae-m-field', auto && !bare && 'bae-m-field-auto', state === 'off' && 'bae-off') },
        h('div', { className: 'bae-m-field-line' },
          bare ? null : h('span', { className: 'bae-m-field-label', style: auto ? null : { width: lw } }, props.label),
          input,
          props.children),
        line ? h('div', { className: 'bae-m-field-note', style: auto ? null : { marginLeft: bare ? 0 : lw + 12 } }, isError ? h(P.ErrorLine, null, line) : line) : null);
    }
    // A port number: a field five digits wide that takes digits only, its label hidden (the row says Port). `state`: normal, focused, error, off. What's wrong with it goes on the row's second line, not under the field.
    function PortField(props) {
      return h('div', { className: 'bae-m-portfield' }, h(P.TextField, { label: props.label || 'Port', labelHidden: true, placeholder: '', tabular: true, value: props.value, state: props.state }));
    }
    // A code the person reads off a receiver's screen and types: one box per digit (`digits`, which core states). The field rings the box where the next digit goes while the field is `focused`, and shows each digit as the person types it. `state`: normal, focused, error, off. What's wrong goes under the boxes, in red. `selected`, with `error`: the field has the keyboard again with the refused digits selected, so typing replaces them; the red boxes draw neither a ring nor the selection, as the app's hidden editor draws nothing, so only the marks for the shots' check say so.
    function PinField(props) {
      var state = props.state || 'normal';
      var n = props.digits || 4;
      var value = String(props.value || '');
      var isError = state === 'error';
      var selected = isError && !!props.selected;
      var focused = state === 'focused';
      var cells = [];
      for (var i = 0; i < n; i++) {
        cells.push(h('span', { key: i, className: cx('bae-m-pin-cell', focused && i === Math.min(value.length, n - 1) && 'bae-m-pin-cell-focused', isError && 'bae-m-pin-cell-error') }, value.charAt(i)));
      }
      return h('div', { className: cx('bae-m-pin', state === 'off' && 'bae-off') },
        h('div', { role: 'textbox', 'aria-label': props.label || 'PIN', 'aria-disabled': state === 'off' ? true : null, className: cx('bae-m-pin-cells', (focused || selected) && P.face, (selected || (focused && P.face)) && 'bae-m-pin-focused', selected && 'bae-m-pin-selected') }, cells),
        isError && props.error ? h(P.ErrorLine, null, props.error) : null);
    }
    // A labelled control in a sheet's form: the label above the control and its note under it, all on the form's one left edge (`label`, `note`; the control is the child).
    // The control takes the field's label as its name, as VoiceOver reads it, and draws no label of its own: a text field's label is hidden, a segmented control names its group.
    function FormField(props) {
      var named = kids(props.children).map(function (c) { var p = inner(c); return p && typeof p.type === 'function' ? rewrap(c, React.cloneElement(p, { label: props.label, labelHidden: true })) : c; });
      return h('div', { className: 'bae-m-formfield' }, h('span', { className: 'bae-m-formfield-label' }, props.label), named, props.note ? h('div', { className: 'bae-m-formfield-note' }, props.note) : null);
    }
    // One value of a file name pattern, as macOS's token field draws it: the accent colour, its words in the field's font, small corners, no ×.
    function Token(props) { return h('span', { className: 'bae-m-token' }, props.children); }
    // One text, `text`, its lines broken as the platform breaks them (`movesWordDown`). Its parent is the block that wraps it.
    var WrappedText = P.movesWordDown ? MacWrappedText : function (props) { return props.text; };
    // A red line under a field that says what is wrong with what the person typed, on the field's leading edge.
    function ErrorLine(props) { return h('div', { className: 'bae-m-errorline' }, h(P.WrappedText, { text: props.children })); }
    // The round back button before a page's heading, named for where it goes back to (`to`): a Settings page under another, a person's or a work's page in the Library's heading, a playlist open in the side pane.
    function BackButton(props) {
      return h('button', { type: 'button', className: 'bae-m-back', 'aria-label': 'Back to ' + props.to },
        h(Glyph, { set: P.glyphs, name: 'down', point: 'backward', size: 'small' }));
    }
    // The row piece every Mac row with a leading icon is built from: `lead` in the leading column (size-lead wide, centred on the first line, kept even when empty so the text edge holds), the content, then `trail`. It has no inset of its own: the row it sits in places it.
    function Item(props) {
      var trail = kids(props.trail);
      // `centerLead`, `centerTrail`: the lead or the trail sits at the middle of the body's lines, not on its first line. `startLead`: the lead sits at the column's left edge, not its centre, so a link's mark lines up with the column's edge. `wide`: the content starts 10px (`space-group` less `space-line`) after the lead, not `space-related`.
      return h('div', { className: cx('bae-m-item', props.centerLead && 'bae-m-item-center-lead', props.centerTrail && 'bae-m-item-center-trail', props.wide && 'bae-m-item-wide', props.startLead && 'bae-m-item-start-lead') }, h('span', { className: 'bae-m-item-lead' }, props.lead), h('div', { className: 'bae-m-item-body' }, props.children), trail.length ? h('span', { className: 'bae-m-item-trail' }, trail) : null);
    }
    function Button(props) {
      var kind = props.kind || 'secondary';
      var rest = {
        type: 'button',
        disabled: !!props.off,
        // `menu`: the button opens a menu (SwiftUI's `Menu` styled as a button), which macOS reads as a pop-up button.
        'aria-haspopup': props.menu ? 'menu' : null,
        onClick: props.onClick,
        // `stage`: on the image viewer's stage, dark in both modes, the button draws in dark mode's colours, its own fill and edge included.
        'data-theme': props.stage ? 'dark' : null,
        className: cx('bae-m-btn', 'bae-m-btn-' + kind, props.size && props.size !== 'regular' && 'bae-m-btn-' + props.size, props.destructive && 'bae-m-btn-destructive', props.muted && 'bae-m-btn-muted', props.stage && 'bae-m-btn-stage', props.neutral && 'bae-m-btn-neutral', props.tinted && 'bae-m-btn-tinted', props.fitted && 'bae-m-btn-fitted', props.focused && P.face && 'bae-m-btn-focused')
      };
      if (kind === 'icon') {
        var icon = props.icon || 'copy';
        rest['aria-label'] = props.label || icon;
        return h('button', rest, h(Glyph, { set: P.glyphs, name: icon === 'check' ? 'checkmark' : 'copy', weight: icon === 'check' ? 'semibold' : null, size: 'small' }));
      }
      // `label` beside words names a button whose words don't say what it does, such as the ⋯ that opens the Metadata menu.
      if (props.children != null && props.label != null) rest['aria-label'] = props.label;
      var content = props.children != null ? props.children : props.label;
      return h('button', rest, props.labelTowardStart ? h('span', { className: 'bae-m-btn-label-start' }, content) : content);
    }
    function SegmentedControl(props) {
      var options = list(props.options);
      // `off` dims the whole control while none of its options can be chosen.
      // `label` names the group, as VoiceOver reads it.
      return h('span', { className: cx('bae-m-segmented', props.off && 'bae-off'), role: 'radiogroup', 'aria-label': props.label || null, 'aria-disabled': props.off ? true : null },
        options.map(function (o, index) {
          var icon = props.segmentIcon;
          var marked = icon && icon.index === index;
          return h('span', { key: o, role: 'radio', 'aria-checked': o === props.selected, 'aria-disabled': P === GPUI && props.off ? true : null, className: cx('bae-m-segment', o === props.selected && 'bae-m-segment-on') },
            marked ? h(Glyph, { set: P.glyphs, name: icon.name, size: 'small' }) : null,
            marked ? h('span', null, o) : o);
        }));
    }
    var spinner = Spinner('bae-m', 16);
    function Menu(props) {
      // The Windows and Linux app draws its menus inside its window, so a menu there is at most as tall as the window leaves it. macOS draws a menu in a panel of its own.
      return h('div', { className: 'bae-m-menu', role: 'menu' }, P === GPUI ? h('div', { className: 'bae-g-menu-lines' }, props.children) : props.children);
    }
    // `divider`: a line between groups of items, as NSMenu's separator item. `off`: an item that can't be chosen now, greyed, as NSMenu disables one.
    // One line of a MacMenu: an item (checked, highlighted, off), a `heading` over a group of items, a `divider`, or a `submenu`, whose › opens more items and which may carry an `accessory` before the ›: `problem` (a red ! in a circle, for a folder whose scan failed or that bae is not watching), `scanning` (a spinner) or `network` (SF Symbols' network), with `help` as its hover text. `shortcut`: the keys that do the same as picking the item, at the line's end, as a menu bar's menu shows them.
    function MenuItem(props) {
      if (props.divider) return h('div', { className: 'bae-m-menu-sep', role: 'separator' });
      if (props.heading) return h('div', { className: 'bae-m-menu-heading', role: 'presentation' }, props.children);
      var on = props.highlighted && !props.off;
      var accessory = props.submenu && props.accessory ? h('span', { className: cx('bae-m-menu-accessory', !on && props.accessory === 'problem' && 'bae-m-menu-accessory-problem') },
        props.accessory === 'problem' ? h(Glyph, { set: P.glyphs, name: 'warning', weight: 'medium', size: 'small' })
          : props.accessory === 'scanning' ? h(P.Spinner, { size: 11 })
          : h(Glyph, { set: P.glyphs, name: 'network', size: 'small' })) : null;
      return h('div', { className: cx('bae-m-menu-item', on && 'bae-m-menu-item-on', props.off && 'bae-m-menu-item-off'), role: props.submenu ? 'menuitem' : 'menuitemradio', 'aria-checked': props.submenu ? null : !!props.checked, 'aria-haspopup': props.submenu ? 'menu' : null, 'aria-disabled': props.off ? true : null, title: props.help || null },
        h('span', { className: 'bae-m-menu-check', 'aria-hidden': true }, props.checked ? h(Glyph, { set: P.glyphs, name: 'checkmark', size: 'chip' }) : null),
        props.children,
        props.shortcut ? h('span', { className: 'bae-m-menu-trail bae-m-menu-keys' }, props.shortcut) : null,
        props.submenu ? h('span', { className: 'bae-m-menu-trail' }, accessory,
          h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'badge', weight: 'bold' })) : null);
    }
    function radioDot(checked) {
      return h('span', { className: cx('bae-m-radio-dot', checked && 'bae-m-radio-dot-on'), 'aria-hidden': true });
    }
    // A choice drawn as pictures, as macOS draws Light and Dark: each option's picture (the children, one per option, in order) over a radio and the option's name. The chosen picture has the accent ring. `options` names the options, `selected` the chosen one, `label` the group for VoiceOver.
    function PictureChoice(props) {
      var options = list(props.options);
      var pics = kids(props.children);
      return h('div', { className: 'bae-m-picchoice', role: 'radiogroup', 'aria-label': props.label || null },
        options.map(function (o, i) {
          var on = o === props.selected;
          return h('div', { key: o, role: 'radio', 'aria-checked': on, className: cx('bae-m-picchoice-opt', on && 'bae-m-picchoice-on') },
            h('div', { className: 'bae-m-picchoice-pic' }, pics[i] || null),
            h('span', { className: 'bae-m-picchoice-name' },
              radioDot(on), o));
        }));
    }
    function Radio(props) {
      return h('div', { className: 'bae-m-row bae-m-radio', role: 'radio', 'aria-checked': !!props.checked, onClick: props.onClick },
        radioDot(props.checked),
        h('span', { className: 'bae-m-row-label' },
          props.label,
          props.note ? h('span', { className: 'bae-m-row-note' }, props.note) : null));
    }
    // The system stepper: a small rounded box of an up and a down arrow beside a count, named by what it counts (`label`).
    // macOS reads it as one stepper with that label, its arrows part of the control as a scroll bar's buttons are, so the arrows stay out of the reading order. `off`: the stepper and its arrows are disabled.
    function Stepper(props) {
      var off = !!props.off;
      // The count runs from 1 to 99; the arrow that would leave it is disabled.
      var count = Number(props.value);
      return h('span', { className: cx('bae-m-stepper', off && 'bae-off'), role: 'spinbutton', 'aria-label': props.label, 'aria-disabled': off || null },
        h('button', { type: 'button', className: 'bae-plainbtn', 'aria-hidden': true, tabIndex: -1, disabled: off || count >= 99 }, h(Glyph, { set: P.glyphs, name: 'down', size: 10, turn: 180 })),
        h('button', { type: 'button', className: 'bae-plainbtn', 'aria-hidden': true, tabIndex: -1, disabled: off || count <= 1 }, h(Glyph, { set: P.glyphs, name: 'down', size: 10 })));
    }
    function Switch(props) {
      var s = React.useState(!!props.on);
      var on = s[0];
      return h('button', { type: 'button', role: 'switch', 'aria-checked': on, 'aria-label': props.label, className: cx('bae-m-switch', on && 'bae-m-switch-on', props.off && 'bae-m-switch-off'), disabled: !!props.off, onClick: function () { s[1](!on); } },
        h('span', { className: 'bae-m-switch-knob' }));
    }
    var picker = accentPicker('bae-m-accents', true, false, true);
    function Section(props) {
      return h('section', { className: 'bae-m-section' },
        props.title ? h('div', { className: 'bae-m-section-title' }, props.title) : null,
        props.children);
    }
    function Box(props) {
      var list = kids(props.children);
      var out = divided(list);
      if (props.empty && list.length === 0) out.push(h('div', { key: 'e', className: 'bae-m-box-empty' }, props.empty));
      return h('div', { className: cx('bae-m-box', props.className) }, out);
    }
    // Text someone may want to paste elsewhere (an address, an id): selectable, with a copy button after it that shows while the pointer is over the text or the button has focus. `after`: words that follow the text but aren't copied (“(Wi-Fi)”), before the button. `hover` draws that state.
    function CopyText(props) {
      return h('span', { className: cx('bae-m-copytext', props.hover && 'bae-m-copytext-hover') },
        h('span', { className: 'bae-m-copytext-text' }, props.children != null ? props.children : props.text),
        props.after ? h('span', null, props.after) : null,
        h('button', { type: 'button', className: 'bae-m-copytext-btn', 'aria-label': props.label || 'Copy' }, h(Glyph, { set: P.glyphs, name: 'copy', size: 'small' })));
    }
    // A leading chevron opens the rows in its box. The embedded form opens content inside a box the caller provides.
    function Disclosure(props) {
      var state = React.useState(!!props.open);
      var embedded = props.embedded;
      var open = embedded ? !!props.open : state[0];
      var label = props.label || 'Advanced';
      var marker = embedded
        ? h(Glyph, { set: P.glyphs, name: 'down', size: 'badge', square: true, className: 'bae-m-tertiary', point: open ? null : 'forward' })
        : h('span', { className: 'bae-m-disclosure-lead' }, h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'small', turn: open ? 90 : 0, className: 'bae-m-disclosure-mark' }));
      var toggle = h('button', {
        type: 'button',
        className: embedded ? cx('bae-plainbtn', 'bae-m-disclosure-embedded', props.dimmed && 'bae-m-disclosure-dimmed') : 'bae-m-row bae-m-disclosure-toggle',
        'aria-label': embedded ? label : null,
        'aria-expanded': open,
        'aria-current': embedded && open ? 'true' : null,
        onClick: embedded ? props.onClick : function () { state[1](!open); }
      }, marker, embedded ? h('span', { className: 'bae-m-disclosure-label' }, label) : label,
      props.trailing ? h('span', { className: 'bae-m-disclosure-trailing' }, props.trailing) : null);
      return embedded
        ? h(React.Fragment, null, toggle, open ? props.children : null)
        : h(P.Box, { className: 'bae-m-disclosure' }, toggle, open ? props.children : null);
    }
    function Note(props) {
      return h('div', { className: 'bae-m-note' }, props.children);
    }
    // A window without the main app's toolbar, as in sheet and alert previews.
    function Window(props) {
      return h('div', { className: cx('bae-m-window bae-m-window-column', props.maximized && 'bae-g-window-maximized'), style: { width: props.width ? Number(props.width) : null, height: Number(props.height || 240) } },
        P.windowControls === 'lights' ? macLights() : windowButtons(P, false, props.maximized), props.children);
    }
    // NSAlert on the Mac and an in-window alert on Windows and Linux. Both centre the panel and put the default action first in a stack or last in a row.
    // A sheet below an alert supplies the dimming itself. The GPUI app draws some alerts `undimmed`.
    function Alert(props) {
      var text = React.useRef(null), row = React.useRef(null), stackState = React.useState(false), centredState = React.useState(false), wideState = React.useState(false);
      var extras = !!(props.details || props.suppress);
      var buttons = kids(props.children), stacked = stackState[0] || buttons.length > 2;
      // The wide alert's buttons sit side by side, each as wide as its label needs. Stacked, each still fills its row.
      var shown = wideState[0] && !stacked
        ? buttons.map(function (c) { return rewrap(c, React.cloneElement(inner(c), { fitted: true })); })
        : buttons;
      // Measured again in the page's own fonts, from the side-by-side pair; the state says so even to an alert whose pair never stacked, for its centring.
      var fontsReady = React.useState(false);
      useFontsReady(function () {
        fontsReady[1](true);
        stackState[1](false);
        wideState[1](false);
      });
      // Measured once laid out: a message cut off at its tallest widens the Mac's alert, a side-by-side button whose words overflow it stacks the pair, and a title and message of one line each centre the alert.
      React.useLayoutEffect(function () {
        var el = row.current, message = text.current && text.current.querySelector('.bae-m-alert-message');
        // The wide alert gives its buttons the room their labels need, so they are measured once it is wide.
        if (P.widensTallAlert && !wideState[0] && message && message.scrollHeight > message.clientHeight + 0.5) {
          wideState[1](true);
          return;
        }
        // A label wider than its button's room inside the insets stacks the buttons. A button's scrollWidth leaves out most of an overflow that it centres, so the label itself is measured.
        if (el && !stackState[0] && Array.prototype.some.call(el.querySelectorAll('button'), function (b) {
          var label = document.createRange(), style = getComputedStyle(b);
          label.selectNodeContents(b);
          return label.getBoundingClientRect().width > b.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight) + 0.5;
        })) stackState[1](true);
        var lines = text.current ? Array.prototype.every.call(text.current.children, function (line) { return line.getBoundingClientRect().height <= parseFloat(getComputedStyle(line).lineHeight) + 0.5; }) : false;
        var centred = !extras && lines;
        if (centred !== centredState[0]) centredState[1](centred);
      });
      var paragraphs = /\n\s*\n/.test(props.message || '');
      return h('div', { className: cx('bae-m-scrim bae-m-scrim-centred', P.sheetClass, (props.overSheet || props.undimmed) && 'bae-m-scrim-nested') },
        h('div', { role: 'alertdialog', 'aria-label': 'alert', className: cx('bae-m-face-sheet bae-m-alert', centredState[0] && 'bae-m-alert-centred', paragraphs && 'bae-m-alert-paragraphs', wideState[0] && 'bae-m-alert-wide') },
          // AppKit names the alert and its icon "alert". The 66-point image contains the icon's artwork and its shadow: AppKit draws the artwork's tile 52 points wide.
          h('div', { role: 'img', 'aria-label': 'alert', className: 'bae-m-alert-icon' }, h('div', { 'aria-hidden': true }, h(AppIcon, { platform: P.appIcon, size: P.alertIconSize, shadow: true }))),
          h('div', { ref: text, className: 'bae-m-alert-text' },
            h('div', { className: 'bae-m-alert-title' }, props.title),
            props.message ? h('div', { className: 'bae-m-alert-message' }, breakAfterSlashes(props.message)) : null,
            // The title says what the spinner waits on, so a screen reader reads no spinner.
            props.spinner ? h('div', { className: 'bae-m-alert-spinner', 'aria-hidden': true }, h(P.Spinner)) : null),
          props.details ? h('div', { className: 'bae-m-alert-extra bae-m-alert-details' }, h(P.ErrorDetails, { details: props.details })) : null,
          props.suppress ? h('div', { className: 'bae-m-alert-extra' }, h(P.Checkbox, { label: props.suppress, on: props.suppressOn, alert: true })) : null,
          // The buttons come default first and read in the order they show: side by side the default is on the right, stacked it is on top.
          h('div', { ref: row, className: cx('bae-m-alert-buttons', stacked && 'bae-m-alert-buttons-stacked') }, stacked ? shown : shown.slice().reverse())));
    }
    // The chosen value and the up-and-down chevrons.
    // `native` gives the save panel a filled button. AppKit supplies it on the Mac.
    // `open` draws its menu over the control, the chosen item on the button's line with its words over the value's,
    // `items` the choices in order ("-" for a line between groups), `chosen` the checked one when its words differ from the value, `highlighted` the one under the pointer.
    // A board whose window would crop the menu moves it as the app keeps a menu on screen: `menuInside` sets its right edge at the control's, `menuRight` how far that edge is from the control's where the app moves it elsewhere, `menuTop` its top against the control's.
    function PopUpButton(props) {
      var value = props.children != null ? props.children : props.value;
      var btn = h(P.PopUpFace, props, value);
      if (!props.open) return btn;
      var checked = props.chosen || String(value), items = list(props.items), chosen = items.indexOf(checked), seps = items.slice(0, Math.max(chosen, 0)).filter(function (t) { return t === '-'; }).length;
      var top = -(6 + (Math.max(chosen, 0) - seps) * 24 + seps * 11);
      return h('span', { className: cx('bae-m-popupbutton-open', props.native && 'bae-m-popupbutton-open-native') }, btn,
        h('div', { className: 'bae-m-popupbutton-menu', style: props.menuInside ? { top: props.menuTop != null ? Number(props.menuTop) : top, left: 'auto', right: props.menuRight != null ? Number(props.menuRight) : -6 } : { top: props.menuTop != null ? Number(props.menuTop) : top } }, h(P.Menu, null, items.map(function (t, i) {
          return t === '-' ? h(P.MenuItem, { key: i, divider: true }) : h(P.MenuItem, { key: i, checked: t === checked, highlighted: t === (props.highlighted || checked) }, t);
        }))));
    }
    // `label` names the pop-up by what it chooses (Import to, Album), as the app's Picker is named by its title, and the value it shows is its value.
    function PopUpFace(props) {
      var named = props.label != null ? { role: 'combobox', 'aria-label': props.label, 'aria-expanded': !!props.open } : { 'aria-haspopup': 'menu' };
      return h('button', Object.assign({ type: 'button', className: cx('bae-m-popupbutton', props.native && 'bae-m-popupbutton-native'), disabled: !!props.off, style: props.width ? { width: Number(props.width), justifyContent: 'space-between' } : null }, named),
        h('span', { className: 'bae-m-popupbutton-value' }, props.children),
        props.native
          ? h(Glyph, { set: P.glyphs, name: 'updown', size: 10 })
          : h('span', { className: 'bae-m-popupbutton-mark', 'aria-hidden': true }, h(Glyph, { set: P.glyphs, name: 'updown', size: 'badge' })));
    }
    // The overlay centres the sheet and dims the window. A nested sheet leaves that dimming in place and the sheet beneath it takes `dimmed`.
    // A fixed-height sheet gives the content its full face without padding.
    function Sheet(props) {
      var large = props.height != null;
      var panel = large
        ? h('div', { role: 'dialog', 'aria-label': props.title || null, className: cx('bae-m-face-sheet bae-m-sheet bae-m-sheet-large', props.dimmed && 'bae-m-sheet-dimmed'), style: { width: Number(props.width || 760), height: Number(props.height) } }, props.children)
        : h('div', { role: 'dialog', 'aria-label': props.title, className: cx('bae-m-face-sheet bae-m-sheet', props.dimmed && 'bae-m-sheet-dimmed'), style: { width: Number(props.width || 460) } },
          props.title ? h('div', { className: 'bae-m-sheet-title' }, props.title) : null,
          // `message`: the sheet's line under its title, in secondary text, as an alert's message sits under its title.
          h('div', { className: 'bae-m-sheet-body' }, props.message ? h('div', { className: 'bae-m-sheet-message' }, props.message) : null, props.children));
      if (!props.overlay) return panel;
      return h('div', { className: cx('bae-m-scrim bae-m-scrim-centred', P.sheetClass, props.nested && 'bae-m-scrim-nested') }, panel);
    }
    // `split` sets the first child apart on the left, or the first `split` children when it is a number, in their own box so a wrapper around them can't swallow the spacing.
    function SheetFooter(props) {
      var list = kids(props.children);
      var lead = props.split === true || props.split === 'true' ? 1 : Number(props.split) || 0;
      if (!lead || list.length <= lead) return h('div', { className: 'bae-m-sheet-footer' }, list);
      return h('div', { className: 'bae-m-sheet-footer' },
        h('div', { className: 'bae-m-sheet-footer-lead' }, list.slice(0, lead)), list.slice(lead));
    }
    // An ⓘ after a row's name, for what the name can't say in a word: what Discogs is, say. Clicking it opens a popover with `text` (a board draws the open popover with MacPopover, since a box crops what spills out of it).
    function InfoTip(props) {
      // The app draws info.circle in the row's body text, regular, as a plain button around the symbol.
      return h(Glyph, { set: P.glyphs, name: 'info', weight: 'regular', size: tokenPoints('type-body-size'), button: props.label || 'More info', className: 'bae-muted' });
    }
    function Row(props) {
      var trail = kids(props.children);
      var openFolder = props.chevron === 'open-folder';
      var chevron = props.chevron ? h(Glyph, {
        set: P.glyphs, name: 'down', point: 'forward', size: 'small',
        frame: openFolder ? null : [7, null],
        className: openFolder ? null : 'bae-m-row-chevron'
      }) : null;
      // `copy`: one text, after the note; or a list of {text, after}: with more than one, the note ends in a colon and each is a bullet under it.
      var copies = props.copy == null || props.copy === '' ? [] : Array.isArray(props.copy) ? props.copy : [{ text: props.copy }];
      // A row the person clicks is a button, named by its words: on the whole row, or, when the row ends in controls of its own, on its label alone so a button never holds one.
      var tap = !!(props.onClick || props.chevron || props.action || props.destructive || props.button);
      // macOS names a clickable row from its texts joined with ", " ("Devices, 2 devices"), where a browser joins them with spaces. A string note is one of them; a note of other content is not.
      var named = function (parts) { return parts.filter(function (x) { return typeof x === 'string' && x !== ''; }).join(', '); };
      // A chosen row (`selected`) is the current one, which the Mac reads as the row's selected state.
      var press = tap ? { role: 'button', 'aria-disabled': props.off ? true : null, 'aria-current': props.selected ? 'true' : null } : {};
      var rowName = tap ? named([props.label, props.tag, props.note, props.value]) : '';
      var labelName = tap ? named([props.label, props.tag, props.note]) : '';
      return h('div', { className: cx('bae-m-row', props.nested && 'bae-m-row-nested', props.nested && props.off && 'bae-m-row-nested-off', !props.nested && props.off && 'bae-off', props.selected && 'bae-m-row-selected', props.action && 'bae-m-row-action', props.destructive && 'bae-m-row-destructive', props.wrapsValue && 'bae-m-row-wraps-value'), role: trail.length ? null : press.role, 'aria-label': tap && !trail.length && rowName ? rowName : null, 'aria-disabled': trail.length ? null : press['aria-disabled'], 'aria-current': trail.length ? null : press['aria-current'], onClick: props.onClick },
        // `avatar`: a person's name, whose picture (`avatarImage`) or initials lead the row.
        props.avatar != null ? h('span', { className: 'bae-m-row-lead' }, h(Avatar, { name: props.avatar, image: props.avatarImage, size: 28, set: P.glyphs })) : null,
        props.label == null ? null : h('span', Object.assign({ className: 'bae-m-row-label' }, trail.length ? press : null, trail.length && labelName ? { 'aria-label': labelName } : null),
          h('span', { className: 'bae-m-row-title' }, h('span', { className: props.strong ? 'bae-m-row-strong' : null }, props.label), props.tag ? h(StatusChip, null, props.tag) : null, props.info ? h(P.InfoTip, { label: props.infoLabel || 'About ' + props.label }) : null),
          props.note || copies.length ? h('span', { className: cx('bae-m-row-note', props.noteTone && 'bae-tone-' + props.noteTone) },
            copies.length > 1 ? [props.note ? props.note + ':' : null, h('ul', { key: 'l', className: 'bae-m-row-notelist' }, copies.map(function (c, i) { return h('li', { key: i }, h(P.CopyText, { hover: props.copyHover, after: c.after }, c.text)); }))]
              : [props.note, copies.length && props.note ? ' ' : null, copies.length ? h(P.CopyText, { key: 'c', hover: props.copyHover, after: copies[0].after }, copies[0].text) : null]) : null),
        props.value != null && props.value !== '' ? h('span', { className: cx('bae-m-row-value', props.tone && 'bae-tone-' + props.tone) }, props.tone ? h('span', { className: 'bae-dot', 'aria-hidden': true }) : null, props.value) : null,
        trail.length ? h('span', { className: 'bae-m-row-trail' }, trail) : null,
        chevron);
    }
    // A window that walks through one step of joining or adding a device, centred in the window: a headline, an optional line under it, then the step's own content and its buttons (MacStepActions), a section apart. The buttons follow what they act on rather than sitting at the window's foot. The welcome window has no title bar text, so the headline is the only place that says where you are.
    function Step(props) {
      return h('div', { className: 'bae-m-step' },
        h('div', { className: 'bae-m-step-head' },
          h('h2', { className: 'bae-m-step-title' }, props.title),
          props.text ? h('p', { className: 'bae-m-step-text' }, props.text) : null),
        props.children);
    }
    // A step's buttons, side by side and centred, the default on the right (list it last).
    function StepActions(props) {
      return h('div', { className: 'bae-m-step-actions' }, props.children);
    }
    var PANES = ['Appearance', 'Library', 'Playback', 'Transfers', 'Storage', 'Import', 'Save as', 'Subsonic', 'Automation', 'About'];
    // The welcome window: the rounded window, 690 by 600 unless given, with its screens stacked inside the window frame. `resizable`: on Windows and Linux, the window while a library loads, whose Maximize is on.
    function WelcomeWindow(props) {
      return h('div', { className: 'bae-m-window bae-m-window-column bae-m-welcomewin', style: { width: Number(props.width || 690), height: Number(props.height || 600) } },
        P.windowControls === 'lights' ? macLights() : windowButtons(P, false, false, !props.resizable),
        P.MenuBar && props.menuBar !== false ? h(P.MenuBar, null) : null, props.children);
    }
    // The camera's picture in the Scan a code sheet, 300pt tall with a card's corners. `state`: `starting` (the default) while the camera opens, `denied` when camera access is off, `unavailable` with no camera, `no-media-foundation` on a Windows without the Media Feature Pack, `camera` once its picture shows. Until the picture shows, the area says why in secondary text on the well.
    function QRScanner(props) {
      var state = props.state || 'starting';
      var words = { starting: 'Starting camera…', denied: P.cameraDenied, unavailable: P.cameraUnavailable, 'no-media-foundation': P.cameraNoMediaFoundation }[state];
      return h('div', { className: cx('bae-m-qrscan', state === 'camera' && 'bae-m-qrscan-camera'), role: state === 'camera' ? 'img' : null, 'aria-label': state === 'camera' ? 'Camera' : null },
        state === 'starting' && P.cameraStartingSpinner ? h(P.Spinner, { label: words }) : words ? h('span', null, words) : null);
    }
    // The Settings window's list of panes, on its inset panel; the window's traffic lights sit over its top. `pane` is the open pane, marked current as the app's sidebar marks its row selected; `status` puts a chip in `statusTone` (warning unless given) on `statusPane`; `statusLabel` names the chip to a screen reader when its own words draw a symbol.
    function SettingsSidebar(props) {
      return h('nav', { className: 'bae-m-sidebar', 'aria-label': 'Settings panes' },
        PANES.map(function (p) {
          var flagged = props.status && p === props.statusPane;
          var selected = p === props.pane;
          return h('button', { key: p, type: 'button', className: cx('bae-m-pane', selected && 'bae-m-pane-on'), 'aria-current': selected ? 'page' : null, 'aria-label': flagged ? p + ', ' + (props.statusLabel || props.status) : null },
            h('span', null, p),
            flagged ? h(StatusChip, { tone: props.statusTone || 'warning', appearance: selected ? P.selectedPaneChip : null }, props.status) : null);
        }));
    }
    // A Settings pane's heading, with the back button before it on a page inside a pane (`back`, where the button goes back to).
    function PageHeading(props) {
      return h('div', { className: 'bae-m-heading' },
        props.back ? h(P.BackButton, { to: props.back }) : null,
        h('h1', null, props.title));
    }
    // The Settings window, 690 by 600 unless given: the panes’ sidebar beside the open pane under its heading (`title`, with `back` on a page inside a pane). `front`: the window stands in front of another window, so it casts the shadow macOS draws under a front window.
    function SettingsWindow(props) {
      var lights = P.windowControls === 'lights';
      return h('div', { className: cx('bae-m-window bae-m-settingswin', props.front && 'bae-m-window-front'), style: { width: Number(props.width || 690), height: Number(props.height || 600) } },
        lights ? null : windowButtons(P),
        h(P.SettingsSidebar, { pane: props.pane, status: props.status, statusLabel: props.statusLabel, statusPane: props.statusPane, statusTone: props.statusTone }),
        lights ? macLights(true) : null,
        h('main', { className: 'bae-m-main' },
          h(P.PageHeading, { title: props.title, back: props.back }),
          props.children));
    }
    // What belongs to the row above it and is more than one setting: a field with its explanation under a switch, say. It joins that row as a nested row does, with no line between them, its text in secondary on the rows' left edge.
    function Nested(props) {
      return h('div', { className: 'bae-m-nested' }, kids(props.children));
    }
    // A row of a MacBox whose label takes a column labelWidth wide and whose field fills the rest.
    function FieldRow(props) {
      var fieldId = React.useId();
      var children = kids(props.children);
      var first = children.length ? inner(children[0]) : null;
      var namesField = props.label != null && first && first.type === P.TextField && !first.props.code && first.props.label == null;
      if (namesField) children[0] = rewrap(children[0], React.cloneElement(first, { inputId: fieldId }));
      return h('div', { className: cx('bae-m-row', 'bae-m-fieldrow', props.alignText && 'bae-m-fieldrow-aligned') },
        props.label == null ? null : h(namesField ? 'label' : 'span', { htmlFor: namesField ? fieldId : null, className: 'bae-m-fieldrow-label', style: { width: Number(props.labelWidth || 90) } }, props.label),
        h('div', { className: 'bae-m-fieldrow-content' }, children));
    }
    // How Save as… names each track's file, one pattern for every format: the pattern's values as macOS's own tokens, with the text typed between them, a preview of a name it makes right under the field, as its help line, and the values it can add. `pattern`: the text, with each value in brackets ("[Artist] - [Album]"); `add`: comma-separated; `preview`: the name it shows; `error`: why the typed text makes no name, in the preview's place.
    function FileNameField(props) {
      var split = function (s) { return String(s || '').split(',').map(function (x) { return x.trim(); }).filter(Boolean); };
      var pieces = String(props.pattern || '').split(/(\[[^\]]*\])/).filter(function (x) { return x !== ''; });
      // `label` sits above the field, at the row's leading edge where a MacRow's title sits, so the field runs the box's full width.
      return h('div', { className: 'bae-m-filename' },
        h('span', { className: 'bae-m-filename-label' }, props.label),
        h('div', { className: cx('bae-m-tokenfield', props.error && 'bae-m-tokenfield-error'), role: 'textbox', 'aria-label': props.label, 'aria-invalid': props.error ? true : null }, pieces.map(function (t, i) { return t.charAt(0) === '[' ? h(P.Token, { key: i }, t.slice(1, -1)) : h('span', { key: i, className: 'bae-m-tokentext' }, t); })),
        props.error ? h(P.ErrorLine, null, props.error)
          : props.preview ? h('div', { className: 'bae-m-filename-preview' }, 'Preview: ', h('span', { className: 'bae-m-filename-name' }, props.preview)) : null,
        h('div', { className: 'bae-m-filename-add' }, 'Add:', split(props.add).map(function (t) { return h('button', { key: t, type: 'button', className: 'bae-plainbtn bae-m-tokenadd' }, t); })));
    }
    return { Window: Window, Alert: Alert, Sheet: Sheet, SheetFooter: SheetFooter, PopUpButton: PopUpButton, PopUpFace: PopUpFace,
      InfoTip: InfoTip, Row: Row, Step: Step, StepActions: StepActions,
      WelcomeWindow: WelcomeWindow, QRScanner: QRScanner, SettingsSidebar: SettingsSidebar, PageHeading: PageHeading,
      SettingsWindow: SettingsWindow, Nested: Nested, FieldRow: FieldRow, FileNameField: FileNameField,
      BackButton: BackButton, Item: Item, Button: Button,
      TextField: TextField, PortField: PortField, PinField: PinField, FormField: FormField, Token: Token, WrappedText: WrappedText, ErrorLine: ErrorLine,
      Section: Section, Box: Box, CopyText: CopyText, Disclosure: Disclosure, Note: Note,
      Switch: Switch, Radio: Radio, PictureChoice: PictureChoice, SegmentedControl: SegmentedControl, Stepper: Stepper, AccentPicker: picker,
      Spinner: spinner, Progress: Progress('bae-m'), Menu: Menu, MenuItem: MenuItem };
  }
  desktopParts(MAC, desktopControls(MAC));
  var MacWindow = MAC.Window, MacAlert = MAC.Alert, MacSheet = MAC.Sheet, MacSheetFooter = MAC.SheetFooter, MacPopUpButton = MAC.PopUpButton;
  var MacBackButton = MAC.BackButton, MacItem = MAC.Item, MacButton = MAC.Button, MacSegmentedControl = MAC.SegmentedControl, MacSpinner = MAC.Spinner, MacProgress = MAC.Progress, MacMenu = MAC.Menu, MacMenuItem = MAC.MenuItem;
  var MacSwitch = MAC.Switch, MacRadio = MAC.Radio, MacPictureChoice = MAC.PictureChoice, MacStepper = MAC.Stepper, MacAccentPicker = MAC.AccentPicker;
  var MacSection = MAC.Section, MacBox = MAC.Box, MacCopyText = MAC.CopyText, MacDisclosure = MAC.Disclosure, MacNote = MAC.Note;
  var MacTextField = MAC.TextField, MacPortField = MAC.PortField, MacPinField = MAC.PinField, MacFormField = MAC.FormField, MacToken = MAC.Token, MacErrorLine = MAC.ErrorLine;
  // The traffic lights at a window's top left: close, minimize, zoom.
  // `inset`: over an inset sidebar, which sits 8pt in from the window's edge, so the lights keep their place on the sidebar's corner.
  // `inactive`: the window is not the key window, so macOS draws all three lights grey.
  function macLights(inset, inactive) { return h('div', { className: cx('bae-m-lights', inset && 'bae-m-lights-inset', inactive && 'bae-m-lights-inactive'), 'aria-hidden': true }, h('span', null), h('span', null), h('span', null)); }
  var MacWelcomeWindow = MAC.WelcomeWindow, MacQRScanner = MAC.QRScanner, MacStep = MAC.Step, MacStepActions = MAC.StepActions;
  var MacSettingsSidebar = MAC.SettingsSidebar, MacPageHeading = MAC.PageHeading, MacSettingsWindow = MAC.SettingsWindow;
  var MacNested = MAC.Nested, MacInfoTip = MAC.InfoTip, MacRow = MAC.Row, MacFieldRow = MAC.FieldRow, MacFileNameField = MAC.FileNameField;
