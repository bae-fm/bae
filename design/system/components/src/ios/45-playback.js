  // ---- iOS playback ----
  // The full player, as an iPhone opens it from the mini player: a card over the whole screen with its grabber, the cover, the title over the artist with More beside them, which opens the track menu without Play (`menu` draws it open over the player, above More, as iOS opens a menu where it fits, with the items in the spec's order and the player still in the accessibility tree; a track `removed` from the library has no More and draws the words Removed from library with no artist and no picture), the line of how far the track has played with the time played and the time left, previous, play or pause and next, the volume, and at its foot Play on…, the queue and repeat. `waiting` turns the system's spinner, at its own size, in play's place while the track waits on storage; the button stays Pause to VoiceOver, which reads Downloading the track… as its value. `noCover` draws the cover's tile with no picture. `casting` draws Play on in the accent while a receiver plays. `noVolume`, playing on a receiver that takes no volume from bae, names where the volume is set in place of the slider.
  function IosFullPlayer(props) {
    var total = seconds(props.duration), done = seconds(props.elapsed);
    var played = total ? Math.min(1, done / total) : 0;
    var left = Math.max(0, total - done);
    var title = props.removed ? 'Removed from library' : props.title;
    var artist = props.removed ? null : props.artist;
    var leftText = '-' + Math.floor(left / 60) + ':' + String(left % 60).padStart(2, '0');
    function btn(icon, label, size, extra) {
      return h('button', { type: 'button', className: cx('bae-i-fp-btn', extra), 'aria-label': label }, iosGlyph(icon, size));
    }
    // While the track menu is open iOS hides the player from the accessibility tree and lists only the menu, so each piece of the player but the menu is hidden, the player's own name with them.
    var hid = props.menu ? { 'aria-hidden': true } : {};
    return h('div', Object.assign({ className: 'bae-i-fullplayer' }, props.menu ? {} : { role: 'dialog', 'aria-label': 'Now playing' }),
      h('div', Object.assign({ style: { display: 'contents' } }, hid), iosStatusBar()),
      h('div', { className: 'bae-i-sheet-grabber', 'aria-hidden': true }),
      h('div', { className: 'bae-i-fp-body' },
        h('div', Object.assign({ style: { display: 'contents' } }, hid), h(Artwork, { title: props.removed ? title : props.album || title, radius: 'radius-cover', missing: props.noCover || props.removed })),
        h('div', { className: 'bae-i-fp-words' },
          h('div', Object.assign({ className: 'bae-i-fp-names' }, hid),
            h('div', { className: 'bae-i-fp-title' }, title),
            artist ? h('div', { className: 'bae-i-fp-artist' }, artist) : null),
          props.removed ? null : iosTrackMore('More', 'bae-i-fp-btn bae-muted', 'icon-large', !!props.menu, { playing: true, goToAlbum: true, hideTrigger: true, place: { bottom: 0, right: 0 } })),
        h('div', Object.assign({ className: 'bae-i-fp-seek' }, hid),
          h('div', { className: 'bae-i-fp-line', role: 'slider', 'aria-label': 'Position', 'aria-valuenow': Math.round(played * 100), 'aria-valuetext': props.elapsed || '0:00' }, h('div', { className: 'bae-i-fp-played', style: { width: (played * 100) + '%' } })),
          h('div', { className: 'bae-i-fp-times' }, h('span', null, props.elapsed || '0:00'), h('span', null, leftText))),
        h('div', Object.assign({ className: 'bae-i-fp-transport' }, hid),
          btn('previous', 'Previous', 'icon-large'),
          h('button', { type: 'button', className: 'bae-i-fp-btn', 'aria-label': props.playing || props.waiting ? 'Pause' : 'Play' },
            props.waiting ? h('span', { 'aria-hidden': true, style: { display: 'flex' } }, h(IosSpinner)) : iosGlyph(props.playing ? 'pause' : 'play', 'icon-large')),
          btn('next', 'Next', 'icon-large')),
        props.noVolume ? h('div', Object.assign({ className: 'bae-i-fp-novolume' }, hid), 'Volume is set on ' + props.noVolume)
          : h('div', Object.assign({ className: 'bae-i-fp-volume' }, hid), iosGlyph('speaker', 'icon-small', { className: 'bae-muted' }),
            h('div', { className: 'bae-i-fp-line', role: 'slider', 'aria-label': 'Volume', 'aria-valuenow': 70, 'aria-valuetext': '70%' }, h('div', { className: 'bae-i-fp-played bae-i-fp-level' }))),
        h('div', Object.assign({ className: 'bae-i-fp-foot' }, hid),
          btn('airplay', 'Play on…', 'icon-large', props.casting ? 'bae-accent' : 'bae-muted'),
          btn('queue', 'Queue', 'icon-large', 'bae-muted'),
          btn('repeat', 'Repeat', 'icon-large', 'bae-muted'))),
      h('div', { className: 'bae-i-home', 'aria-hidden': true }));
  }

  // A receiver, in the Playback settings, as AndroidCastRow on iOS: its kind's SF Symbol (in the accent on the one playing), its name over its kind or Playing, and Disconnect at the end of the one playing. `menu` ends every row in the ellipsis in place of Disconnect: Details… and, on the one playing, Disconnect; `menuOpen` draws that menu open over its button, or, with `menuUp`, upward, as iOS opens it from a row lower on a screen; `menuRight` moves the open menu that many points in from the button's end, for a list with no section around it. `waiting` puts the words of a wait on the receiver (Accept on Kitchen…) in place of its kind, with a spinner before the row's end; `waiting` with no `name` is the list's own wait, a spinner and its words.
  function IosCastRow(props) {
    if (props.waiting && !props.name) return h('div', { className: 'bae-i-castrow bae-i-castrow-wait' }, h(IosSpinner, { label: props.waiting }));
    var glyph = { cast: 'cast', airplay: 'airplay', upnp: 'tv' }[props.kind || 'cast'];
    var control = props.menu ? h(IosMoreMenu, props.menuOpen ? { label: 'Options for ' + props.name, open: true, items: props.active ? 'Details…,Disconnect' : 'Details…', place: props.menuUp ? { bottom: -10, right: Number(props.menuRight || 0) } : { top: -10, right: Number(props.menuRight || 0) } } : { label: 'Options for ' + props.name })
      : props.active ? h(IosButton, { kind: 'plain' }, 'Disconnect') : null;
    var words = [h('span', { key: 'i', className: cx('bae-i-castrow-icon', props.active ? 'bae-accent' : 'bae-muted') }, iosGlyph(glyph, 'icon-large')),
      h('span', { key: 't', className: 'bae-i-castrow-text' }, h('span', { className: 'bae-i-castrow-name' }, props.name),
        h('span', { className: props.active && !props.waiting ? 'bae-i-castrow-state' : 'bae-i-castrow-kind' }, props.waiting || (props.active ? 'Playing' : CAST_KIND[props.kind || 'cast'])))];
    // A row with a spinner or a control at its end is two things, as the app draws it: the row's own button, and what stands beside it.
    if (!props.waiting && !control) return h('div', { className: 'bae-i-castrow', role: !props.active ? 'button' : null }, words);
    return h('div', { className: 'bae-i-castrow' },
      h('div', { className: 'bae-i-castrow-tap', role: !props.active ? 'button' : null }, words),
      props.waiting ? h(IosSpinner) : null,
      control);
  }

  // The alert when playback pauses at the end of a side or disc: `kind` side or disc, `label` its name; `countdown`, the seconds until the next one starts; the switch that turns the pause between sides off, and `unchecked` draws it off, with where to turn the pause back on.
  function IosSidePause(props) {
    var disc = props.kind === 'disc';
    return h(IosAlert, { title: (disc ? 'Disc ' : 'Side ') + (props.label || (disc ? '1' : 'A')) + ' ended', message: 'Playback is paused. Press Play to continue.', buttons: [{ label: 'Close' }, { label: 'Play', preferred: true }] },
      props.countdown ? h('div', { className: 'bae-i-sidepause-detail' }, 'The next ' + (disc ? 'disc' : 'side') + ' starts in ' + props.countdown + ' seconds.') : null,
      h('div', { className: 'bae-i-sidepause-switch' }, h('span', null, disc ? 'Pause between discs' : 'Pause between sides'), h(IosSwitch, { on: !props.unchecked, label: disc ? 'Pause between discs' : 'Pause between sides' })),
      props.unchecked ? h('div', { className: 'bae-i-sidepause-detail' }, 'You can turn this back on in ',
        h('span', { className: 'bae-i-sidepause-settings' }, 'Settings › Playback.')) : null);
  }

  // A code the person reads off a receiver's screen and types: one box per digit (`digits`, which core states). The field rings the box where the next digit goes while the field is `focused`, and shows each digit as the person types it. `state`: normal, focused, error, off. What's wrong (`error`) goes under the boxes, in red; `waiting` names a wait under them, after a spinner, such as Pairing….
  function IosPinField(props) {
    var state = props.state || 'normal';
    var n = props.digits || 4;
    var value = String(props.value || '');
    var isError = state === 'error';
    var cells = [];
    for (var i = 0; i < n; i++) {
      cells.push(h('span', { key: i, className: cx('bae-i-pin-cell', state === 'focused' && i === Math.min(value.length, n - 1) && 'bae-i-pin-cell-focused', isError && 'bae-i-pin-cell-error') }, value.charAt(i)));
    }
    return h('div', { className: 'bae-i-pin' },
      h('div', { role: 'textbox', 'aria-label': props.label || 'PIN', 'aria-disabled': state === 'off' ? true : null, className: cx('bae-i-pin-cells', state === 'off' && 'bae-off') }, cells),
      isError && props.error ? h('div', { className: 'bae-i-pin-note bae-tone-danger' }, props.error) : null,
      props.waiting ? h('div', { className: 'bae-i-pin-note' }, h(IosSpinner, { label: props.waiting })) : null);
  }

  // A pull-down button in a bar, as iOS draws one: the choice it shows (the children) and a chevron after it, in the accent, which opens a menu of the other choices. `tinted`: a pop-up button among words, as the album page's release: a capsule on the accent's tint in the detail size, with the up-down chevron of a choice its menu changes.
  function IosPullDownButton(props) {
    return h('button', { type: 'button', 'aria-haspopup': 'menu', className: cx('bae-i-pulldown', props.tinted && 'bae-i-pulldown-tinted') }, h('span', null, props.children), iosGlyph(props.tinted ? 'updown' : 'down', 'icon-small'));
  }

  IosFullPlayer.iosOverlay = true;
  IosSidePause.iosOverlay = true;
