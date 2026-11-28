  // ---- Explorations: parts for screens bae doesn't have yet ----
  // A person's small picture, or initials, beside their name (`name`), as a history row ends in whose play it was. `strong` is a playlist header's owner line: the name in the header's semibold, at the size of the text around it.
  function MacPersonTag(props) {
    return h('span', { className: cx('bae-m-persontag', props.strong && 'bae-m-persontag-strong') },
      h(Avatar, { name: props.name, size: props.strong ? 16 : 18 }),
      h('span', { className: props.strong ? null : 'bae-m-persontag-name' }, props.name));
  }
  // A row of a history or playlist list: when or position, cover, title, artist · album, who, length.
  function MacListRow(props) {
    // `wide`: more room at the end, for a row that ends in a person (History). `cover`: the cover's size, 32pt unless given (40 on a playlist's page in the side pane). While the owner drags a playlist's row, `lifted` is the row left in its place, faded, and `dragging` the copy under the pointer, raised over the rows. `hanging`: the leading column hangs in the margin left of the row, right-aligned and `leadWidth` wide (20pt for a number; History's times need more), so the covers start at the list's edge, and the credit line sits 3pt under the title (a playlist's page in the side pane).
    var lw = props.hanging ? Number(props.leadWidth || 20) : null;
    return h('div', { style: lw != null ? { marginLeft: -(lw + 10) } : null, className: cx('bae-m-lrow', props.hover && 'bae-m-lrow-hover', props.wide && 'bae-m-lrow-wide', props.hanging && 'bae-m-lrow-hanging', props.lifted && 'bae-m-lrow-lifted', props.dragging && 'bae-m-lrow-dragging') },
      props.lead ? h('span', { className: 'bae-muted bae-num bae-m-lrow-lead', style: lw != null ? { width: lw } : null }, props.lead) : null,
      h(Artwork, { title: props.album || props.title, size: props.cover ? Number(props.cover) : 32, radius: props.cover ? 'radius-artwork' : 'radius-bar' }),
      h('div', { style: { flex: 1, minWidth: 0 } }, h('div', { className: 'bae-ellipsis', style: { fontWeight: 'var(--type-row-title-weight)' } }, props.title), h('div', { className: 'bae-muted bae-ellipsis bae-m-detail bae-m-lrow-sub' }, props.sub)),
      props.who ? h(MacPersonTag, { name: props.who }) : null,
      props.duration ? h('span', { className: 'bae-muted bae-num bae-m-detail', style: { width: 40, textAlign: 'right' } }, props.duration) : null,
      // `remove`: the label of a button that takes the row out of its list (the queue's Remove from queue), which shows at the row's end while the pointer is over the row (`hover`).
      props.remove && props.hover ? h(MacIconButton, { icon: 'close', size: 'small', small: true, label: props.remove }) : null);
  }
