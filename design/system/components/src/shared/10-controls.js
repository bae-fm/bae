  // Apple text can wrap between path segments where the browser keeps the path whole.
  function breakAfterSlashes(text) {
    if (typeof text !== 'string') return text;
    return text.split(/(?<=\/)(?=\p{L})/u).flatMap(function (part, i) { return i ? [h('wbr', { key: i }), part] : [part]; });
  }

  // ---- macOS ----

  // A text field drawn as the text it holds, with no box of its own, for a field that sits inside another control's frame (a search capsule, a filter row): `label` names it, `placeholder` shows while it is empty.
  function bareInput(props) {
    return h('input', { type: 'text', className: cx('bae-m-bareinput', props.className), defaultValue: props.value || '', placeholder: props.placeholder, 'aria-label': props.label, spellCheck: false });
  }

  // A code as people read it: groups of four characters with a space between, the way Settings shows a restore code. Spaces typed or pasted drop first.
  function groupCode(value) {
    var run = String(value || '').replace(/\s+/g, '');
    return run ? run.match(/.{1,4}/g).join(' ') : '';
  }

  // A labelled bar: `label` shows above it and names it; `name` names a bar whose words sit elsewhere, without showing them. The Mac's bar is 4pt.
  function Progress(prefix) {
    return function (props) {
      // A board passes value as text ("0.45"), so a number in any form is a known amount; no value is a wait of no known length, a moving bar.
      var value = props.value == null || props.value === '' ? NaN : Number(props.value);
      var known = !isNaN(value);
      return h('div', { className: prefix + '-progress' },
        props.label ? h('div', null, props.label) : null,
        h(ProgressBar, { value: known ? value : null, android: prefix === 'bae-a', label: props.label || props.name }));
    };
  }
  // macOS and iOS draw their indeterminate spinner as eight spokes fading round the wheel, turning a spoke at a time; Android draws Material's ring with an arc.
  function Spinner(prefix, size) {
    return function (props) {
      var s = Number(props.size || size);
      // AppKit's small spinner uses the primary colour with a fainter fade.
      var spoke = prefix === 'bae-m'
        ? { y1: 1.5, y2: 6, width: 3, colour: 'var(--text-primary)', opacity: 0.58, fade: 0.073 }
        : { y1: 1.44, y2: 6.56, width: 2.88, colour: 'currentColor', opacity: 1, fade: 0.11 };
      var spin = prefix !== 'bae-a'
        ? h('svg', { className: 'bae-spinner bae-spinner-spokes', width: s, height: s, viewBox: '0 0 24 24', role: 'progressbar', 'aria-label': props.label || 'Loading', fill: 'none' },
          [0, 1, 2, 3, 4, 5, 6, 7].map(function (i) { return h('line', { key: i, x1: 12, y1: spoke.y1, x2: 12, y2: spoke.y2, stroke: spoke.colour, strokeWidth: spoke.width, strokeLinecap: 'round', strokeOpacity: spoke.opacity - i * spoke.fade, transform: 'rotate(' + (-i * 45) + ' 12 12)' }); }))
        : h('svg', { className: 'bae-spinner', width: s, height: s, viewBox: '0 0 24 24', role: 'progressbar', 'aria-label': props.label || 'Loading', fill: 'none' },
          h('circle', { cx: 12, cy: 12, r: 10.5, stroke: 'currentColor', strokeOpacity: 0.2, strokeWidth: 2.5 }),
          h('path', { d: 'M12 1.5a10.5 10.5 0 0 1 10.5 10.5', stroke: 'currentColor', strokeWidth: 2.5, strokeLinecap: 'round' }));
      // `onfill` draws the ring in the on-fill colour, for a spinner on the dark backdrop.
      var cls = cx(prefix + '-spinner', props.onfill && prefix + '-spinner-onfill');
      // The Mac lightbox stage stays dark in both appearance modes.
      return h('span', { className: cls, 'data-theme': props.stage ? 'dark' : null }, spin, props.label ? h('span', null, props.label) : null);
    };
  }

  // The progress ring of each platform: a hairline track and, over it, an accent stroke with round ends that fills clockwise from the top as far as `value` (0 to 1), or a quarter arc that turns while `turns`. Its measures are those of a 16-unit box, drawn at `side` points. With neither a value nor `turns` the track alone shows. `label` names the ring for a screen reader; without one, what surrounds it names it. `stage` draws it in the dark colours, on a lightbox's stage, which stays dark in both appearance modes. `off` marks it off, as iOS marks a ring in a row that is off.
  function progressRing(side, props) {
    var C = 2 * Math.PI * 6.25;
    var share = props.turns ? 0.25 : Number(props.value || 0);
    var stroke = { cx: 8, cy: 8, r: 6.25, fill: 'none', strokeWidth: 1.75 };
    return h('svg', { width: side, height: side, viewBox: '0 0 16 16', 'data-theme': props.stage ? 'dark' : null, className: cx('bae-accent', props.turns && 'bae-ringturn'), role: props.label ? 'progressbar' : null, 'aria-label': props.label || null, 'aria-hidden': props.label ? null : true, 'aria-disabled': props.off ? true : null },
      h('circle', Object.assign({}, stroke, { stroke: 'var(--hairline)' })),
      share > 0 ? h('circle', Object.assign({}, stroke, { stroke: 'currentColor', strokeLinecap: 'round', strokeDasharray: (C * share) + ' ' + C, transform: 'rotate(-90 8 8)' })) : null);
  }

  // The accents in the order the appearance settings offer them.
  var ACCENTS = ['blue', 'orchid', 'pink', 'lime', 'mint', 'sky'];

  // `named`: the group carries its name for a screen reader, as the Mac's does; iOS's swatches are buttons with a selected state, as the app and Android read them, where the Mac's and Android's are a radio group; Android's group is unnamed, as Compose's selectable group is, and the Accent row over it names it.
  // `showsName`: the chosen colour's name before the swatches, in secondary text, as a pop-up shows its value.
  function accentPicker(className, named, asButtons, showsName) {
    return function (props) {
      var s = React.useState(props.selected || 'pink');
      var chosen = s[0];
      var name = function (a) { return a.charAt(0).toUpperCase() + a.slice(1); };
      return h('div', { className: className, role: asButtons ? 'group' : 'radiogroup', 'aria-label': named ? props.label || 'Accent' : null }, showsName ? h('span', { className: 'bae-accent-name', 'aria-hidden': true }, name(chosen)) : null, ACCENTS.map(function (a) {
        return h('button', { key: a, type: 'button', role: asButtons ? null : 'radio', 'aria-checked': asButtons ? null : a === chosen, 'aria-selected': asButtons ? a === chosen : null, 'aria-label': a.charAt(0).toUpperCase() + a.slice(1),
          className: cx('bae-swatch', a === chosen && 'bae-swatch-on'), style: { background: 'var(--accent-' + a + '-fill)' }, onClick: function () { s[1](a); } });
      }));
    };
  }
