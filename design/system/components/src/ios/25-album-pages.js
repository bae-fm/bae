  // ---- iOS: the camera ----
  // The camera screen that scans a restore code or an invite: the camera's picture fills the screen (drawn black), and at its foot the `instructions` on a scrim, when given, over Cancel.
  function IosQRScanner(props) {
    return h('div', { className: 'bae-i-screen bae-i-qrscan', style: { width: Number(props.width || 402), height: Number(props.height || 874) } },
      h('div', { className: 'bae-i-qrscan-foot' },
        props.instructions ? h('div', { className: 'bae-i-qrscan-words' }, props.instructions) : null,
        h(IosButton, { kind: 'tinted' }, 'Cancel')));
  }

  // The other names an artist's tracks credit them by, under the artist's row: Also credited as, over the names (`names`, comma separated) joined by middle dots, in secondary text.
  function IosArtistOtherNames(props) {
    return h('div', { className: 'bae-i-othernames' }, h('div', { className: 'bae-i-othernames-head' }, 'Also credited as'), h('div', null, list(props.names).join(' · ')));
  }
