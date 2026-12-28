  function desktopPersonEdit(P) {
    // A person's field in the editor: its label, its value as text the person can't type into, and the source it came from as a pop-up beside it. Opening the pop-up (`menu`) asks every linked source for its value as it is now: `loading` shows each source with a spinner until it answers, `busy` shows them so with a line saying that MusicBrainz is busy while it turns everyone away, `loaded` shows each source's value (`sources`, `Wikipedia:value|Discogs:value`; a source with nothing for the field has no value and shows dimmed with `none`, such as No bio), `offline` says bae can't reach the sources (`offline`) and nothing else, and `unlinked` says the person links no record, in one line that can't be picked, and nothing else. `selected` is the source the value came from, checked in the loaded menu with the system's checkmark beside its row. Picking a source fills the field with its value; there is no Edited choice. `discogsMenuNotice`: a loaded menu that shows a value from Discogs ends with Discogs' data notice, after a divider, as a link in the detail style and the secondary colour.
    function SourceField(props) {
      var sources = String(props.sources || '').split('|').filter(Boolean).map(function (s) { var at = s.indexOf(':'); return { name: at < 0 ? s : s.slice(0, at), value: at < 0 ? '' : s.slice(at + 1) }; });
      var menu = null;
      var line = props.menu === 'offline' ? props.offline : props.menu === 'unlinked' ? 'No linked record' : null;
      if (line) menu = h('div', { className: 'bae-m-srcmenu', role: 'menu' }, h('div', { className: 'bae-m-srcmenu-off' }, line));
      else if (props.menu) menu = h('div', { className: 'bae-m-srcmenu', role: 'menu' }, sources.map(function (s) {
        var asking = props.menu === 'loading' || props.menu === 'busy';
        var on = props.menu === 'loaded' && s.name === props.source;
        return h('div', { key: s.name, role: 'menuitem', className: cx('bae-m-srcmenu-item', on && 'bae-m-srcmenu-on', props.menu === 'loaded' && !s.value && 'bae-m-srcmenu-none') },
          h('span', { className: 'bae-m-menu-check', 'aria-hidden': true }, on ? h(Glyph, { set: P.glyphs, name: 'checkmark', size: 'chip' }) : null),
          h('div', { className: 'bae-m-srcmenu-text' },
            h('b', null, s.name),
            asking ? h('span', { className: 'bae-m-srcmenu-wait' }, h(P.Spinner)) : h('span', null, s.value || props.none)));
      }), props.menu === 'busy' ? h('div', { key: 'busy', className: 'bae-m-srcmenu-off' }, 'MusicBrainz is busy. Waiting…') : null, props.menu === 'loaded' && props.discogsMenuNotice ? h('div', { key: 'notice' },
        h('div', { className: 'bae-m-menu-sep' }),
        h('div', { role: 'menuitem', className: 'bae-m-srcmenu-item bae-m-srcmenu-notice' }, h('span', { className: 'bae-m-menu-check', 'aria-hidden': true }), h('span', null, 'Data provided by Discogs.'))) : null);
      return h('div', { className: 'bae-m-srcfield' },
        h('div', { className: 'bae-m-srcfield-label' }, props.label),
        h('div', { className: 'bae-m-srcfield-row' }, h('div', { className: 'bae-m-srcfield-value' }, props.value), h(P.PopUpButton, { value: props.source, label: 'Source' })),
        menu);
    }

    // The editor's form: its fields, sections and kept pictures in a column 10pt apart, with room for a source menu to open over it.
    function EditForm(props) { return h('div', { className: 'bae-m-editform' }, props.children); }

    // A section's label in the editor (Pictures, Other names, Linked to), a heading that VoiceOver jumps to; the row that holds the language control is no heading.
    function EditSection(props) { return h('div', Object.assign({ className: cx('bae-m-editsection', props.language && 'bae-m-editsection-lang') }, props.title && !props.language ? { role: 'heading', 'aria-level': 2 } : null), props.children || props.title); }

    // A person's kept pictures in the editor: each a round tile of the person's own copy, which syncs and shows offline (`pictures`, the variants `1,2`, a tile for each; the one at `main`, 1 unless given, carries the Main chip and the page shows it), then Browse sources… and the button that opens the file picker.
    function KeptPictures(props) {
      var pics = list(props.pictures || '1');
      var main = Number(props.main || 1);
      return h('div', { className: 'bae-m-keptpics' },
        pics.map(function (v, i) { return h(PictureTile, { key: i, title: props.title, name: 'Kept in your library', variant: v === '1' ? null : v, round: true, main: i + 1 === main, selected: i + 1 === main }); }),
        h(P.Button, null, 'Browse sources…'), h(P.Button, P.keptPictureAddLabel ? { label: 'Add picture' } : null, P.keptPictureAddLabel || 'Add picture…'));
    }

    // A person's other names in the editor, each a name the person's credits print: the name as a field with Remove after it, then the field that adds one with Add, which stays off until it holds a name (`value`). Renaming a name or removing it changes every credit that prints it.
    function OtherNames(props) {
      return h('div', { className: 'bae-m-othernames-edit' },
        list(props.names).map(function (n) { return h('div', { key: n, className: 'bae-m-othernames-row' }, h(P.TextField, { label: 'Other name', labelHidden: true, value: n }), h(P.Button, P.otherNameRemove, 'Remove')); }),
        h('div', { className: 'bae-m-othernames-row' }, h(P.TextField, { label: 'Another name', labelHidden: true, placeholder: 'Another name', value: props.value }), h(P.Button, { off: !props.value }, '+ Add')));
    }

    // The catalog records a person is linked to, at the end of the editor: one chip for each (`records`, `Discogs:284731,MusicBrainz:7d1c0e52`), which opens the record's catalog page, then Link <catalog>… for the catalog the person has no record in yet (`add`, the catalog; a person links at most one record in each catalog, so a linked catalog has no Link), and a line that says a wrong link comes from a release's credit, to be fixed on Discogs or MusicBrainz.
    function LinkedRecords(props) {
      return h('div', { className: 'bae-m-linked' },
        h('div', { className: 'bae-m-linked-row' },
          list(props.records).map(function (r) { var p = r.split(':'); return h('a', { key: p[0], className: 'bae-m-linked-chip', role: 'link' }, h('span', { className: 'bae-m-linked-name' }, p[0]), h('span', { className: 'bae-m-linked-quiet' }, p[1]), h('span', { className: 'bae-m-linked-quiet bae-m-linked-arrow', 'aria-hidden': true }, P.glyphs === 'gpui' ? h(Glyph, { set: P.glyphs, name: 'external', size: 'chip' }) : '↗')); }),
          props.add ? h('a', { className: 'bae-m-linked-add', role: 'button' }, 'Link ' + props.add + '…') : null),
        h('div', { className: 'bae-m-linked-fix' }, 'A wrong link comes from a release’s credit, to be fixed on Discogs or MusicBrainz.'));
    }

    // The search of a catalog for a person's name, as Link <catalog>… opens it: each match as a row of its name over what the catalog says about it, the catalog's id at the end. `matches`: `Name|What the catalog says|id;…`; `selected` the row picked, 1 unless given.
    function CatalogMatches(props) {
      var sel = Number(props.selected || 1);
      return h('div', { className: 'bae-m-matches' }, String(props.matches || '').split(';').filter(Boolean).map(function (m, i) {
        var p = m.split('|');
        // Each row is a button, as the app's rows are, so VoiceOver reads a match as one control.
        return h('button', { key: i, type: 'button', 'aria-label': p.join(' '), 'aria-current': P.catalogMatchSelected && i + 1 === sel ? 'true' : null, className: cx('bae-plainbtn', 'bae-m-match', i + 1 === sel && 'bae-m-match-on') }, h('div', null, h('b', null, p[0]), h('span', null, p[1])), h('i', null, p[2]));
      }));
    }
    return { SourceField: SourceField, EditForm: EditForm, EditSection: EditSection, KeptPictures: KeptPictures, OtherNames: OtherNames, LinkedRecords: LinkedRecords, CatalogMatches: CatalogMatches };
  }
  desktopParts(MAC, desktopPersonEdit(MAC));
  var MacSourceField = MAC.SourceField, MacEditForm = MAC.EditForm, MacEditSection = MAC.EditSection, MacKeptPictures = MAC.KeptPictures, MacOtherNames = MAC.OtherNames, MacLinkedRecords = MAC.LinkedRecords, MacCatalogMatches = MAC.CatalogMatches;
