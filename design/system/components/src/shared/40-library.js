  // ---- Library and playback ----

  // A stand-in cover: each title gets its own two-color square, so boards read like a library.
  // `missing` is a cover the release doesn't have: a plain tile, no glyph.
  var boardArtwork = /* board artwork */ {};
  function hueOf(s) { var x = 0; s = String(s || ''); for (var i = 0; i < s.length; i++) x = (x * 31 + s.charCodeAt(i)) % 360; return x; }
  // `size` and `radius` are pixels or a token's name (`size-row-artwork`, `radius-artwork`).
  function Artwork(props) {
    var size = props.size == null ? null : measure(props.size);
    var name = props.seed || props.title;
    var style = { borderRadius: measure(props.radius != null ? props.radius : 'radius-cover') };
    if (size) { style.width = size; style.height = size; }
    if (props.round) style.borderRadius = '50%';
    if (!props.missing) {
      if (props.hue == null && Object.hasOwn(boardArtwork, name)) {
        style.backgroundImage = 'url(' + boardArtwork[name] + ')';
        style.backgroundSize = '100% 100%';
      } else {
        var hue = props.hue != null ? Number(props.hue) : hueOf(name);
        style.backgroundImage = 'linear-gradient(135deg, hsl(' + hue + ' 42% 52%), hsl(' + ((hue + 48) % 360) + ' 46% 24%))';
      }
    }
    return h('div', { className: cx('bae-art', props.missing && 'bae-art-missing', props.shadow && 'bae-art-shadow-' + props.shadow, props.ring && 'bae-art-ring', props.dimmed && 'bae-art-dimmed', props.className), style: style, role: props.label ? 'img' : null, 'aria-label': props.label || null, 'aria-hidden': props.label ? null : true }, props.children);
  }

  // A person's picture, round: their image when they have one, or the initials of their name on a tint. `image` stands for the picked image (the board draws it as artwork seeded by it). `android`: the initials in Roboto SemiBold, as Avatar.kt sets them, centred as Compose centres them, on CSS's line. On the Mac they sit on SwiftUI's line, which the board draws exactly (`macInitials`).
  function Avatar(props) {
    var s = Number(props.size || 32), name = String(props.name || '?');
    var ini = name.split(/\s+/).map(function (p) { return p[0]; }).join('').slice(0, 2).toUpperCase();
    if (props.image) return h(Artwork, { title: props.image, size: s, round: true });
    return h('span', { className: cx('bae-avatar', props.android && 'bae-a-avatar'), 'aria-hidden': true, style: { width: s, height: s, fontSize: s * 0.4 } }, props.android || props.set === 'gpui' ? ini : macInitials(ini, s));
  }
  // SwiftUI sets a line of SF Pro with its baseline at the font's ascent (0.9668 of the size) rounded to a whole point, in a box that adds the descent (0.2109) rounded up, and the avatar centres that box. The board places the baseline there, where CSS's own line would round the font's metrics another way.
  function macInitials(ini, s) {
    var f = s * 0.4, ascent = Math.round(f * 0.9668), descent = Math.ceil(f * 0.2109);
    return h('svg', { className: 'bae-avatar-initials', width: s, height: s, viewBox: '0 0 ' + s + ' ' + s },
      h('text', { x: s / 2, y: s / 2 + (ascent - descent) / 2, textAnchor: 'middle', fill: 'currentColor' }, ini));
  }

  // A playlist's picture: the covers of its first four different releases in a 2×2 square, as playlists show on both platforms; with fewer than four, its first entry's cover; empty, the missing tile. `covers` lists the releases' titles in the playlist's order, each once. One cover alone would make a playlist look like that album, and two playlists that start on one album alike.
  function PlaylistPicture(props) {
    var covers = String(props.covers || '').split(',').map(function (x) { return x.trim(); }).filter(Boolean);
    var size = measure(props.size || 48), radius = measure(props.radius != null ? props.radius : 'radius-artwork');
    if (covers.length < 4) return h(Artwork, { title: covers[0], size: props.size || 48, radius: props.radius != null ? props.radius : 'radius-artwork', missing: !covers.length });
    // Four covers, each filling a quarter of the picture's two-by-two grid.
    return h('div', { className: 'bae-playlist-pic', style: { width: size, height: size, borderRadius: radius }, 'aria-hidden': true },
      covers.slice(0, 4).map(function (t, i) { return h(Artwork, { key: i, title: t, radius: 0 }); }));
  }

  // The small picture in a bar's title, in the shape of what the page is about: round for a person (the default), the cover's rounded square for an album or a work (`cover`), the four-cover picture for a playlist (`playlist`, whose `titlePicture` is its covers).
  function barPicture(picture, shape, size) {
    if (shape === 'playlist') return h(PlaylistPicture, { covers: picture, size: size });
    if (shape === 'cover') return h(Artwork, { title: picture, size: size, radius: 'radius-artwork' });
    return h(Artwork, { title: picture, size: size, round: true });
  }

  // A Mac glyph (`set: 'mac'`) is the SF Symbol `name` (SF) at `size`, an icon role or a number of points, in `weight` where the app draws it in a weight the table names after a colon, or the weight its own entry is traced in. It takes the room of the frame SwiftUI lays the image out in at that size (SF's `frames`), the symbol where SwiftUI draws it in that frame, and its own box is the symbol's ink, as VoiceOver and the shots measure an image.
  // `frame` ([width, height] in points, null for the symbol's own), or `square` (the size both ways): the frame the app sets around the symbol, which is then its room, the symbol's own frame centred in it with its corner on a device pixel, as SwiftUI places it. `text`: the symbol sits in a run of text, as Text(Image) sets it, and takes its ink's room alone.
  // `laid`: another platform's entry for this symbol and size, in SF's `frames` form, in place of the Mac's (iosGlyph).
  // `point: 'forward'` or `point: 'backward'` turns the `down` chevron to point that way (chevron.forward, chevron.backward). `button`: the glyph is a plain button by that name, whose box is the glyph's room, the symbol's frame at its size or the frame the caller sets, as a control's box is its layout box; `className` then styles the button, and `off` turns it off. `label`: the glyph's name for a screen reader, as an image; without one, a screen reader skips it. `turn`: the degrees the glyph turns about its frame's centre, as SwiftUI's rotationEffect turns an image, with its room and box left as they are. Any other set draws the Material symbol (MSymbol).
  // A Windows and Linux glyph (`set: 'gpui'`) is the Material Symbol that GPUI_SYMBOL names for the Mac glyph `name` (gpuiGlyph).
  function Glyph(props) {
    var turned = props.point === 'forward' || props.point === 'backward';
    if (props.point != null && !(turned && props.name === 'down' && (props.set === 'mac' || props.set === 'gpui'))) throw new Error('Glyph turns only the Mac `down` chevron, to point `forward` or `backward`');
    if (props.set === 'gpui') return gpuiGlyph(props);
    if (props.set !== 'mac') return h(MSymbol, { name: props.name, size: props.size, className: cx('bae-glyph', props.className), fill: 'currentColor', label: props.label });
    var base = turned ? props.point : props.name, key = base + (props.weight ? ':' + props.weight : '');
    var sf = SF[key] || (props.weight && SF[base] && SF[base].weight === props.weight ? SF[base] : null);
    if (!sf) throw new Error('SF has no symbol `' + key + '`');
    // Boxes as left, top, right, bottom, in points at 24 around the room's centre (12, 12); k turns them into points at the glyph's size.
    var points = iconPoints(props.size), k = points / 24;
    // SF's entry for this size: the frame SwiftUI lays the symbol out in, and how far off its centre it draws the symbol.
    var laid = function () {
      var at = props.laid || sf.frames[Math.round(points * 100) / 100];
      if (!at) throw new Error('SF has no frame for `' + key + '` at ' + points + ' points: add the frame SwiftUI lays it out in at that size, and how far off its centre SwiftUI draws the symbol');
      return at;
    };
    // Along axis 0 (width) or 1 (height), in points: the frame SwiftUI lays the symbol out in at this size, and the frame the caller sets, if any.
    var symbolFrame = function (axis) { return laid()[axis]; };
    var callerFrame = function (axis) { return props.square ? points : props.frame && props.frame[axis] != null ? props.frame[axis] : null; };
    // The frame's side, in points at 24.
    var side = function (axis) { var set = callerFrame(axis); return (set != null ? set : symbolFrame(axis)) / k; };
    // In a frame the caller sets, SwiftUI centres the symbol's own frame there with its corner on a device pixel (half a point), which moves the ink up to a quarter point off the centre; in points at 24.
    var shift = function (axis) {
      var set = callerFrame(axis);
      if (set == null) return 0;
      var offset = (set - symbolFrame(axis)) / 2;
      return (Math.round(offset * 2) / 2 - offset) / k;
    };
    // How far right (axis 0) or down (axis 1) of its own frame's centre SwiftUI draws the symbol, which moves with the frame; in points at 24.
    var off = function (axis) { return laid()[2 + axis] / k; };
    var moved = function (axis) { return shift(axis) + off(axis); };
    var ink = props.text ? sf.ink : [sf.ink[0] + moved(0), sf.ink[1] + moved(1), sf.ink[2] + moved(0), sf.ink[3] + moved(1)];
    var room = props.text ? ink : [12 - side(0) / 2, 12 - side(1) / 2, 12 + side(0) / 2, 12 + side(1) / 2];
    var own = props.button ? room : ink;
    // The own box's edges in points from the room's top left corner, each on Chrome's layout grid, so its margins and size add up to the room exactly and a row of glyphs keeps the app's pitch.
    var edge = function (v, from) { return onLayoutGrid((v - from) * k); };
    var at = { left: edge(own[0], room[0]), top: edge(own[1], room[1]), right: edge(own[2], room[0]), bottom: edge(own[3], room[1]) };
    var margin = props.button ? null : [at.top, edge(room[2], room[0]) - at.right, edge(room[3], room[1]) - at.bottom, at.left].map(function (m) { return m + 'px'; }).join(' ');
    var size = { width: at.right - at.left, height: at.bottom - at.top, overflow: 'visible' };
    // What the symbol paints in: in a run of text its ink, elsewhere the symbol's own frame, which SwiftUI sets on a device pixel. Chrome sets each box it paints on a device pixel too, so a box at the ink's fractional corner would move the ink up to a quarter point; inside the frame's box, the ink keeps its fractional place, as SwiftUI draws it.
    var drawn = props.text ? own : [12 - symbolFrame(0) / k / 2 + shift(0), 12 - symbolFrame(1) / k / 2 + shift(1), 12 + symbolFrame(0) / k / 2 + shift(0), 12 + symbolFrame(1) / k / 2 + shift(1)];
    // The part of the outline the painted box shows: the symbol's own frame, whose centre sits `off` left of and above the outline's (12, 12), since SwiftUI draws the symbol that far right of and below the frame's centre. The box itself sits where `shift` puts the frame, so the outline moves with it.
    var shows = props.text ? drawn : [12 - symbolFrame(0) / k / 2 - off(0), 12 - symbolFrame(1) / k / 2 - off(1), 12 + symbolFrame(0) / k / 2 - off(0), 12 + symbolFrame(1) / k / 2 - off(1)];
    var view = [shows[0], shows[1], shows[2] - shows[0], shows[3] - shows[1]].map(thousandths).join(' ');
    // A tertiary layer (SF's `tertiary`) draws under the outline at a quarter of the colour, as SwiftUI draws it.
    var outline = h('path', { key: 'outline', d: sf.d, fillRule: sf.rule });
    var path = sf.tertiary ? [h('path', { key: 'tertiary', d: sf.tertiary, fillOpacity: 0.25 }), outline] : outline;
    // SwiftUI turns the symbol about its frame's centre, the painted box's; in a run of text, about the outline's (12, 12).
    var pivot = props.text ? [(12 - shows[0]) * k, (12 - shows[1]) * k] : [(drawn[2] - drawn[0]) * k / 2, (drawn[3] - drawn[1]) * k / 2];
    var turn = props.turn == null ? null : { transform: 'rotate(' + props.turn + 'deg)', transformOrigin: thousandths(pivot[0]) + 'px ' + thousandths(pivot[1]) + 'px' };
    // The painted box, placed from the glyph's own box: none apart in a run of text.
    var paint = props.text ? null : { position: 'absolute', left: edge(drawn[0], room[0]) - at.left, top: edge(drawn[1], room[1]) - at.top, width: onLayoutGrid((drawn[2] - drawn[0]) * k), height: onLayoutGrid((drawn[3] - drawn[1]) * k), overflow: 'visible' };
    var svg = function (attrs) { return h('svg', Object.assign({ viewBox: view, fill: 'currentColor', 'aria-hidden': true }, attrs), path); };
    var named = props.label ? { role: 'img', 'aria-label': props.label } : { 'aria-hidden': true };
    if (props.button) return h('button', { type: 'button', disabled: props.off || null, className: cx('bae-plainbtn', 'bae-glyph-button', props.className), 'aria-label': props.button, title: props.button, style: Object.assign({ margin: margin }, size) },
      svg({ style: Object.assign({}, paint || size, turn) }));
    if (props.text) return h('svg', Object.assign({ viewBox: view, className: cx('bae-glyph', props.className), fill: 'currentColor', style: Object.assign({ margin: margin }, size, turn) }, named), path);
    return h('span', Object.assign({ className: cx('bae-glyph', props.className), style: Object.assign({ margin: margin }, size) }, named), svg({ style: Object.assign({}, paint, turn) }));
  }
  // The Windows and Linux app draws the Mac app's glyphs from Material Symbols Rounded, the set Android draws, because Apple licenses SF Symbols for its own platforms only. Each Mac glyph name names the Material Symbol that draws the same thing; `minimize` and `maximize` are the window's own buttons, which only that app draws.
  var GPUI_SYMBOL = { play: 'play_arrow', pause: 'pause', stop: 'stop', previous: 'skip_previous', next: 'skip_next', shuffle: 'shuffle', repeat: 'repeat', queue: 'list',
    speaker: 'volume_up', speakerWave1: 'volume_down', speakerSlash: 'volume_off', speakerFill: 'volume_mute', cast: 'speaker', castfill: 'speaker_fill',
    airplay: 'airplay', tv: 'tv', people: 'group_fill', lock: 'lock_fill',
    search: 'search', ellipsis: 'more_horiz', close: 'close', add: 'add', checkmark: 'check', copy: 'content_copy', down: 'keyboard_arrow_down', updown: 'unfold_more', forward: 'chevron_right', backward: 'chevron_left',
    arrowUp: 'arrow_upward', arrowDown: 'arrow_downward', external: 'north_east', network: 'lan', heart: 'favorite_border', heartfill: 'favorite', globe: 'language',
    folder: 'folder', pin: 'keep', sidebar: 'right_panel_open', xcircle: 'cancel', removefill: 'cancel', export: 'ios_share',
    clock: 'schedule', retry: 'refresh', saveAs: 'download', grip: 'drag_handle',
    warning: 'error', info: 'info', checkcircle: 'check_circle', minimize: 'remove', maximize: 'crop_square', restore: 'content_copy' };
  // The glyphs drawn in a circle, which take icon-gpui-circle-scale.
  var GPUI_CIRCLED = { warning: true, info: true, checkcircle: true, globe: true, xcircle: true, removefill: true, clock: true };
  // A Windows and Linux glyph: the Material Symbol for the Mac glyph `name` (`point` turns `down` as on the Mac), in a square box icon-gpui-scale times the Mac glyph's `size` (an icon role or a number of points), or icon-gpui-circle-scale times it for a glyph in a circle, so it looks as large as the Mac's. `button`, `off`, `label`, `turn` and `className` work as on the Mac. `weight`, `frame`, `square` and `text` say how SwiftUI lays an SF Symbol out; the app lays each symbol out in its own box, so they change nothing here.
  function gpuiGlyph(props) {
    var mac = props.point != null ? props.point : props.name;
    var name = GPUI_SYMBOL[mac];
    if (!name) throw new Error('GPUI_SYMBOL names no Material Symbol for the glyph `' + mac + '`');
    var drawing = SYMBOL_DRAWING[name];
    if (!drawing) throw new Error('assets/Symbols has no drawing of the Material Symbol `' + name + '`');
    var side = onLayoutGrid(iconPoints(props.size) * tokenPoints(GPUI_CIRCLED[mac] ? 'icon-gpui-circle-scale' : 'icon-gpui-scale'));
    var turn = props.turn == null ? null : { transform: 'rotate(' + props.turn + 'deg)' };
    var named = props.label ? { role: 'img', 'aria-label': props.label } : { 'aria-hidden': true };
    var svg = function (attrs) { return h('svg', Object.assign({ viewBox: drawing.viewBox, fill: 'currentColor', style: Object.assign({ width: side, height: side, flex: 'none' }, turn) }, attrs), symbolPaths(drawing)); };
    if (props.button) return h('button', { type: 'button', disabled: props.off || null, className: cx('bae-plainbtn', 'bae-glyph-button', props.className), 'aria-label': props.button, title: props.button }, svg({ className: 'bae-glyph', 'aria-hidden': true }));
    return svg(Object.assign({ className: cx('bae-glyph', props.className) }, named));
  }
  function thousandths(v) { return Math.round(v * 1000) / 1000; }
  // Chrome lays boxes out in 64ths of a pixel and drops the rest of each length, so a length off that grid comes out short and the boxes after it drift; a length on it stays exact.
  function onLayoutGrid(v) { return Math.round(v * 64) / 64; }

  // `large` is Android's full player's bar: a tall track with a tall thumb. The full player passes no `held`, since it shows no held parts.
  // Position and the parts this device holds (`held`), drawn faint under what has played. `held` is one fraction, as a number or a string ("0.6"), meaning held from the start to there, or ranges ("0-0.4,0.6-0.7"). Any other value throws, so a board fails to render instead of drawing no held part.
  function heldRanges(held) {
    if (held == null || held === '') return [];
    if (typeof held === 'number') return [[0, heldFraction(held, held)]];
    var text = String(held);
    if (text.indexOf('-') < 0) return [[0, heldFraction(text, held)]];
    return text.split(',').map(function (r) {
      var p = r.split('-');
      if (p.length !== 2) throw new Error('Seek line: `held` "' + held + '" has a range that is not start-end: "' + r + '"');
      var start = heldFraction(p[0], held), end = heldFraction(p[1], held);
      if (start >= end) throw new Error('Seek line: `held` "' + held + '" has a range that does not start before it ends: "' + r + '"');
      return [start, end];
    });
  }
  // A fraction of the track from 0 to 1, read from `v`, a part of the `held` value; anything else throws, naming `held`.
  function heldFraction(v, held) {
    var n = typeof v === 'number' ? v : /^\s*(\d+(\.\d*)?|\.\d+)\s*$/.test(v) ? Number(v) : NaN;
    if (!(n >= 0 && n <= 1)) throw new Error('Seek line: `held` "' + held + '" has "' + v + '", which is not a fraction from 0 to 1');
    return n;
  }
  // A time as m:ss or h:mm:ss, in seconds.
  function seconds(t) { return String(t || '0').split(':').reduce(function (n, p) { return n * 60 + Number(p); }, 0); }
  // The line fills the elapsed time's share of the duration.
  function SeekLine(prefix) {
    return function (props) {
      var total = seconds(props.duration), pos = total ? seconds(props.elapsed) / total : 0;
      return h('div', { className: cx('bae-seek', prefix + '-seek', props.off && 'bae-seek-off', props.large && prefix + '-seek-large') },
        h('span', { className: 'bae-seek-time' }, props.elapsed || '0:00'),
        h('div', { className: 'bae-seek-track', role: 'slider', 'aria-label': 'Position', 'aria-valuenow': Math.round(pos * 100), 'aria-disabled': props.off || undefined },
          heldRanges(prefix === 'bae-a' && props.large ? null : props.held).map(function (r, i) { return h('div', { key: i, className: 'bae-seek-held', style: { left: (r[0] * 100) + '%', width: ((r[1] - r[0]) * 100) + '%' } }); }),
          props.off ? null : h('div', { className: 'bae-seek-played', style: { width: (pos * 100) + '%' } }),
          prefix === 'bae-a' && !props.off ? h('div', { className: 'bae-seek-thumb', style: { left: (pos * 100) + '%' } }) : null),
        h('span', { className: 'bae-seek-time' }, props.duration || '0:00'));
    };
  }

  // ---- macOS library ----

  // The open album's head: the title, the artist, the year, each on its own line, the release picker (`releases`, `release`), the edition line (`edition`) and the copy line (`copy`), with the catalogs' popover when catalogs describe the release (`records`, `recordsHover` as `releaseFactsLine` draws them, and `recordsOpen`, which draws the popover open after the header; the panel sets `recordsAnchor` instead, so the header marks its button open and the panel draws the popover), the line saying why this Mac can't play it (`unplayable`), Play and the album's ⋯ (`options`, `optionsOpen`, `highlighted`, a boxed MacMoreMenu). After the ⋯ comes the person's own rating, read-only (`rating`, "4 ★"): nothing while they have not rated the album. The rest of the album's actions, the rating included, are items of the ⋯ menu.
  // The album's read-only rating after its ⋯ or year: "4 ★" under Stars, one filled heart under Heart at three stars or more, nothing under None or while the person has not rated it (or not hearted it). `set`: the heart's and the number's, 'mac' on macOS and 'ios' on the iPhone.
  function albumMark(rating, system, size, className, set) {
    var n = Number(rating || 0);
    if (system === 'none' || !n || (system === 'heart' && n < 3)) return null;
    var mark = system === 'heart' ? h(Heart, { set: set, on: true, size: size }) : h(Stars, { set: set, value: n, size: size, number: true });
    return className ? h('span', { className: className }, mark) : mark;
  }

  // The release's edition line and copy line. When catalogs describe the release (`records`, their names, comma-separated), the lines and an ↗ form one button: `recordsHover` draws its hover plate, and `recordsOpen` or `recordsAnchor` makes it the button the popover hangs from.
  function releaseFactsLine(props) {
    var lines = props.edition || props.copy ? h('div', { className: 'bae-m-albumpanel-facts' }, props.edition ? h('div', null, props.edition) : null, props.copy ? h('div', null, props.copy) : null) : null;
    if (!list(props.records).length) return lines;
    return h('div', { className: cx('bae-m-albumfacts-anchor', (props.recordsOpen || props.recordsAnchor) && 'bae-m-albumfacts-anchor-open') },
      // VoiceOver reads the button as its parts with a comma between, the arrow's the word Identified.
      h('button', { type: 'button', 'aria-label': [props.edition, props.copy, 'Identified'].filter(Boolean).join(', '), className: cx('bae-m-albumfacts', props.recordsHover && 'bae-m-albumfacts-hover') }, lines,
        // The arrow is arrow.up.right in the detail text's font (11.5 points, regular).
        h(Glyph, { set: 'mac', name: 'external', size: 11.5, weight: 'regular', className: 'bae-m-albumfacts-arrow' })));
  }
