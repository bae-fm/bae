  // ---- Both ----

  // The QR codes the apps' shots draw, a row of modules per string (1 a dark module), without the quiet zone, so a phone's camera reads the board's code as it reads the app's. All are at the low error-correction level the apps encode at.
  // The Mac's, by the text each holds, as Core Image encodes it (QRCode.swift), version 2: the pairing code of the component's own shot, then the device and invite codes Add device's and the invite's shots show.
  var MAC_QR = {
    'bae-pairing-4F7K-2M9Q': [
      '1111111000100101101111111',
      '1000001001000101001000001',
      '1011101010010010001011101',
      '1011101001001101101011101',
      '1011101001001101101011101',
      '1000001000111000001000001',
      '1111111010101010101111111',
      '0000000010010000100000000',
      '1110111110001101111000100',
      '1010000001011111111000011',
      '1111111010111010010111111',
      '1111010011101101111111000',
      '1011001000110010011000001',
      '0010100100110001111000111',
      '1010101111100100011001111',
      '0111010010010001001100011',
      '1000001110101001111111001',
      '0000000010011100100011011',
      '1111111011011011101010111',
      '1000001011001111100010001',
      '1011101010010010111110000',
      '1011101000110010110011010',
      '1011101010100101100111101',
      '1000001010010000010000010',
      '1111111011001001101000011'
    ],
    'CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567': [
      '1111111001000010001111111',
      '1000001011011111101000001',
      '1011101001110111101011101',
      '1011101011010100101011101',
      '1011101000101011101011101',
      '1000001010100100001000001',
      '1111111010101010101111111',
      '0000000000001000100000000',
      '1111101111101111010101010',
      '0111000011000010110000101',
      '1010101111011110110000010',
      '0010000101110110111110101',
      '0011001011011100100011000',
      '1011110100101111010100110',
      '1000001111101111111010100',
      '1011010100101010111100110',
      '1010111100110001111111001',
      '0000000010011011100010100',
      '1111111010001011101010100',
      '1000001001010100100010100',
      '1011101010111001111110001',
      '1011101010100101000101111',
      '1011101010110001110101101',
      '1000001010101100110110000',
      '1111111010000100001100001'
    ],
    'CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567': [
      '1111111000100001101111111',
      '1000001011100111001000001',
      '1011101010000110001011101',
      '1011101001001000101011101',
      '1011101011101100101011101',
      '1000001010101010001000001',
      '1111111010101010101111111',
      '0000000010110000000000000',
      '1101001100011110101110110',
      '0100110011011110101100000',
      '0010011000011001110111111',
      '1110000111111000110000101',
      '0000011000111111000000111',
      '0110100000010111101100001',
      '1001111100011110001011010',
      '0110000100110110100000101',
      '1100101110110110111110001',
      '0000000011110101100010101',
      '1111111011101000101011000',
      '1000001001101100100010011',
      '1011101001001000111111111',
      '1011101011011001011001100',
      '1011101000110110110010101',
      '1000001010100010111000001',
      '1111111010100111101111101'
    ]
  };
  // The Windows and Linux app's, by the text each holds, as the `qrcode` crate encodes it (qr_code.rs): the same three codes as the Mac's, in that crate's choice of segments and mask.
  var GPUI_QR = {
    'bae-pairing-4F7K-2M9Q': [
      '1111111011101101001111111',
      '1000001011100010101000001',
      '1011101010110001001011101',
      '1011101011010010101011101',
      '1011101000000011001011101',
      '1000001010011100101000001',
      '1111111010101010101111111',
      '0000000001001010100000000',
      '1100111000010011000101111',
      '0011000001101000100011000',
      '0001001010011001001100100',
      '0010000110110010011011100',
      '1001011010101100111100101',
      '1111110010000101000011100',
      '0001101110000001100010100',
      '0000000011101010001000111',
      '1101101110110110111111101',
      '0000000011001010100010000',
      '1111111000111111101011100',
      '1000001010010100100010100',
      '1011101010001100111110111',
      '1011101001100110001000011',
      '1011101000000000111100110',
      '1000001011001010001100110',
      '1111111010010110011100111'
    ],
    'CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567': [
      '1111111001000010001111111',
      '1000001011011111101000001',
      '1011101001110111101011101',
      '1011101011010100101011101',
      '1011101000101011101011101',
      '1000001010100100001000001',
      '1111111010101010101111111',
      '0000000000001000100000000',
      '1111101111101111010101010',
      '0111000011000010110000101',
      '1010101111011110110000010',
      '0010000101110110111110101',
      '0011001011011100100011000',
      '1011110100101111010100110',
      '1000001111101111111010100',
      '1011010100101010111100110',
      '1010111100110001111111001',
      '0000000010011011100010100',
      '1111111010001011101010100',
      '1000001001010100100010100',
      '1011101010111001111110001',
      '1011101010100101000101111',
      '1011101010110001110101101',
      '1000001010101100110110000',
      '1111111010000100001100001'
    ],
    'CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567': [
      '1111111000100001101111111',
      '1000001011100111001000001',
      '1011101010000110001011101',
      '1011101001001000101011101',
      '1011101011101100101011101',
      '1000001010101010001000001',
      '1111111010101010101111111',
      '0000000010110000000000000',
      '1101001100011110101110110',
      '0100110011011110101100000',
      '0010011000011001110111111',
      '1110000111111000110000101',
      '0000011000111111000000111',
      '0110100000010111101100001',
      '1001111100011110001011010',
      '0110000100110110100000101',
      '1100101110110110111110001',
      '0000000011110101100010101',
      '1111111011101000101011000',
      '1000001001101100100010011',
      '1011101001001000111111111',
      '1011101011011001011001100',
      '1011101000110110110010101',
      '1000001010100010111000001',
      '1111111010100111101111101'
    ]
  };
  // Android's, by the text each holds, as ZXing encodes it (QRCodeImage), version 3: the invite code with no S3 key that the component's own shot and the invite's shot draw, then the device code Add device's shot shows.
  var ANDROID_QR = {
    'CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567ABCDEFGHIJKLMNOPQRSTUVWXYZ234567': [
      '11111110001011110110001111111',
      '10000010101001111011001000001',
      '10111010000011101110101011101',
      '10111010111011110110101011101',
      '10111010010000011000001011101',
      '10000010110111110010101000001',
      '11111110101010101010101111111',
      '00000000011101010101100000000',
      '11111011110110101001110101010',
      '01100100101011101111001111110',
      '01011011101010110101111011101',
      '00101100100010111011110101101',
      '10001011111101001000100100000',
      '00101000100110100001110001100',
      '10001110000011101010000111100',
      '01111000101101111001001111111',
      '10011011110111011000110101000',
      '10111001110000100111000000101',
      '10111010111101001101101110111',
      '10010000000010011101101101001',
      '10111110000001101000111111010',
      '00000000110110100101100011011',
      '11111110111111110111101011111',
      '10000010001011111010100011011',
      '10111010111111000000111111010',
      '10111010101011101001001101011',
      '10111010111111110101111010110',
      '10000010111000101001000011011',
      '11111110111000011001111100110'
    ],
    'CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567ABCDEFGHIJKLMNOPQRSTUVWXYZ234567': [
      '11111110001011110110001111111',
      '10000010101001111011001000001',
      '10111010000011101110101011101',
      '10111010111011110110101011101',
      '10111010010000011000001011101',
      '10000010110111110010101000001',
      '11111110101010101010101111111',
      '00000000011101010101100000000',
      '11111011110110101001110101010',
      '01000000101011101111001111110',
      '00111011001010110101111011101',
      '11111100100010111011110101100',
      '11101111011101001000100100001',
      '11111101010110100001110001110',
      '10100010011011101010000111101',
      '00100101111101111001001111110',
      '11000110110111011000110101011',
      '11001101000000100111000000101',
      '10110011101101001101101110111',
      '10010001011010011101101101001',
      '10101011001001101000111111010',
      '00000000111110100101100011011',
      '11111110110111110111101011111',
      '10000010010011111010100011011',
      '10111010101111000000111111010',
      '10111010101011101001001101011',
      '10111010110111110101111010110',
      '10000010101000101001000011011',
      '11111110101000011001111100110'
    ]
  };
  // Each module is 360/105 pt, the side a phone's camera was measured to need, inside the standard's quiet zone of four modules, and the whole square, quiet zone and all, is the QR code.
  var QR_MODULE = 360 / 105, QR_QUIET = 4;
  // The code as Android's QRCodeImage holds it: a bitmap of one pixel per module, the quiet zone included, as a PNG.
  var qrBitmaps = {};
  function qrBitmap(rows) {
    var key = rows.join('/');
    if (!qrBitmaps[key]) {
      var whole = rows.length + 2 * QR_QUIET, canvas = document.createElement('canvas'), context = canvas.getContext('2d');
      canvas.width = canvas.height = whole;
      context.fillStyle = '#FFFFFF';
      context.fillRect(0, 0, whole, whole);
      context.fillStyle = '#000000';
      for (var y = 0; y < rows.length; y++) for (var x = 0; x < rows.length; x++) if (rows[y].charAt(x) === '1') context.fillRect(x + QR_QUIET, y + QR_QUIET, 1, 1);
      qrBitmaps[key] = canvas.toDataURL('image/png');
    }
    return qrBitmaps[key];
  }
  // The code's dark modules as rects on a grid of one unit per module, each a little wider so no seam shows between neighbours.
  function qrCells(rows) {
    var cells = [];
    for (var y = 0; y < rows.length; y++) for (var x = 0; x < rows.length; x++) if (rows[y].charAt(x) === '1') cells.push(h('rect', { key: x + '-' + y, x: x, y: y, width: 1.02, height: 1.02 }));
    return cells;
  }
  function QrPicture(props) {
    var rows = props.rows, n = rows.length;
    if (props.module) {
      // Both apps' frames land the code's side on a whole pixel, two to the point: the side its modules need, rounded to the half point.
      var whole = n + 2 * QR_QUIET, side = Math.round(whole * props.module * 2) / 2;
      // Android scales its bitmap to that side with no filtering, so each device pixel takes the module under its centre.
      if (props.bitmap) return h('div', { className: 'bae-scan-qr bae-scan-qr-bitmap', role: 'img', 'aria-label': 'QR code' },
        h('img', { src: qrBitmap(rows), width: side, height: side, alt: '', style: { display: 'block', imageRendering: 'pixelated' } }));
      // The Mac's QRCode puts each module's edges on the pixel grid: edge i, counted from the code's corner with the quiet zone's modules, is i modules from the corner, rounded to the pixel.
      var edge = function (i) { return Math.round(i * props.module * 2) / 2; }, cells = [];
      for (var y = 0; y < n; y++) for (var x = 0; x < n; x++) if (rows[y].charAt(x) === '1') {
        var left = edge(x + QR_QUIET), top = edge(y + QR_QUIET);
        cells.push(h('rect', { key: x + '-' + y, x: left, y: top, width: edge(x + QR_QUIET + 1) - left, height: edge(y + QR_QUIET + 1) - top }));
      }
      return h('div', { className: 'bae-scan-qr bae-scan-qr-modules', role: 'img', 'aria-label': 'QR code' },
        h('svg', { width: side, height: side, viewBox: '0 0 ' + side + ' ' + side, 'aria-hidden': true, shapeRendering: 'crispEdges' }, cells));
    }
    var size = Number(props.size || 200);
    return h('div', { className: 'bae-scan-qr' },
      h('svg', { width: size, height: size, viewBox: '0 0 ' + n + ' ' + n, role: 'img', 'aria-label': 'QR code', shapeRendering: 'crispEdges' }, qrCells(rows)));
  }
  // Without `size`, a code is as wide as its modules need, as the apps draw it. `code` is the text the QR code holds, one of `codes`', the symbols the platform's app encodes (MAC_QR, GPUI_QR or ANDROID_QR). On Android, `size` is the side of the whole code, quiet zone included, as QRCodeImage draws it; on the Mac, it sets the picture's side on a printed page.
  function ScanCode(prefix, codes) {
    return function (props) {
      var rows = codes[props.code || (prefix === 'bae-a' ? 'CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567ABCDEFGHIJKLMNOPQRSTUVWXYZ234567' : 'bae-pairing-4F7K-2M9Q')];
      var qr = props.size == null ? { rows: rows, module: QR_MODULE, bitmap: prefix === 'bae-a' }
        : prefix === 'bae-a' ? { rows: rows, module: Number(props.size) / (rows.length + 2 * QR_QUIET), bitmap: true }
        : { rows: rows, size: props.size };
      return h('div', { className: 'bae-scan ' + prefix + '-scan' },
        props.instruction ? h('div', { className: 'bae-scan-text' }, props.instruction) : null,
        h(QrPicture, qr),
        h('div', { className: 'bae-scan-buttons' }, kids(props.children)));
    };
  }
  // The six digits two devices both show while one lets the other in, so the person can check they match: large, spaced in two groups of three, centred. `waiting` says what the device is waiting for, beside a spinner so the screen shows it's still checking, ending in an ellipsis. `dialog` sets it a step further from the line above it, inside a dialog or sheet; on Android it's also the smaller size.
  function MatchCode(prefix, Spin) {
    return function (props) {
      return h('div', { className: cx(prefix + '-code', props.dialog && prefix + '-code-dialog') },
        h('div', { className: prefix + '-code-digits' }, props.code),
        // iOS draws its spinner at its one size.
        props.waiting ? h(Spin, { size: prefix === 'bae-i' ? undefined : 16, label: props.waiting }) : null);
    };
  }

  // A bar's track and fill. `value` is 0 to 1, or null for a wait of no known length, a moving bar; `android` draws Material's bar, with a gap before its end dot. `label` names it for a screen reader (what it measures: "Pinning", "Finding libraries"): VoiceOver and TalkBack read a bar by its name, so every bar has one. `className` is for the caller's layout.
  function ProgressBar(props) {
    var known = props.value != null;
    return h('div', { className: cx('bae-progress-track', props.android && 'bae-progress-android', props.className), role: 'progressbar', 'aria-label': props.label, 'aria-valuenow': known ? Math.round(props.value * 100) : undefined },
      h('div', { className: cx('bae-progress-fill', !known && 'bae-progress-moving'), style: known ? { width: (props.value * 100) + '%' } : null }));
  }
  function StatusChip(props) {
    return h('span', { className: cx('bae-chip', props.android && 'bae-a-chip', props.ios && 'bae-i-chip', props.appearance && 'bae-chip-' + props.appearance, 'bae-tone-' + (props.tone || 'neutral')) }, props.children);
  }

  // The glyph each tone leads with, a ring with its mark inside, the one form every status glyph takes: BaeKit's `StatusTone.symbol` (SF Symbols) on macOS, Status.kt's `StatusTone.icon` on Android.
  // On macOS each tone's SF Symbol from the SF table, drawn through Glyph: info.circle, checkmark.circle and exclamationmark.circle (warning and danger alike, told apart by colour).
  var STATUS_SF = { info: 'info', success: 'checkcircle', warning: 'warning', danger: 'warning' };
  // The ring with its solid mark that Android's notices lead with (Status.kt's StatusRingIcons), across a 20-unit box: assets/Symbols' ring, and each tone's mark from there, each mark a filled shape.
  var RING_DRAWING = { ring: SYMBOL_DRAWING.ring, info: SYMBOL_DRAWING['ring-mark-info'], success: SYMBOL_DRAWING['ring-mark-success'], warning: SYMBOL_DRAWING['ring-mark-bang'], danger: SYMBOL_DRAWING['ring-mark-bang'] };
  var STATUS_MATERIAL = { info: 'info', success: 'check_circle', warning: 'error', danger: 'error' };
  // A tone's glyph in the tone's colour; set="mac" for macOS, set="gpui" for Windows and Linux (Glyph's Material Symbol for the same name), set="ring" for the ring an Android notice leads with, none for Android's Material symbol. `muted` draws it in secondary text. Neutral, accent and activity have none.
  // On macOS `size` (an icon role or points), `weight` and `frame` are what the app's caller sets, as SwiftUI sizes the SF Symbol by the caller's font and lays it out in the caller's frame; `label` is the name VoiceOver reads where the app gives the glyph one. Elsewhere `size` is an icon role, and `inline` (the ring) sizes it at 1.19 times the text beside it instead.
  function StatusGlyph(props) {
    var tone = props.tone;
    if (!STATUS_MATERIAL[tone]) return null;
    var cls = cx('bae-status-glyph', 'bae-tone-' + tone, props.muted && 'bae-status-glyph-muted', props.inline && 'bae-status-glyph-inline', props.className);
    if (props.set === 'mac' || props.set === 'gpui') return h(Glyph, { set: props.set, name: STATUS_SF[tone], size: props.size, weight: props.weight, frame: props.frame, label: props.label, className: cls });
    if (props.set === 'ring') return h('svg', { className: cls, style: props.inline ? null : iconBox(props.size), viewBox: RING_DRAWING.ring.viewBox, 'aria-hidden': true, fill: 'currentColor' },
      symbolPaths(RING_DRAWING.ring), symbolPaths(RING_DRAWING[tone]));
    return h(MSymbol, { name: STATUS_MATERIAL[tone], size: props.size, className: cls, fill: 'currentColor' });
  }
  // The tinted box MacNotice and AndroidNotice draw in: its text the size of the screen it sits in (13 on a Mac, 14 on Android); `icon` (on unless false) leads with the tone's glyph at 1.19 times that, at the top left, level with the first line. Neutral has none. A Mac notice draws the tone's SF Symbol, an Android notice its ring.
  // `look.quiet` draws it with no fill, the screen's text; `look.centered` centres everything in the space it's given (a view that failed whole), its glyph drawn by the caller in the title line (noticeGlyph); `look.stage` is for the lightbox's dark stage: the stage's text colours, and the caller passes `stage` to the notice's buttons; `look.platform` is the app's own class (bae-m-notice-box or bae-a-notice-box). `look.android` leads with Android's ring (`set: 'ring'`) in place of the macOS glyph.
  // The notice's glyph; centred, grey, in front of the title (it says something went wrong and nothing more).
  // A Mac notice sets its SF Symbol semibold at 1.19 times the words beside it, as MacNotice's glyphFont: the body text, or a centred notice's heading, whose glyph MacNotice frames one heading line tall. `look.set` is the desktop notice's Glyph set: `mac`, or `gpui` for the Windows and Linux app's notice, which draws the Material Symbol at the same size.
  // At the iPhone notice's icon size the system gives the circular glyph 80 pixels of width at 3x, so the notice text starts after that frame.
  function noticeGlyph(tone, icon, look) {
    if (icon === false || !STATUS_MATERIAL[tone]) return null;
    var muted = !!look.centered;
    return h('span', { className: 'bae-notice-icon' }, look.android
      ? h(StatusGlyph, { tone: tone, set: 'ring', inline: true, muted: muted })
      : look.ios ? h(StatusGlyph, { tone: tone, set: 'mac', size: tokenPoints('icon-large-ios'), weight: 'semibold', frame: [80 / 3, null], muted: muted })
      : h(StatusGlyph, { tone: tone, set: look.set, size: 1.19 * tokenPoints(look.centered ? 'type-heading-size' : 'type-body-size'), weight: 'semibold', frame: look.centered ? [null, tokenPoints('type-heading-line-height')] : null, muted: muted }));
  }
  function NoticeBox(tone, icon, body, look) {
    var quiet = look.quiet;
    var glyph = look.centered ? null : noticeGlyph(tone, icon, look);
    return h('div', { className: cx('bae-notice', 'bae-tone-' + tone, look.platform, glyph && 'bae-notice-with-icon', quiet && 'bae-notice-quiet', look.centered && 'bae-notice-centered', look.compact && 'bae-notice-compact', look.stage && 'bae-notice-stage') }, glyph, glyph ? h('div', { className: 'bae-notice-body' }, body) : body);
  }
  // The notice's words: a title (bold only under a subtitle), the subtitle saying what to do, or the caller's own children.
  function noticeWords(props) {
    return [
      props.title != null ? h('div', { key: 't', className: cx('bae-notice-title', props.subtitle && 'bae-notice-title-strong') }, props.opens ? h('span', { role: 'button' }, props.title) : props.title) : null,
      props.subtitle ? h('div', { key: 's', className: 'bae-notice-subtitle' }, props.subtitle) : null,
      props.children != null ? h(React.Fragment, { key: 'c' }, props.children) : null];
  }
