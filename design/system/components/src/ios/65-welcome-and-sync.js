  // ---- iOS: welcome ----
  // The welcome screen's two ways in, each a large button across the screen: Scan code, filled, and Enter code, neutral.
  function IosWelcomeActions() {
    return h('div', { className: 'bae-i-welcome-actions' },
      h(IosButton, { large: true }, 'Scan code'),
      h(IosButton, { kind: 'neutral', large: true }, 'Enter code'));
  }

  // `state` as AndroidWelcomeLibraryList'.
  function IosWelcomeLibraries(props) {
    var s = props.state || '';
    var removing = s === 'removing';
    return h(IosSection, { title: 'Your libraries' },
      h(IosList, null,
        removing
          ? h(IosRow, { title: 'Home music', subtitle: 'Leaving the library…' }, h(IosProgressRing, { turns: true, label: 'Loading' }))
          : h(IosRow, { title: 'Home music', button: true }, h(IosMoreMenu, { label: 'Options for Home music', open: !!props.menu, items: props.menu,
            // iOS opens this menu upward over its button.
            place: { bottom: -10, right: -5 } })),
        h(IosRow, { title: 'Odile’s records', button: true, off: removing }, h(IosMoreMenu, { label: 'Options for Odile’s records', off: removing })),
        s === 'damaged-join' ? h(IosRow, { title: 'Unfinished join that cannot be read', subtitle: '3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81' }, h(IosButton, { kind: 'plain' }, 'Discard…')) : null,
        s === 'unreadable' ? h(IosRow, { title: 'Library that cannot be read', subtitle: '6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14' }, h(IosButton, { kind: 'plain' }, 'Remove…')) : null,
        h(IosRow, { title: 'Add library', action: true, icon: 'add', off: removing })));
  }

  // The welcome screen's content, as AndroidWelcomeHome's: the logo and tagline over the libraries on this iPhone, then the children; `empty` puts IosWelcomeActions at the foot of the screen under a larger logo. `menu` opens the first library's menu with those items (words joined by commas).
  function IosWelcomeHome(props) {
    if (props.empty) {
      return h('div', { className: 'bae-i-welcome-home bae-i-welcome-home-empty' },
        h('div', { className: 'bae-i-welcome-home-brand' },
          h(Logo, { size: 150, bob: true, glow: true }),
          h('div', { className: 'bae-i-welcome-tagline' }, 'Your music, everywhere')),
        h(IosWelcomeActions));
    }
    return h('div', { className: 'bae-i-welcome-home' },
      h('div', { className: 'bae-i-welcome-home-logo' }, h(Logo, { size: 96, bob: true, glow: true })),
      h('div', { className: 'bae-i-welcome-tagline' }, 'Your music, everywhere'),
      h(IosWelcomeLibraries, { state: props.state, menu: props.menu }),
      props.children);
  }
