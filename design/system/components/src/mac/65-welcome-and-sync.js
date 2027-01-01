  // ---- Pieces that several screens share: welcome, cloud home, restore code, sync status, invites ----

  // The code in groups of four, its prefix the first, as Show reveals it.
  function restoreGroups() { return ['CVR1'].concat(RESTORE_CODE.slice(5).match(/.{1,4}/g)); }

  function desktopRestoreCode(P) {
    // The library's restore code in Settings: hidden but for its ends until the person shows it, with Print… and Copy beside it, and what the code is for under it. `shown` draws it shown; `s3` adds that an S3 library also needs its key; `keptOn` names the computer that keeps the library, which the code needs.
    function RestoreCode(props) {
      var shownState = React.useState(null), copiedState = React.useState(false);
      var shown = shownState[0] != null ? shownState[0] : flag(props.shown);
      var copied = copiedState[0];
      var code = RESTORE_CODE;
      var groups = restoreGroups();
      // Masked: the first two groups, each group between as four dots, then the last group, which stays whole when the row cuts the rest short.
      var masked = groups.map(function (g, i) { return i < 2 || i === groups.length - 1 ? g : '••••'; });
      return h('div', { className: 'bae-m-restore' },
        h('div', { className: 'bae-m-restore-code' },
          shown ? h('span', { className: 'bae-m-restore-text' }, groups.join(' '))
            : h('span', { role: 'img', 'aria-label': 'Restore code, partly hidden', className: 'bae-m-restore-masked' },
              h('span', { 'aria-hidden': true, className: 'bae-m-restore-masked-head' }, masked.slice(0, -1).join(' ')),
              h('span', { 'aria-hidden': true, className: 'bae-m-restore-masked-tail' }, masked[masked.length - 1])),
          h(P.Button, { onClick: function () { shownState[1](!shown); } }, shown ? 'Hide' : 'Show'),
          h(P.Button, null, 'Print…'),
          h(P.Button, { kind: 'icon', icon: copied ? 'check' : 'copy', label: copied ? 'Copied' : 'Copy', onClick: function () {
            try { navigator.clipboard.writeText(code); } catch (e) {}
            copiedState[1](true);
          } })),
        h(P.Note, null, restoreNote(props)),
        flag(props.s3) ? h(P.Note, null, RESTORE_S3_NOTE) : null);
    }
    return { RestoreCode: RestoreCode };
  }
  desktopParts(MAC, desktopRestoreCode(MAC));
  var MacRestoreCode = MAC.RestoreCode;

  function desktopWelcomeSync(P) {
    // The Save as panel centres the format choice under its fields.
    function SavePanelFormat(props) {
      return h('div', { className: 'bae-m-savepanel-format' },
        h('div', { className: 'bae-m-savepanel-format-line' },
          h('span', { className: 'bae-m-savepanel-format-label' }, 'Format:'),
          h(P.PopUpButton, { native: true, label: 'Format', value: props.value, width: 190, open: props.open, items: props.items, chosen: props.chosen })));
    }
    // The two fields of an S3 access key, as Replace key and joining an S3 library ask for them. `focus`: 'id' or 'secret' (the default), the field that has focus; `refused`: S3 storage turned the key down, said above the fields.
    function S3KeyFields(props) {
      var focus = props.focus || (props.keyId ? 'secret' : 'id');
      return h('div', { className: 'bae-m-s3key' },
        flag(props.refused) ? h(P.Notice, { quiet: true, tone: 'danger', title: 'Could not use this key', subtitle: 'Check the access key ID and secret access key.' }) : null,
        h(P.TextField, { label: 'Access key ID', labelWidth: 120, value: props.keyId || '', state: focus === 'id' ? 'focused' : 'normal' }),
        h(P.TextField, { label: 'Secret access key', labelWidth: 120, value: props.secret || '', secret: true, state: focus === 'secret' ? 'focused' : 'normal' }));
    }

    return { SavePanelFormat: SavePanelFormat, S3KeyFields: S3KeyFields };
  }
  desktopParts(MAC, desktopWelcomeSync(MAC));
  var MacSavePanelFormat = MAC.SavePanelFormat, MacS3KeyFields = MAC.S3KeyFields;

  function desktopLibrarySetup(P) {
    var setupNotices = P.syncSetupNotices || {
      key: { title: 'This key was not accepted. Check the access key ID and secret access key.' },
      denied: { title: 'This key cannot use this S3 storage. Give it read and write access, or use another key.' },
      notEmpty: { title: 'This folder is not empty. Choose an empty folder, or make a new one.' }
    };

    function setupNotice(state) {
      var copy = setupNotices[state];
      return h(P.Notice, { quiet: true, tone: 'danger', title: copy.title, subtitle: copy.subtitle });
    }
    // The welcome window's first choices when this device has no library: create one, or add one from a code another device shows.
    function WelcomeActions() {
      return h('div', { className: 'bae-m-welcome-actions' },
        h('div', { className: 'bae-m-welcome-actions-stack' },
          h(P.Button, { kind: 'primary', size: 'large' }, 'Create new library…'),
          h('div', { className: 'bae-m-welcome-actions-pair' },
            h('div', { className: 'bae-m-welcome-actions-half' }, h(P.Button, { size: 'large' }, 'Scan code')),
            h('div', { className: 'bae-m-welcome-actions-half' }, h(P.Button, { size: 'large' }, 'Enter code')))));
    }

    // The libraries on this device, as the welcome window lists them, at most 420pt wide and centred, as the app caps its welcome column. `state`: '' (both open), 'removing' (bae is leaving the first), 'open-failed' (the first could not open), 'unreadable' or 'damaged-join' (a third row that bae cannot read). `resetFrom`: where a reset loads the first library from, the cloud unless given (`Ana’s Mac`, or `shared copy` on that computer).
    function WelcomeLibraryList(props) {
      var s = props.state || '';
      var removing = s === 'removing';
      return h('div', { className: 'bae-m-welcome-libraries' },
        h(P.Section, { title: 'Your libraries' },
          h(P.Box, null,
            removing ? null : h(P.Row, { label: 'Home music', strong: true, button: true }, h(P.MoreMenu)),
            s === 'open-failed' ? h(P.Nested, null, h(P.Notice, { tone: 'danger', title: 'Could not open', subtitle: 'Something is wrong with this library’s data.', secondary: 'Details', action: 'Reset from ' + (props.resetFrom || 'cloud') + '…', buttons: 'below' })) : null,
            removing ? h(P.Row, { label: 'Home music', strong: true, note: 'Leaving the library…' }, h('div', { className: 'bae-m-welcome-libraries-wait' }, h(P.ProgressRing, { turns: true, label: 'Loading' }))) : null,
            h(P.Row, { label: 'Odile’s records', strong: true, button: true, off: removing }, h(P.MoreMenu, { off: removing })),
            s === 'damaged-join' ? h(P.Row, { label: 'Unfinished join that cannot be read', strong: true, note: '3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81' }, h(P.Button, null, 'Discard…')) : null,
            s === 'unreadable' ? h(P.Row, { label: 'Library that cannot be read', strong: true, note: '6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14' }, h(P.Button, P.unreadableLibraryRemove, 'Remove…')) : null),
          h(P.SheetFooter, null, h(P.Button, { off: removing, menu: true }, 'Add library…'))));
    }

    // The welcome window's content: the logo over "Your music, everywhere", then the library list (`state`, `resetFrom`) and the content that follows it (`children`). `empty` shows a larger logo above the welcome actions.
    function WelcomeHome(props) {
      if (props.empty) {
        return h('div', { className: 'bae-m-welcome-home bae-m-welcome-home-empty' },
          h(Logo, { size: 120, bob: true, glow: true }),
          h('div', { className: 'bae-m-welcome-tagline' }, 'Your music, everywhere'),
          h('div', { className: 'bae-m-welcome-home-actions' }, h(P.WelcomeActions)));
      }
      return h('div', { className: 'bae-m-welcome-home' },
        h(Logo, { size: 72, bob: true, glow: true }),
        h('div', { className: 'bae-m-welcome-tagline' }, 'Your music, everywhere'),
        h('div', { className: 'bae-m-welcome-home-libraries' }, h(P.WelcomeLibraryList, { state: props.state, resetFrom: props.resetFrom }), props.children));
    }

    // The rows that say where a library's data is, as coven records it: the provider, then on S3 the endpoint, region and bucket, and on Dropbox or OneDrive the account and the folder when bae knows them (`account`, `folder`). iCloud has the provider alone.
    function cloudRows(props, provider) {
      var rows = [h(P.Row, { key: 'p', label: 'Provider', value: CLOUD_PROVIDER[provider] })];
      if (provider === 's3') {
        rows.push(h(P.Row, { key: 'e', label: 'Endpoint', value: props.endpoint || 'https://s3.home.lan' }),
          h(P.Row, { key: 'r', label: 'Region', value: props.region || 'us-east-1' }),
          h(P.Row, { key: 'b', label: 'Bucket', value: props.bucket || 'my-bucket' }));
      } else if (provider === 'dropbox' || provider === 'onedrive') {
        if (props.account) rows.push(h(P.Row, { key: 'a', label: 'Account', value: props.account }));
        if (props.folder) rows.push(h(P.Row, { key: 'f', label: 'Folder', value: props.folder }));
      }
      return rows;
    }

    // A library's cloud home in the Sync settings: the Cloud home heading over where its data is (`provider`: 's3', the default, 'dropbox', 'onedrive' or 'icloud'), then on S3 the access key this device uses (`keyId`) with Replace key…, and on Dropbox or OneDrive Open in browser for its folder. `oldKey`: the S3 key the person just replaced, which a notice under the box asks them to delete in their provider's console. `bare` draws the rows alone, for a box that holds other rows too, as the welcome window's library details do.
    function CloudHome(props) {
      var provider = props.provider || 's3';
      var rows = cloudRows(props, provider);
      if (props.bare) return h(React.Fragment, null, divided(rows));
      if (provider === 's3') rows.push(h(P.Row, { key: 'k', label: 'Access key ID', value: props.keyId || 'AKIA4EXAMPLEOLD' }, h(P.Button, null, 'Replace key…')));
      if ((provider === 'dropbox' || provider === 'onedrive') && props.folder) rows.push(h(P.Row, { key: 'o', label: '' }, h(P.Button, null, 'Open in browser')));
      return h('div', { className: 'bae-m-cloudhome' },
        h(P.Section, { title: 'Cloud home' },
          h(P.Box, null, rows),
          provider === 's3' && props.oldKey ? h(P.Notice, { tone: 'info', dismiss: true, title: 'Saved the new S3 key.', subtitle: deleteOldKey(props.oldKey) }) : null));
    }

    // What the Sync settings of a library kept on this computer show in place of the cloud home: the networks its devices reach it on (`network`, with the `addresses` they connect at), its `port` and the `external` address for devices away from home. With no external address, its row says what to set up on the router first. `items`, `chosen`, `open` and `menuRight` are the network pop-up's.
    // `problem` is why no device can connect: 'network-gone' (the chosen network is not connected) and 'port-taken' stand at their rows; 'failed' (bae could not listen) and 'firewall' (Windows Firewall blocks bae) are a notice under the box. 'firewall-wifi' (Windows Firewall blocks bae on Wi-Fi alone) leaves devices connecting on the other networks. Two more leave devices connecting at the addresses they have, and stop them finding this computer by themselves: 'not-announced' (announcing it on the local network failed) and 'local-network-off' (macOS refuses bae the local network). `externalInvalid`: the external address is no address.
    // `relay`: 'off' or 'on' adds the switch for bae's relay. With no `relay` there is no switch, as in the baeium edition.
    function KeptHere(props) {
      var problem = props.problem, port = props.port || '4610';
      var reached = !problem || problem === 'firewall-wifi' || problem === 'not-announced' || problem === 'local-network-off';
      var notice = {
        failed: { tone: 'danger', title: 'bae could not start listening for devices', secondary: 'Details', action: 'Retry' },
        firewall: { tone: 'danger', title: 'Windows Firewall blocks bae', subtitle: 'No device can connect until you allow bae through the firewall.', action: 'Open Windows Security…', buttons: 'below' },
        'firewall-wifi': { tone: 'warning', title: 'Windows Firewall blocks bae on Wi-Fi', subtitle: 'No device can connect there until you allow bae through the firewall.', action: 'Open Windows Security…', buttons: 'below' },
        'not-announced': { tone: 'warning', title: 'Devices may not find ' + P.deviceName, subtitle: 'bae could not announce it on your local network. A device that knows its address still connects.', secondary: 'Details', action: 'Retry', buttons: 'below' },
        'local-network-off': { tone: 'warning', title: 'Local network access is off', subtitle: 'Devices cannot find ' + P.deviceName + ' if its address changes. Turn on Local Network for bae in System Settings.', action: 'Open System Settings…', buttons: 'below' }
      }[problem];
      var network = props.network || 'Every network';
      var external = props.external || '';
      return h(P.Section, { title: 'Kept on ' + P.deviceName },
        h(P.Box, null,
          h(P.Row, reached ? { label: 'Available on', note: 'Devices connect at', copy: props.addresses } : problem === 'network-gone' ? { label: 'Available on', note: props.network ? network + ' is not connected' : 'No network is connected', noteTone: 'warning' } : { label: 'Available on' },
            h(P.PopUpButton, { label: 'Available on', menuInside: true, menuRight: props.menuRight, open: props.open, items: props.items, chosen: props.chosen }, network)),
          h(P.Row, problem === 'port-taken' ? { label: 'Port', note: 'Another app is using this port', noteTone: 'danger' } : { label: 'Port' },
            h(P.PortField, { value: port, state: problem === 'port-taken' ? 'error' : null })),
          h(P.Row, props.externalInvalid ? { label: 'External address', note: 'Enter an address such as music.example.com or 203.0.113.5:' + port + '.', noteTone: 'danger' }
            : { label: 'External address', note: external ? 'For devices away from home' : 'For devices away from home. Forward port ' + port + ' on your router to ' + P.deviceName + ', then enter your home’s address.' },
            h('div', { className: 'bae-m-kepthere-external' }, h(P.TextField, { label: 'External address', labelHidden: true, value: external, placeholder: 'music.example.com', state: props.externalInvalid ? 'error' : null }))),
          props.relay ? h(P.Row, { label: 'Use bae’s relay', note: 'The relay connects devices that cannot reach ' + P.deviceName + ' directly. It passes on encrypted data that it cannot read. For 90 days it keeps how much each library moves, how many connections it makes and on which days, with no addresses.' },
            h(P.Switch, { on: props.relay !== 'off', label: 'Use bae’s relay' })) : null),
        notice ? h(P.Notice, notice) : null,
        h(P.Note, null, 'Devices connect while this library is open in bae and ' + P.deviceName + ' is awake.'));
    }
    // What the Sync settings show, in place of the cloud home, on every other device of a library that a computer keeps: the computer's name (`name`) and how this device reaches it (`via`: 'local', 'internet' or 'relay'). While the computer does not answer, the status names it and this section is not there. `bare` draws one row, Kept on, for a box that holds other rows too, as the welcome window's library details do.
    function KeptOn(props) {
      if (props.bare) return h(P.Row, { label: 'Kept on', value: props.name });
      return h(P.Section, { title: 'Kept on ' + props.name },
        h(P.Box, null, h(P.Row, { label: 'Connection', value: KEPT_CONNECTION[props.via] })));
    }

    // The S3 storage form for a new library: where the data goes and the key that reaches it, then Cancel and Set up. `opened`: the sheet has just opened, so the Endpoint field has the focus, as a sheet's first field does. `error`: 'none', or what S3 storage refused: 'key' and 'denied' show above the form, 'region' under the region, and 'bucket' and 'occupied' under the bucket.
    function S3Form(props) {
      var error = props.error || 'none';
      var bucketError = { bucket: 'The place where the library is stored was not found.', occupied: 'Use empty S3 storage or a folder that only this library uses.' }[error] || '';
      var regionError = error === 'region' ? 'The region or endpoint does not match this S3 storage.' : '';
      var field = function (label, value, err, secret, focused) {
        return h(P.FieldRow, { label: label, labelWidth: 120 }, h(P.TextField, { value: value, state: err ? 'error' : focused ? 'focused' : 'normal', error: err, secret: secret }));
      };
      return h('div', { className: 'bae-m-s3form' },
        error === 'key' || error === 'denied' ? setupNotice(error) : null,
        h(P.Section, { title: 'Location' },
          h(P.Box, null, field('Endpoint', 'https://s3.home.lan', '', false, flag(props.opened)), field('Region', 'us-east-1', regionError), field('Bucket', 'my-bucket', bucketError))),
        h(P.Section, { title: 'Key' },
          h(P.Box, null, field('Access key ID', 'a1b2c3d4e5f6'), field('Secret access key', 'abcdefghijkl', '', true))),
        h(P.SheetFooter, null, h(P.Button, null, 'Cancel'), h(P.Button, { kind: 'primary' }, 'Set up')));
    }

    // The folder picker for a Dropbox or OneDrive library: a list of folders to choose an empty one from. `provider`: 'dropbox' (shared folders, in one list) or 'onedrive' (folders the person opens, under a path with Up). `state`: 'list', 'naming' (typing a new folder's name), 'made' (bae made the folder and chose it), 'notEmpty' (the chosen folder holds files) or 'empty' (no folders). The setup sheet's MacSheetFooter, under it, holds New folder…, Look again, Cancel and Set up.
    function FolderPicker(props) {
      var dropbox = (props.provider || 'dropbox') === 'dropbox';
      var state = props.state || 'naming';
      var taken = state === 'taken';
      var naming = state === 'naming' || taken;
      var names = dropbox ? ['Family', 'Music', 'Photos'] : ['Live', 'Albums', 'Mixes'];
      var picked = state === 'made' ? 'bae' : naming ? null : names[1];
      var folders = state === 'empty' ? [] : state === 'made' ? names.concat(['bae']) : names;
      return h('div', { className: 'bae-m-folderpicker' },
        h('div', { className: 'bae-m-folderpicker-heading' }, dropbox ? 'Choose an empty shared folder for this library.' : 'Choose an empty folder for this library.'),
        dropbox ? null : h('div', { className: 'bae-m-folderpicker-path' },
          h('div', { className: 'bae-m-folderpicker-trail' }, 'OneDrive › ', h('span', { className: 'bae-m-folderpicker-here' }, 'Music')),
          h(P.Button, { kind: 'borderless', neutral: true, off: naming }, 'Up')),
        h(P.Box, { empty: dropbox ? 'No shared folders yet' : 'No folders here yet' },
          folders.map(function (name) {
            var row = { key: name, label: name, selected: name === picked, button: dropbox || P.pickerFoldersAreButtons };
            if (dropbox) return h(P.Row, row);
            if (!P.pickerFoldersAreButtons) return h(P.Row, Object.assign(row, { chevron: 'open-folder' }));
            return h(P.Row, row, h(Glyph, { set: P.glyphs, name: 'down', point: 'forward', size: 'small', button: 'Open folder' }));
          }),
          naming ? h(P.FieldRow, { alignText: true }, h(P.TextField, { label: 'Folder name', labelHidden: true, value: taken ? 'Music' : 'bae', state: taken ? 'focused' : 'selected' }), h(P.Button, { size: 'field' }, 'Create')) : null),
        taken ? h(P.Notice, { quiet: true, tone: 'danger', title: 'That name is taken', subtitle: 'Choose another name.' }) : null,
        state === 'notEmpty' ? setupNotice(state) : null);
    }

    // The invite form's fields: the person's account email on Dropbox, OneDrive or iCloud, or on S3 the key they join with, then their role and how long the invite lasts. `storage`: 'dropbox', 'onedrive', 'icloud', 's3' (the default) or 'computer', which needs neither; `keyOwner`: on S3, 'theirs' (their own key, in two fields) or 'mine' (they use yours).
    function InviteFields(props) {
      var storage = props.storage || 's3';
      var s3 = storage === 's3';
      var mine = s3 && (props.keyOwner || 'theirs') === 'mine';
      var lw = s3 ? 120 : 150;
      return h('div', { className: 'bae-m-invitefields' },
        INVITE_EMAIL[storage] ? h(P.Box, null, h(P.FieldRow, { label: INVITE_EMAIL[storage], labelWidth: lw }, h(P.TextField, { label: INVITE_EMAIL[storage], labelHidden: true, value: 'dan@example.com', state: 'focused', note: inviteWhy(storage) }))) : null,
        s3 && !mine ? h(P.Box, null,
          h(P.FieldRow, { label: 'Access key ID', labelWidth: lw }, h(P.TextField, { label: 'Access key ID', labelHidden: true, value: 'AKIAEXAMPLEKEY', state: 'focused' })),
          h(P.FieldRow, { label: 'Secret access key', labelWidth: lw }, h(P.TextField, { label: 'Secret access key', labelHidden: true, value: 'abcdefghijkl', secret: true, note: INVITE_THEIR_KEY }))) : null,
        mine ? h(P.Note, null, P.inviteOwnKeyNote || INVITE_MINE) : null,
        h(P.Box, null,
          h(P.FieldRow, { label: 'Role', labelWidth: lw }, h(P.SegmentedControl, { label: P.inviteChoicesNamed ? 'Role' : null, options: 'Member,Admin', selected: 'Member' })),
          h(P.FieldRow, { label: 'Invite lasts', labelWidth: lw }, h(P.SegmentedControl, { label: P.inviteChoicesNamed ? 'Invite lasts' : null, options: '7 days,30 days', selected: '7 days' }))));
    }

    // How the library syncs, in Settings: the status, in its tone, with what caused it (`cause`) and, while a wait counts down, the countdown under it (`countdown`), a button that fixes it (`fix`), then when this device last synced (`lastSynced`). With no cause and no fix, the status is a plain row; with either, its explanation sits under it in the same piece of the box.
    function SyncStatus(props) {
      var tone = props.tone;
      var more = !!(props.cause || props.fix);
      var head = more
        ? h('div', { className: 'bae-m-syncstatus-line' },
          h('span', { className: 'bae-m-syncstatus-label' }, h('span', { className: 'bae-m-syncstatus-title' }, h('span', null, 'Status'))),
          props.status ? h('span', { className: cx('bae-m-syncstatus-value', tone && 'bae-tone-' + tone) }, tone ? h('span', { className: 'bae-dot', 'aria-hidden': true }) : null, props.status) : null)
        : h(P.Row, { label: 'Status', value: props.status, tone: tone });
      return h(P.Box, null,
        h('div', null,
          head,
          props.cause ? h('div', { className: 'bae-m-syncstatus-cause' }, props.cause, props.countdown ? h('div', { className: 'bae-m-syncstatus-countdown bae-num' }, props.countdown) : null) : null,
          props.fix ? h('div', { className: 'bae-m-syncstatus-fix' }, h(P.Button, { kind: 'primary' }, props.fix)) : null),
        props.lastSynced ? h(P.Row, { label: 'Last synced', value: props.lastSynced }) : null);
    }

    return { WelcomeActions: WelcomeActions, WelcomeLibraryList: WelcomeLibraryList, WelcomeHome: WelcomeHome,
      CloudHome: CloudHome, KeptHere: KeptHere, KeptOn: KeptOn, S3Form: S3Form, FolderPicker: FolderPicker, InviteFields: InviteFields, SyncStatus: SyncStatus };
  }
  desktopParts(MAC, desktopLibrarySetup(MAC));
  var MacWelcomeActions = MAC.WelcomeActions, MacWelcomeLibraryList = MAC.WelcomeLibraryList, MacWelcomeHome = MAC.WelcomeHome;
  var MacCloudHome = MAC.CloudHome, MacKeptHere = MAC.KeptHere, MacKeptOn = MAC.KeptOn, MacS3Form = MAC.S3Form, MacFolderPicker = MAC.FolderPicker, MacInviteFields = MAC.InviteFields, MacSyncStatus = MAC.SyncStatus;
