  // ---- Person pages ----

  // The marks of the sites a person's links go to, each drawn in one colour. A site with no mark of its own gets the globe.
  var SITE_MARKS = {
    Wikipedia: '<text x="8" y="12.5" text-anchor="middle" font-family="Georgia,serif" font-size="12" fill="currentColor">W</text>',
    Website: '<circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M2 8h12M8 2c-2.2 2-2.2 10 0 12M8 2c2.2 2 2.2 10 0 12" fill="none" stroke="currentColor" stroke-width="1.1"/>',
    Bandcamp: '<path d="M1.5 12 5.5 4h9l-4 8z" fill="currentColor"/>',
    Discogs: '<circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.3"/><circle cx="8" cy="8" r="3.6" fill="none" stroke="currentColor" stroke-width="1"/><circle cx="8" cy="8" r="1" fill="currentColor"/>',
    MusicBrainz: '<path d="M8 1.5 2 5v6l6 3.5z" fill="currentColor" opacity=".55"/><path d="M8 1.5 14 5v6L8 14.5z" fill="currentColor"/>',
    YouTube: '<rect x="1" y="3.5" width="14" height="9" rx="2.6" fill="currentColor"/><path d="M6.6 5.8v4.4L10.4 8z" fill="var(--surface)"/>',
    Instagram: '<rect x="2" y="2" width="12" height="12" rx="3.5" fill="none" stroke="currentColor" stroke-width="1.4"/><circle cx="8" cy="8" r="2.8" fill="none" stroke="currentColor" stroke-width="1.4"/><circle cx="11.6" cy="4.4" r=".9" fill="currentColor"/>',
    SoundCloud: '<path d="M5 12V7M7 12V5.5M9 12V5c1.8 0 3.2 1.2 3.4 2.9A2.1 2.1 0 0 1 12.9 12z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/><path d="M3 12V8.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>',
    AllMusic: '<circle cx="8" cy="8" r="6.5" fill="currentColor"/><text x="8" y="11.3" text-anchor="middle" font-family="-apple-system,sans-serif" font-weight="700" font-size="9" fill="var(--surface)">A</text>',
    Wikidata: '<path d="M2 3v10M4 3v10M7 3v10M8.5 3v10M11 3v10M13.5 3v10" stroke="currentColor" stroke-width="1.2"/>',
    Facebook: '<circle cx="8" cy="8" r="6.5" fill="currentColor"/><path d="M8.8 14V8.9h1.6l.3-1.9H8.8V5.9c0-.6.2-.9.9-.9h.9V3.4a11 11 0 0 0-1.4-.1c-1.4 0-2.3.9-2.3 2.4V7H5.4v1.9H7V14" fill="var(--surface)"/>'
  };

  // A site's mark, as a link shows it before the site's name (`site`: Wikipedia, Website, Bandcamp, Discogs, MusicBrainz, YouTube, Instagram, SoundCloud, AllMusic, Wikidata or Facebook; any other site draws the Website globe). It draws in the secondary text colour at `size` points (14 unless given).
  function SiteMark(props) {
    var size = Number(props.size || 14);
    return h('svg', { className: 'bae-sitemark', viewBox: '0 0 16 16', width: size, height: size, 'aria-hidden': true, dangerouslySetInnerHTML: { __html: SITE_MARKS[props.site] || SITE_MARKS.Website } });
  }

  // A phone's person page: the centred header (round picture, name, the other names under it when there are some), the bio in secondary text with its source, the page's sections as children, then Links last as rows, each with its site's mark and no web address.
  function personPagePhone(p, props) {
    var links = list(props.links);
    var pin = props.pinned ? String(props.pinned).split(':') : null;
    var page = h('div', { className: cx('bae-pp', 'bae-pp-' + p.platform) },
      h('div', { className: 'bae-pp-head' },
        h(Artwork, { title: props.name, size: 96, round: true, missing: props.noImage }),
        h('div', { className: 'bae-pp-text' }, h('h1', { className: 'bae-pp-name' }, props.name),
          props.aka ? h('div', { className: 'bae-pp-aka' }, 'Also credited as ' + props.aka) : null)),
      props.bio ? h('p', { className: 'bae-pp-bio' }, props.bio, ' ', h('a', null, 'More')) : null,
      props.source ? h('div', { className: 'bae-pp-src' }, 'From ' + props.source) : null,
      props.children,
      links.length ? h(p.Heading, { title: 'Links' }) : null,
      links.map(function (l) { return h('a', { key: l, className: 'bae-pp-link', role: 'link' }, h(SiteMark, { site: l, size: 18 }), h('span', null, l)); }));
    if (!props.scrolled) return page;
    return h('div', { className: 'bae-pp-scroll' },
      pin ? h('div', { className: 'bae-pp-pin' }, h(p.Heading, { title: pin[0], count: pin[1] })) : null,
      h('div', { style: { marginTop: -Number(props.scrolled) } }, page));
  }
