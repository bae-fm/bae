  // ---- iOS: the camera ----
  // The scanner draws its status bar on black and shows Cancel at the foot, with `instructions` above it when given.
  function IosQRScanner(props) {
    return h('div', { className: 'bae-i-screen bae-i-qrscan', style: { width: Number(props.width || 402), height: Number(props.height || 874) } },
      iosStatusBar({ onfill: true }),
      h('div', { className: 'bae-i-qrscan-foot' },
        props.instructions ? h('div', { className: 'bae-i-qrscan-words' }, props.instructions) : null,
        h(IosButton, { kind: 'tinted' }, 'Cancel')));
  }
