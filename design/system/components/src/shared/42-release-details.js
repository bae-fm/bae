  // ---- A release's details and credits, drawn the same way on every platform ----

  // "a|b|c; d|e" as [[a, b, c], [d, e]]: the entries a details prop holds.
  function detailEntries(text) {
    return String(text || '').split(';').map(function (e) { return e.split('|').map(function (x) { return x.trim(); }); }).filter(function (e) { return e[0]; });
  }

  // The release lines (the edition line, the copy line and the audio line, as core words them) from a details `release` prop's facts: the label and catalog number, then the country; the medium and the length; the audio. A line with nothing in it is left out.
  function releaseLines(release) {
    var fact = {};
    detailEntries(release).forEach(function (e) { fact[e[0]] = e[1]; });
    return [[[fact['Label'], fact['Catalog number']].filter(Boolean).join(' '), fact['Country']].filter(Boolean).join(' · '),
      [fact['Medium'], fact['Length']].filter(Boolean).join(' · '), fact['Audio']].filter(Boolean);
  }

  // A sentence that has names in it ("by A and B"), as a phone draws one text with its names as links inside it: `prefix` and the names joined by " and ", each name drawn by `link`. A sentence that is only one name is the link alone.
  function linkedSentence(prefix, names, link) {
    if (!prefix && names.length === 1) return link(names[0]);
    return h('span', null, prefix || '', names.map(function (n, j) { return [j ? ' and ' : null, h(React.Fragment, { key: j }, link(n))]; }));
  }

  // The notice Discogs' terms require next to data from Discogs, as a phone draws it: the words the terms give, as one link to the page that has the data, in the detail style and the secondary colour, in from the screen's edge as the rows around it are. It wraps where its width is short. On the lightbox's dark ground (`stage`) its colour is the dark ground's secondary. `kept` keeps its height and shows nothing. `inset` is how far in from each side it stands where not the screen's edge: `none` in a block that already stands in from it, `related` in the iOS source menu, `field` in the Android one.
  function phoneDiscogsDataNotice(platform, stage, kept, inset) {
    return h('div', { className: cx('bae-pd-notice', kept && 'bae-pd-notice-kept', inset && 'bae-pd-notice-inset-' + inset), 'aria-hidden': kept ? true : null }, h('a', { className: cx('bae-pd-discogs', 'bae-pd-discogs-' + platform, stage && 'bae-pd-discogs-stage'), role: 'link' }, 'Data provided by Discogs.'));
  }

  // A phone album page's details, under its last track (`p`: the platform's parts, `platform`, `Heading` and `Row`; props as `MacReleaseDetails` takes them): the release lines in the detail style, then Musicians as library rows (each person's round picture, their name in the accent over the instrument, the tracks at the row's end), then Works, Production and Other, then the release's links as the person page's link rows, and last the Discogs data notice when the release has one (`discogsNotice`). A work reads its title in the accent over "by" and its writers, each in the accent, a part starting where the track titles start; a role reads in grey over the name in the accent; each row's tracks are at its end. A section with nothing in it is left out.
  function phoneReleaseDetails(p, props) {
    var link = function (text) { return h('a', { className: 'bae-pd-link', role: 'link' }, text); };
    var tracks = function (text) { return text ? h('span', { className: 'bae-pd-tracks' }, text) : null; };
    var sec = function (title, rows) { return rows.length ? h('section', { key: title, className: 'bae-pd-sec', 'aria-label': title }, h(p.Heading, { title: title }), rows) : null; };
    var musicians = detailEntries(props.musicians).map(function (e, i) {
      return h(p.Row, { key: i, title: e[0], subtitle: e[1], trailing: e[2], round: true, accent: true, link: true });
    });
    var works = detailEntries(props.works).map(function (e, i) {
      var part = e[0].charAt(0) === '+';
      var writers = String(e[1] || '').split(' and ').filter(Boolean);
      return h('div', { key: i, className: cx('bae-pd-row', part && 'bae-pd-part') },
        h('div', { className: 'bae-pd-text' }, link(part ? e[0].slice(1).trim() : e[0]), writers.length ? h('span', { className: 'bae-pd-sub' }, linkedSentence('by ', writers, link)) : null), tracks(e[2]));
    });
    var roles = function (text) {
      return detailEntries(text).map(function (e, i) {
        return h('div', { key: i, className: 'bae-pd-row' }, h('div', { className: 'bae-pd-text' }, h('span', { className: 'bae-pd-sub' }, e[1]), link(e[0])), tracks(e[2]));
      });
    };
    var links = list(props.catalogs);
    var lines = releaseLines(props.release);
    return h('div', { className: cx('bae-pd', 'bae-pd-' + p.platform) },
      lines.length ? h('div', { className: 'bae-pd-facts' }, lines.map(function (l) { return h('span', { key: l }, l); })) : null,
      sec('Musicians', musicians), sec('Works', works), sec('Production', roles(props.production)), sec('Other', roles(props.other)),
      links.length ? h('section', { className: 'bae-pd-links', 'aria-label': 'Links' }, links.map(function (l) { return phoneSiteLink(p.platform, l); })) : null,
      props.discogsNotice ? phoneDiscogsDataNotice(p.platform) : null);
  }

  // A name or a work, which opens its page: every person and work in Details is a link. The row's own text colour, underlined under the pointer (`hover` names the link drawn under it).
  function creditLink(props, text, className) {
    return h('a', { className: cx('bae-cr-link', props.hover === text && 'bae-cr-hover', className), role: 'link', tabIndex: 0 }, text);
  }

  // A row of a track's credits: the name over the role. On Android (`extra.roleFirst`) the markup reads the role before the name, as the app lists a row's second line before its name's link; the grid draws the name over it.
  function creditRow(key, name, role, extra) {
    var nameText = h('span', { key: 'n', className: cx('bae-cr-name', extra.peopleColumn === 'name' && 'bae-cr-people') }, name);
    var roleText = h('span', { key: 'r', className: cx('bae-cr-role', extra.peopleColumn === 'role' && 'bae-cr-people') }, role);
    return h('div', { key: key, className: cx('bae-cr-row', extra.part && 'bae-cr-part') }, extra.roleFirst ? [roleText, nameText] : [nameText, roleText]);
  }

  // A section of a track's credits: its heading over its rows. A section with no row is left out.
  function creditSection(title, rows) {
    if (!rows.length) return null;
    return h('section', { key: title, className: 'bae-cr-sec', 'aria-label': title }, h('h3', { className: 'bae-cr-head' }, title), rows);
  }

  // The credits of one track, in the order the spec gives: the work it performs, then Musicians, then Production. Each of `musicians` and `production` is "name|role" entries separated by semicolons. `works` is "title|composers" entries: composers are names joined by " and ", and an entry that starts with "+" is a part of the work above it.
  function CreditSections(props) {
    var plainRows = function (text) {
      return detailEntries(text).map(function (e, i) { return creditRow(i, creditLink(props, e[0]), e[1], { peopleColumn: 'name', roleFirst: props.platform === 'android' }); });
    };
    var works = detailEntries(props.works).map(function (e, i) {
      var part = e[0].charAt(0) === '+';
      var title = part ? e[0].slice(1).trim() : e[0];
      var names = String(e[1] || '').split(' and ').filter(Boolean);
      var composers = linkedSentence('', names, function (n) { return creditLink(props, n); });
      return creditRow(i, creditLink(props, title), composers, { peopleColumn: 'role', part: part });
    });
    return h('div', { className: cx('bae-cr', 'bae-cr-' + props.platform, props.narrow && 'bae-cr-narrow') },
      creditSection('Work', works),
      creditSection('Musicians', plainRows(props.musicians)),
      creditSection('Production', plainRows(props.production)));
  }
