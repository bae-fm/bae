  // ---- Logo and app icons ----

  // build-bundle.py puts the drawings from assets/Logos here, so the bundle works without its files beside it.
  var SHEEP_URI = 'data:image/svg+xml;base64,@@bae-sheep.svg@@';
  var SMALL_URI = { 16: 'data:image/svg+xml;base64,@@bae-favicon-16.svg@@', 32: 'data:image/svg+xml;base64,@@bae-favicon-32.svg@@' };
  var WORD_URI = 'data:image/svg+xml;base64,@@bae-word.svg@@';
  // Each drawing's width and height in assets/Logos, from its viewBox, which build-bundle.py puts here.
  var LOGO_BOX = /* the size of each drawing in assets/Logos */ {};
  var WORD_ASPECT = LOGO_BOX['bae-word.svg'][0] / LOGO_BOX['bae-word.svg'][1], SHEEP_ASPECT = LOGO_BOX['bae-sheep.svg'][1] / LOGO_BOX['bae-sheep.svg'][0];
  // How the pair and the inline form lay the word out beside the sheep (assets/Logos/forms.json, which the website's logo reads too): the word's width and the gap between the two, each a fraction of the sheep's width.
  var FORMS = /* assets/Logos/forms.json */ {};
  var ICON_TILE = '#FFD6E7';
  // `height` sets the slot's height, which the sheep fits inside; otherwise the drawing's own proportion sets it.
  function Sheep(props) {
    return h('img', { src: SHEEP_URI, alt: props.alt || '', width: props.size, className: props.bob ? 'bae-sheep-bob' : undefined, style: { display: 'block', height: props.height != null ? props.height : 'auto', objectFit: 'contain' } });
  }
  // The word, drawn in Fredoka SemiBold so it's the same on every platform. It takes the text colour around it.
  function Word(props) {
    var width = Math.round(props.width);
    var mask = 'url("' + WORD_URI + '") center / contain no-repeat';
    return h('div', { role: props.decorative ? undefined : 'img', 'aria-label': props.decorative ? undefined : 'bae', style: { width: width, height: Math.round(width / WORD_ASPECT), background: 'currentColor', WebkitMask: mask, mask: mask } });
  }
  // The sheep drawn pixel by pixel for 16 and 32 pixels. `size` is what it's shown at, so a larger size magnifies its pixels.
  function SmallSheep(props) {
    var size = Number(props.size || 32);
    return h('img', { src: SMALL_URI[size <= 16 ? 16 : 32], alt: props.alt || '', width: size, height: size, style: { display: 'block', imageRendering: 'pixelated' } });
  }
  // The forms of the logo. `pair` is the sheep over the word, `inline` the sheep before the word, which follows the page's direction, `sheep` the sheep alone, `word` the word alone, `small` the drawing for favicons and anything at 32 pixels or under. `size` is the sheep's width. `bob` makes the sheep and the word each float gently, out of step. `glow` puts a soft disc of light behind the sheep and a pool of light under it, and gives the word the sheep's cream and a thin edge at 45°. `android` sets the sheep's slot as Compose does, in whole pixels.
  function Logo(props) {
    var kind = props.kind || 'pair';
    var size = Number(props.size || 120);
    // On Android, Compose sets the sheep's slot in whole pixels, two to the dp, so its height rounds to the half dp.
    var sheep = h(Sheep, { size: size, bob: props.bob, height: props.android ? Math.round(size * SHEEP_ASPECT * 2) / 2 : null });
    if (props.glow) sheep = h('div', { style: { position: 'relative', isolation: 'isolate' } }, h('div', { className: 'bae-logo-glow' }), h('div', { className: 'bae-logo-pool' }), sheep);
    if (kind === 'small') return h(SmallSheep, { size: size, alt: 'bae' });
    if (kind === 'sheep') return h(Sheep, { size: size, alt: 'bae' });
    if (kind === 'word') return h(Word, { width: size * FORMS.pair.word });
    if (kind === 'inline') return h('div', { style: { display: 'flex', alignItems: 'center', gap: Math.round(size * FORMS.inline.gap) } }, h(Sheep, { size: size }), h(Word, { width: size * FORMS.inline.word }));
    return h('div', { role: 'img', 'aria-label': 'bae', style: { display: 'flex', flexDirection: 'column', alignItems: 'center', gap: Math.round(size * FORMS.pair.gap) } }, sheep, h('div', { className: cx(props.glow && 'bae-word-lift', props.bob && 'bae-word-bob') }, h(Word, { width: size * FORMS.pair.word, decorative: true })));
  }
  // An app icon as each platform shows it. macOS, iOS and Android put the sheep on the pale pink tile; Windows and Linux show the sheep with no tile. Android's `mask` is the launcher's shape: circle, squircle or rounded.
  // macOS draws the sheep at 81.6% of the tile's width, as its alerts' shots measure.
  // On Android the sheep is 84% of the tile and 2% right of centre: one icon serves every launcher's crop, and its left earcup sticks out further than its right side, so centring its box looks off in a circle.
  function AppIcon(props) {
    var platform = props.platform || 'macos';
    var size = Number(props.size || 128);
    if (platform === 'windows' || platform === 'linux') return h('div', { style: { width: size, height: size, display: 'flex', alignItems: 'center', justifyContent: 'center' } }, size <= 32 ? h(SmallSheep, { size: size, alt: 'bae' }) : h(Sheep, { size: size, alt: 'bae' }));
    var macos = platform === 'macos', android = platform === 'android';
    var mask = props.mask || 'circle';
    var radius = macos ? '26%' : '22.5%';
    if (android) radius = mask === 'circle' ? '50%' : mask === 'squircle' ? '36%' : '18%';
    var sheepScale = { macos: 0.816, ios: 0.88, android: 0.84 };
    var sheep = h(Sheep, { size: size * (sheepScale[platform] ?? sheepScale.ios), alt: 'bae' });
    return h('div', { className: cx(macos && 'bae-app-icon-macos', macos && props.shadow && 'bae-app-icon-shadow'), style: { width: size, height: size, borderRadius: radius, background: ICON_TILE, display: 'flex', alignItems: 'center', justifyContent: 'center', overflow: 'hidden' } },
      android ? h('div', { style: { transform: 'translateX(' + (size * 0.02).toFixed(1) + 'px)' } }, sheep) : sheep);
  }
