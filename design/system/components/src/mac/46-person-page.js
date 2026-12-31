  // ---- Desktop person pages ----

  function desktopPersonPages(P) {
    // A page's links to other sites, as a person page's sidebar and an album's Details list them: one row for each site, its 14pt mark then its name in the accent, 3pt between rows, with no label, no web address and no arrow. The Mac left-aligns the mark in its column, and GPUI centers it. `links`: the site names, comma-separated, in order.
    function SiteLinks(props) {
      var links = list(props.links);
      if (!links.length) return null;
      return h('div', { className: 'bae-m-sitelinks' },
        links.map(function (l) {
          return h(P.Item, { key: l, startLead: P.glyphs === 'mac', lead: h(SiteMark, { site: l, set: P.glyphs }) },
            h('a', { className: 'bae-m-person-link', role: 'link' }, l));
        }));
    }

    // A person's page in the browse split's card: a sidebar down the right from the top, with the page's ⋯ menu (Edit…, Merge…) and the person's links, each with its site's mark and no web address, with no label over them; beside it the header (the round picture and the name, nothing else, and the person's other names under the name when they have some, `aka`), the bio in secondary text with its source (`bio`, `source`: From Wikipedia), Discogs’ data notice when the bio or the picture is from Discogs (`discogsNotice`, `DiscogsDataNotice`), then the page's sections as children: section headings with a count over tiles (`ArtistAlbumGrid`) or rows (`LibraryRow`).
    // `links`: the site names, comma-separated, in the order the sidebar lists them. `noImage`: a person bae has no picture of. `opensPictures`: that person links a record, so the empty picture is a button. `menuOpen` draws the ⋯ menu open, `highlighted` the item under the pointer. `scrolled`: the page scrolled this many points, with `pinned` (`Works:2`, a heading's title and count) the section heading held at the top of the card while its rows scroll under it.
    function PersonPage(props) {
      var pin = props.pinned ? String(props.pinned).split(':') : null;
      var side = h('aside', { className: 'bae-m-person-side' },
        h('div', { className: 'bae-m-person-more' }, h(P.MoreMenu, { label: 'More', items: 'Edit…,Merge…', open: props.menuOpen, highlighted: props.highlighted })),
        h(P.SiteLinks, { links: props.links }));
      var main = h('div', { className: 'bae-m-person-main' },
        h('div', { className: 'bae-m-person-head' },
          personHeadPicture(props, 120),
          h('div', { className: 'bae-m-person-text' }, h('h1', { className: 'bae-m-person-name' }, props.name), props.aka ? h('div', { className: 'bae-muted bae-m-detail' }, 'Also known as ' + props.aka) : null)),
        props.bio ? h(PersonBio, { className: 'bae-m-person-bio', text: props.bio }) : null,
        props.source ? h('div', { className: 'bae-m-person-src' }, 'From ' + props.source) : null,
        props.discogsNotice ? h('div', { className: 'bae-m-person-notice' }, h(P.DiscogsDataNotice)) : null,
        props.children);
      var page = h('div', { className: 'bae-m-person' }, side, main);
      if (!props.scrolled) return page;
      var held = pin ? h('div', { key: 'pin', className: 'bae-m-person-pin' }, h(P.ListHeading, { title: pin[0], count: pin[1] })) : null;
      var scrolled = h('div', { key: 'page', style: { marginTop: -Number(props.scrolled) } }, page);
      // Windows and Linux lay the held heading over the page, so its words come after the page's.
      return h('div', { className: 'bae-m-person-scroll' }, P === GPUI ? [scrolled, held] : [held, scrolled]);
    }
    return { SiteLinks: SiteLinks, PersonPage: PersonPage };
  }
  desktopParts(MAC, desktopPersonPages(MAC));
  var MacSiteLinks = MAC.SiteLinks, MacPersonPage = MAC.PersonPage;
