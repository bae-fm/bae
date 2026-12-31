  // ---- iOS: sync and devices ----
  // How the library syncs, in the Sync settings, as MacSyncStatus on iOS: the Status row in its tone; what caused it (`cause`) and, while a wait counts down, the countdown (`countdown`) under the status in the same row; a row in the accent that fixes it (`fix`); then when this device last synced (`lastSynced`).
  function IosSyncStatus(props) {
    var tone = props.tone;
    var head = props.cause
      ? h('div', { className: 'bae-i-row bae-i-syncstatus' },
        h('div', { className: 'bae-i-syncstatus-line' },
          h('span', null, 'Status'),
          props.status ? h('span', { className: cx('bae-i-row-value', tone && 'bae-tone-' + tone) }, props.status) : null),
        h('div', { className: 'bae-i-syncstatus-cause' }, props.cause,
          props.countdown ? h('div', { className: 'bae-num' }, props.countdown) : null))
      : h(IosRow, { title: 'Status', value: props.status, tone: tone });
    return h(IosSection, null, h(IosList, null,
      head,
      props.fix ? h(IosRow, { title: props.fix, action: true }) : null,
      props.lastSynced ? h(IosRow, { title: 'Last synced', value: props.lastSynced }) : null));
  }

  // A library's cloud home in the Sync settings, as MacCloudHome on iOS: the Cloud home section over where its data is (`provider`: 's3', the default, 'dropbox', 'onedrive' or 'icloud'). On S3 it lists the endpoint, region and bucket, the access key this iPhone uses (`keyId`) and Replace key; on Dropbox or OneDrive the account and folder (`account`, `folder`) and Open in browser. `oldKey`: the S3 key the person just replaced, which a notice under the list asks them to delete in their provider's console.
  function IosCloudHome(props) {
    var provider = props.provider || 's3';
    var rows = [h(IosRow, { key: 'p', title: 'Provider', value: CLOUD_PROVIDER[provider] })];
    if (provider === 's3') {
      rows.push(h(IosRow, { key: 'e', title: 'Endpoint', value: props.endpoint || 'https://s3.home.lan' }),
        h(IosRow, { key: 'r', title: 'Region', value: props.region || 'us-east-1' }),
        h(IosRow, { key: 'b', title: 'Bucket', value: props.bucket || 'my-bucket' }),
        h(IosRow, { key: 'k', title: 'Access key ID', value: props.keyId || 'AKIA4EXAMPLEOLD' }),
        h(IosRow, { key: 'x', title: 'Replace key', action: true }));
    } else if (provider === 'dropbox' || provider === 'onedrive') {
      if (props.account) rows.push(h(IosRow, { key: 'a', title: 'Account', value: props.account }));
      if (props.folder) rows.push(h(IosRow, { key: 'f', title: 'Folder', value: props.folder }),
        h(IosRow, { key: 'o', title: 'Open in browser', action: true }));
    }
    return h(IosSection, { title: 'Cloud home' },
      h(IosList, null, rows),
      provider === 's3' && props.oldKey ? h('div', { className: 'bae-i-cloudhome-notice' }, h(IosNotice, { tone: 'info', dismiss: true, title: 'Saved the new S3 key.', subtitle: deleteOldKey(props.oldKey) })) : null);
  }

  // What the Sync settings show, in place of the cloud home, for a library that a computer keeps, as MacKeptOn on iOS: the computer's name and how this device reaches it (`via`). `bare` is the one row Kept on, for a list that holds other rows too.
  function IosKeptOn(props) {
    if (props.bare) return h(IosRow, { title: 'Kept on', value: props.name });
    return h(IosSection, { title: 'Kept on ' + props.name }, h(IosList, null, h(IosRow, { title: 'Connection', value: KEPT_CONNECTION[props.via] })));
  }

  // The library's restore code in the Sync settings, as AndroidRestoreCode on iOS: the code in a list, hidden but for its ends until the person shows it (`shown`), with Show code (Hide once shown), Copy and Print as rows under it, and what the code is for in the note under the list. `s3` adds that an S3 library also needs its key. `keptOn` names the computer that keeps the library, which the code needs. The masked code reads as a picture, Restore code, partly hidden, and the shown code reads as its groups.
  function IosRestoreCode(props) {
    var shown = flag(props.shown);
    var groups = ['CVR1'].concat(RESTORE_CODE.slice(5).match(/.{1,4}/g));
    var masked = groups.slice(0, 2).concat(Array(11).fill('••••'), [RESTORE_CODE.slice(-4)]).join(' ');
    return h(IosSection, { title: 'Restore code', note: restoreNote(props) + (flag(props.s3) ? ' ' + RESTORE_S3_NOTE : '') },
      h(IosList, null,
        shown ? h('div', { className: 'bae-i-row bae-i-restore-code' }, groups.join(' '))
          : h('div', { className: 'bae-i-row bae-i-restore-code', role: 'img', 'aria-label': 'Restore code, partly hidden' }, h('span', { 'aria-hidden': true }, masked)),
        h(IosRow, { title: shown ? 'Hide' : 'Show code', action: true }),
        h(IosRow, { title: 'Copy', action: true }),
        h(IosRow, { title: 'Print', action: true })));
  }

  // The two fields of an S3 access key, as Replace key asks for them in its sheet: the fields in a list, and `note` under it says what the key is for. `focus`: 'id' or 'secret' (the default), the field with the caret. `refused`: S3 storage turned the key down, said above the list. `checking`: bae is checking the key, with the fields off and a spinner under the list in place of the note.
  function IosS3KeyFields(props) {
    var focus = props.focus || 'secret';
    var checking = flag(props.checking);
    return h('div', { className: 'bae-i-s3key' },
      flag(props.refused) ? h('div', { className: 'bae-i-s3key-notice' }, h(IosNotice, { quiet: true, tone: 'danger', title: 'Could not use this key', subtitle: 'Check the access key ID and secret access key.' })) : null,
      h(IosSection, { note: checking ? null : props.note },
        h(IosList, null,
          h(IosTextField, { title: 'Access key ID', titleWidth: 150, value: props.keyId || '', off: checking, focused: !checking && focus === 'id' }),
          h(IosTextField, { title: 'Secret access key', titleWidth: 150, value: props.secret || '', secret: true, off: checking, focused: !checking && focus === 'secret' }))),
      checking ? h('div', { className: 'bae-i-s3key-checking' }, h(IosSpinner, { label: 'Checking the key…' })) : null);
  }
