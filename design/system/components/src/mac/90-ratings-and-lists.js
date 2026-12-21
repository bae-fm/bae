  // ---- Explorations: parts for screens bae doesn't have yet ----
  // The rating and list components that the Mac app and its Windows and Linux port draw alike, made for the platform P (desktopParts).
  function desktopRatingsLists(P) {
    // A person's small picture, or initials, beside their name (`name`), as a history row ends in whose play it was. `strong` is a playlist header's owner line: the name in the header's semibold, at the size of the text around it.
    function PersonTag(props) {
      return h('span', { className: cx('bae-m-persontag', props.strong && 'bae-m-persontag-strong') },
        h(Avatar, { name: props.name, size: props.strong ? 16 : 18, set: P.glyphs }),
        h('span', { className: props.strong ? null : 'bae-m-persontag-name' }, props.name));
    }
    return { PersonTag: PersonTag };
  }
  desktopParts(MAC, desktopRatingsLists(MAC));
  var MacPersonTag = MAC.PersonTag;
