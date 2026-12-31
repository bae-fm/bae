  // ---- Person pages ----
  // The count after a section heading's title: how many the section lists and, when the library lacks some of them, how many it holds (`inLibrary`).
  function sectionCount(props) { return props.inLibrary != null ? props.count + ', ' + props.inLibrary + ' in your library' : props.count; }
  // The name a screen reader gives a row or tile: its words, then Not in your library for an album or work that the library lacks.
  function rowName(words, notInLibrary) { return words.concat(notInLibrary ? 'Not in your library' : null).filter(Boolean).join(', '); }

  // The marks of the sites a page's links go to, each drawn in one colour. Every mark is scaled and centred so it covers the area of a 14-unit square and fits the 16-unit box, so wide marks and round ones look the same size. The globe is for every other site: MusicBrainz, the sites whose owner's terms do not allow their logo as bae draws it, and any other address, such as an artist's own website. apps/BaeKit/SiteMarks.md records each mark's source and terms.
  var SITE_MARKS = {
    'Bandcamp': '<path transform="matrix(0.6667 0 0 0.6667 0.000 0.000)" d="M0 18.75l7.437-13.5H24l-7.438 13.5H0z" fill="currentColor"/>',
    'Deezer': '<path transform="matrix(0.5833 0 0 0.5833 1.000 1.000)" d="M.693 10.024c.381 0 .693-1.256.693-2.807 0-1.55-.312-2.807-.693-2.807C.312 4.41 0 5.666 0 7.217s.312 2.808.693 2.808ZM21.038 1.56c-.364 0-.684.805-.91 2.096C19.765 1.446 19.184 0 18.526 0c-.78 0-1.464 2.036-1.784 5-.312-2.158-.788-3.536-1.325-3.536-.745 0-1.386 2.704-1.62 6.472-.442-1.932-1.083-3.145-1.793-3.145s-1.35 1.213-1.793 3.145c-.242-3.76-.874-6.463-1.628-6.463-.537 0-1.013 1.378-1.325 3.535C6.938 2.036 6.262 0 5.474 0c-.658 0-1.247 1.447-1.602 3.665-.217-1.291-.546-2.105-.91-2.105-.675 0-1.221 2.807-1.221 6.272 0 3.466.546 6.273 1.221 6.273.277 0 .537-.476.736-1.273.32 2.928.996 4.938 1.776 4.938.606 0 1.143-1.204 1.507-3.11.251 3.622.875 6.195 1.602 6.195.46 0 .875-1.023 1.187-2.677C10.142 21.6 11 24 12.004 24c1.005 0 1.863-2.4 2.235-5.822.312 1.654.727 2.677 1.186 2.677.728 0 1.352-2.573 1.603-6.195.364 1.906.9 3.11 1.507 3.11.78 0 1.455-2.01 1.775-4.938.208.797.46 1.273.737 1.273.675 0 1.22-2.807 1.22-6.273-.008-3.457-.553-6.272-1.23-6.272ZM23.307 10.024c.381 0 .693-1.256.693-2.807 0-1.55-.312-2.807-.693-2.807-.381 0-.693 1.256-.693 2.807s.312 2.808.693 2.808Z" fill="currentColor"/>',
    'Instagram': '<path transform="matrix(0.5833 0 0 0.5833 1.000 1.000)" d="M7.0301.084c-1.2768.0602-2.1487.264-2.911.5634-.7888.3075-1.4575.72-2.1228 1.3877-.6652.6677-1.075 1.3368-1.3802 2.127-.2954.7638-.4956 1.6365-.552 2.914-.0564 1.2775-.0689 1.6882-.0626 4.947.0062 3.2586.0206 3.6671.0825 4.9473.061 1.2765.264 2.1482.5635 2.9107.308.7889.72 1.4573 1.388 2.1228.6679.6655 1.3365 1.0743 2.1285 1.38.7632.295 1.6361.4961 2.9134.552 1.2773.056 1.6884.069 4.9462.0627 3.2578-.0062 3.668-.0207 4.9478-.0814 1.28-.0607 2.147-.2652 2.9098-.5633.7889-.3086 1.4578-.72 2.1228-1.3881.665-.6682 1.0745-1.3378 1.3795-2.1284.2957-.7632.4966-1.636.552-2.9124.056-1.2809.0692-1.6898.063-4.948-.0063-3.2583-.021-3.6668-.0817-4.9465-.0607-1.2797-.264-2.1487-.5633-2.9117-.3084-.7889-.72-1.4568-1.3876-2.1228C21.2982 1.33 20.628.9208 19.8378.6165 19.074.321 18.2017.1197 16.9244.0645 15.6471.0093 15.236-.005 11.977.0014 8.718.0076 8.31.0215 7.0301.0839m.1402 21.6932c-1.17-.0509-1.8053-.2453-2.2287-.408-.5606-.216-.96-.4771-1.3819-.895-.422-.4178-.6811-.8186-.9-1.378-.1644-.4234-.3624-1.058-.4171-2.228-.0595-1.2645-.072-1.6442-.079-4.848-.007-3.2037.0053-3.583.0607-4.848.05-1.169.2456-1.805.408-2.2282.216-.5613.4762-.96.895-1.3816.4188-.4217.8184-.6814 1.3783-.9003.423-.1651 1.0575-.3614 2.227-.4171 1.2655-.06 1.6447-.072 4.848-.079 3.2033-.007 3.5835.005 4.8495.0608 1.169.0508 1.8053.2445 2.228.408.5608.216.96.4754 1.3816.895.4217.4194.6816.8176.9005 1.3787.1653.4217.3617 1.056.4169 2.2263.0602 1.2655.0739 1.645.0796 4.848.0058 3.203-.0055 3.5834-.061 4.848-.051 1.17-.245 1.8055-.408 2.2294-.216.5604-.4763.96-.8954 1.3814-.419.4215-.8181.6811-1.3783.9-.4224.1649-1.0577.3617-2.2262.4174-1.2656.0595-1.6448.072-4.8493.079-3.2045.007-3.5825-.006-4.848-.0608M16.953 5.5864A1.44 1.44 0 1 0 18.39 4.144a1.44 1.44 0 0 0-1.437 1.4424M5.8385 12.012c.0067 3.4032 2.7706 6.1557 6.173 6.1493 3.4026-.0065 6.157-2.7701 6.1506-6.1733-.0065-3.4032-2.771-6.1565-6.174-6.1498-3.403.0067-6.156 2.771-6.1496 6.1738M8 12.0077a4 4 0 1 1 4.008 3.9921A3.9996 3.9996 0 0 1 8 12.0077" fill="currentColor"/>',
    Website: '<g transform="matrix(1.0526 0 0 1.0526 -0.421 -0.421)"><circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M2 8h12M8 2c-2.2 2-2.2 10 0 12M8 2c2.2 2 2.2 10 0 12" fill="none" stroke="currentColor" stroke-width="1.1"/></g>',
    'Musik-Sammler': '<g transform="matrix(0.6838 0 0 0.6838 -0.684 -2.291)"><path d="M1 8.5C4.5 6.5 8.5 6.3 11 7.2L10.4 10.2C7.6 9.6 4.4 9.8 1 11Z" fill="currentColor"/><path d="M11.5 12C15 14 16.5 18 16 23M15 10C19 12.5 20.8 17 20.3 23M18.5 8C22.8 11 24.2 16 23.6 22" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></g>',
    'Rate Your Music': '<g transform="matrix(0.6364 0 0 0.6364 0.364 0.364)"><circle cx="12" cy="12" r="11" fill="currentColor"/><path d="M.5 10C5 6.5 9 9.5 12 8.5S18 4.5 23.5 6.5M.5 15.5C6 11.5 10 14.5 14 13S19.5 10 23.5 12" fill="none" stroke="var(--surface)" stroke-width="1.6"/><circle cx="16.5" cy="16" r="2" fill="var(--surface)"/></g>'
  };

  // A site's mark, as a link shows it before the site's name (`site`: one of SITE_MARKS' names; any other site draws the Website globe). It draws in the secondary text colour at `size` points (14 unless given).
  function SiteMark(props) {
    var size = Number(props.size || 14);
    var brand = props.site !== 'Website' && Object.hasOwn(SITE_MARKS, props.site);
    if (!brand && props.set === 'gpui') return h(Glyph, { set: props.set, name: 'globe', size: size, className: 'bae-sitemark' });
    return h('svg', { className: 'bae-sitemark', viewBox: '0 0 16 16', width: size, height: size, 'aria-hidden': true, dangerouslySetInnerHTML: { __html: brand ? SITE_MARKS[props.site] : SITE_MARKS.Website } });
  }

  // A phone's link to a site, the row a person's page and an album page's details list their links with (`platform`: 'ios' or 'android'): the site's mark, then its name in the accent, with no web address.
  function phoneSiteLink(platform, site) {
    return h('a', { key: site, className: cx('bae-sitelink', 'bae-sitelink-' + platform), role: 'link' }, h(SiteMark, { site: site, size: 18 }), h('span', null, site));
  }

  // A person's bio in `className`'s type: the text cut at four lines, and More on a line under it only when the text is cut, as the apps show it.
  function PersonBio(props) {
    var ref = React.useRef(null), cut = React.useState(false), setCut = cut[1];
    // The cut is read again when the text's width changes, and when its font loads, which changes how many lines the text takes inside the four that it shows.
    React.useLayoutEffect(function () {
      var el = ref.current, mounted = true;
      if (!el) return undefined;
      function measure() { if (mounted) setCut(el.scrollHeight > el.clientHeight + 1); }
      measure();
      var observer = new ResizeObserver(measure);
      observer.observe(el);
      document.fonts.ready.then(measure);
      return function () { mounted = false; observer.disconnect(); };
    }, [props.text]);
    return [
      h('p', { key: 'text', ref: ref, className: props.className + ' bae-bio-cut' }, props.text),
      cut[0] ? h('p', { key: 'more', className: props.className + '-more' }, h('a', { role: 'button' }, 'More')) : null
    ];
  }

  // The round picture in a person page's header, `size` points across, which opens the person's pictures: a button with the person's name. A person with no picture (`noImage`) has one only when they link a record, whose sources may show some (`opensPictures`).
  function personHeadPicture(props, size) {
    var picture = h(Artwork, { title: props.name, size: size, round: true, missing: props.noImage });
    return props.noImage && !props.opensPictures ? picture : h('div', { className: 'bae-pp-head-picture', role: 'button', 'aria-label': props.name }, picture);
  }

  // A phone's person page: the centred header (round picture, name, the other names under it when there are some), the bio in secondary text with its source, Discogs' data notice (`discogsNotice`), the page's sections as children, then Links last as rows, each with its site's mark and no web address.
  function personPagePhone(p, props) {
    var links = list(props.links);
    var pin = props.pinned ? String(props.pinned).split(':') : null;
    var stuck = pin && props.scrolled ? h('div', { key: 'pin', className: 'bae-pp-pin' }, h(p.Heading, { title: pin[0], count: pin[1] })) : null;
    var sections = props.children;
    var page = h('div', { className: cx('bae-pp', 'bae-pp-' + p.platform) },
      h('div', { className: 'bae-pp-head' },
        personHeadPicture(props, 96),
        h('div', { className: 'bae-pp-text' }, h('h1', { className: 'bae-pp-name' }, props.name),
          props.aka ? h('div', { className: 'bae-pp-aka' }, 'Also known as ' + props.aka) : null)),
      props.bio ? h(PersonBio, { className: 'bae-pp-bio', text: props.bio }) : null,
      props.source ? h('div', { className: 'bae-pp-src' }, 'From ' + props.source) : null,
      props.discogsNotice ? h('div', { className: 'bae-pp-notice' }, phoneDiscogsDataNotice(p.platform)) : null,
      sections,
      links.length ? h(p.Heading, { title: 'Links' }) : null,
      links.map(function (l) { return phoneSiteLink(p.platform, l); }));
    if (!props.scrolled) return page;
    return h('div', { className: cx('bae-pp-scroll', 'bae-pp-scroll-' + p.platform) },
      stuck,
      h('div', { style: { marginTop: -Number(props.scrolled) } }, page));
  }
