  // ==== part: explore ====

  // ---- Explorations: parts for screens bae doesn't have yet ----
  // 1–5 stars, filled up to value; empty draws all five faint. `number` is the read-only form: the number and one filled star ("4 ★"), nothing when value is 0; a screen reader reads it as one picture, "4 of 5 stars", and skips the number. The number is in Android's detail text, with set="mac" in the Mac's body text (and set="gpui", the Windows and Linux app's), or with set="ios" in the iPhone's.
  // `rate`: each star is a button that rates with that many stars, as an album's rating is; without it the stars are one picture of the rating.
  function Stars(props) {
    var v = Number(props.value || 0), s = Number(props.size || 14);
    var star = 'M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7L12 17.3 5.8 20.9l1.6-7L2 9.2l7.1-.6z';
    if (props.number) return v ? h('span', { className: cx('bae-stars bae-stars-number', (props.set === 'mac' || props.set === 'gpui') && 'bae-stars-number-mac', props.set === 'ios' && 'bae-stars-number-ios'), role: 'img', 'aria-label': v + ' of 5 stars' }, h('span', { 'aria-hidden': true }, v),
      h('svg', { width: s, height: s, viewBox: '0 0 24 24', 'aria-hidden': true }, h('path', { d: star, fill: 'var(--accent)', stroke: 'var(--accent)', strokeWidth: 1.5, strokeLinejoin: 'round' }))) : null;
    var draw = function (i) { return h('svg', { key: i, width: s, height: s, viewBox: '0 0 24 24', 'aria-hidden': true }, h('path', { d: star, fill: i <= v ? 'var(--accent)' : 'none', stroke: i <= v ? 'var(--accent)' : 'var(--hairline-strong)', strokeWidth: 1.5, strokeLinejoin: 'round' })); };
    var stars = [1, 2, 3, 4, 5].map(function (i) { return props.rate ? h('button', { key: i, type: 'button', className: 'bae-stars-btn', 'aria-label': 'Rate ' + i + ' of 5 stars' }, draw(i)) : draw(i); });
    return h('span', props.rate ? { className: 'bae-stars' } : { className: 'bae-stars', role: 'img', 'aria-label': v ? v + ' of 5 stars' : 'Not rated' },
      stars);
  }
  // A heart, the rating of a library whose system is Heart, read-only: filled when `on` (the person's stars are three or more), an outline otherwise. A screen reader reads the filled heart as a picture named Hearted and skips the outline.
  // set="mac" for macOS and set="ios" for the iPhone: the SF Symbol heart.fill or heart at `size` points, in a square frame of that size. set="gpui" for Windows and Linux: Glyph's Material Symbol for the same heart. Without either, Android's Material favorite symbol, filled or its outline, `size` points square.
  function Heart(props) {
    var s = Number(props.size || 14), on = !!props.on;
    var label = on ? 'Hearted' : null, className = cx('bae-heart', on && 'bae-heart-on');
    if (props.set === 'gpui') return h(Glyph, { set: 'gpui', name: on ? 'heartfill' : 'heart', size: s, label: label, className: className });
    if (props.set === 'mac' || props.set === 'ios') return h(Glyph, { set: 'mac', name: on ? 'heartfill' : 'heart', weight: 'regular', size: s, square: true, label: label, className: className });
    return h(MSymbol, { name: on ? 'favorite' : 'favorite_border', size: s, fill: 'currentColor', label: label, className: className });
  }
