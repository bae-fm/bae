  // ---- Explorations: parts for screens bae doesn't have yet ----
  // A release's row on the Storage screen: the release's cover (the album's title, `album`), title, the line under it (`sub`) and its state or size at the end (`trailing`).
  function AndroidListRow(props) {
    return h('div', { className: 'bae-a-librow' },
      h(Artwork, { title: props.album || props.title, size: 'size-android-row-artwork', radius: 'radius-artwork' }),
      h('div', { className: 'bae-a-librow-text' }, h('div', { className: 'bae-a-librow-title' }, props.title), h('div', { className: 'bae-a-librow-sub' }, props.sub)),
      props.trailing ? h('span', { className: 'bae-a-librow-trail' }, props.trailing) : null);
  }
