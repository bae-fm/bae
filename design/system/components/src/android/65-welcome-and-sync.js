  // ---- Pieces that several screens share: welcome, cloud home, restore code, sync status, invites ----

  function AndroidWelcomeActions() {
    return h('div', { className: 'bae-a-welcome-actions' },
      h('div', { className: 'bae-a-welcome-actions-stack' },
        h(AndroidButton, { large: true }, 'Scan code'),
        h(AndroidButton, { kind: 'outlined', large: true }, 'Enter code')));
  }

  // `state` as MacWelcomeLibraryList's, without 'open-failed'.
  function AndroidWelcomeLibraryList(props) {
    var s = props.state || '';
    var removing = s === 'removing';
    return h('div', { className: 'bae-a-welcome-libraries' },
      h(AndroidSection, { title: 'Your libraries' }),
      h(AndroidCard, null,
        removing ? null : h(AndroidRow, { title: 'Home music', button: true }, h(AndroidMoreMenu)),
        removing ? h(AndroidRow, { title: 'Home music', subtitle: 'Leaving the library…' }, h('div', { className: 'bae-a-welcome-libraries-wait' }, h(AndroidProgressRing, { turns: true, label: 'Loading' }))) : null,
        h(AndroidRow, { title: 'Odile’s records', button: true, off: removing }, h(AndroidMoreMenu, { off: removing })),
        s === 'damaged-join' ? h(AndroidRow, { title: 'Unfinished join that cannot be read', subtitle: '3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81' }, h(AndroidButton, { kind: 'text' }, 'Discard…')) : null,
        s === 'unreadable' ? h(AndroidRow, { title: 'Library that cannot be read', subtitle: '6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14' }, h(AndroidButton, { kind: 'text' }, 'Remove…')) : null,
        h(AndroidRow, { title: 'Add library', action: true, leadingIcon: 'add', off: removing })));
  }

  // The welcome screen's content, as MacWelcomeHome's: `empty` puts AndroidWelcomeActions at the bottom of the screen under a larger logo.
  function AndroidWelcomeHome(props) {
    if (props.empty) {
      return h('div', { className: 'bae-a-welcome-home bae-a-welcome-home-empty' },
        h('div', { className: 'bae-a-welcome-home-brand' },
          h('div', { className: 'bae-a-welcome-home-stack bae-a-welcome-home-brand-stack' },
            h(Logo, { size: 150, bob: true, glow: true, android: true }),
            h('div', { className: 'bae-a-welcome-tagline' }, 'Your music, everywhere'))),
        h(AndroidWelcomeActions));
    }
    return h('div', { className: 'bae-a-welcome-home' },
      h('div', { className: 'bae-a-welcome-home-stack' },
        h('div', { className: 'bae-a-welcome-home-logo' }, h(Logo, { size: 96, bob: true, glow: true, android: true })),
        h('div', { className: 'bae-a-welcome-tagline bae-a-welcome-tagline-centred' }, 'Your music, everywhere'),
        h(AndroidWelcomeLibraryList, { state: props.state }),
        props.children));
  }

  function AndroidRestoreCode(props) {
    var shown = flag(props.shown);
    var text = shown ? 'CVR1 ' + RESTORE_CODE.slice(5).match(/.{1,4}/g).join(' ') : 'CVR1 UJZD •••• •••• •••• •••• •••• •••• •••• •••• •••• •••• •••• •••• 3MNB';
    return h('div', { className: 'bae-a-restore' },
      h(AndroidSection, { title: 'Restore code' }),
      h(AndroidCard, null, shown ? h('div', { className: 'bae-a-restore-code' }, text) : h('div', { role: 'img', 'aria-label': 'Restore code, partly hidden', className: 'bae-a-restore-code' }, text)),
      h('div', { className: 'bae-a-restore-actions' },
        h(AndroidButton, { kind: 'outlined' }, shown ? 'Hide' : 'Show code'),
        h(AndroidButton, { kind: 'outlined' }, 'Copy'),
        h(AndroidButton, { kind: 'outlined' }, 'Print')),
      h(AndroidNote, null, restoreNote(props)),
      flag(props.s3) ? h(AndroidNote, null, RESTORE_S3_NOTE) : null);
  }

  function AndroidCloudHome(props) {
    return h('div', { className: 'bae-a-cloudhome' },
      h(AndroidSection, { title: 'Cloud home' }),
      h(AndroidCard, null,
        h(AndroidRow, { title: 'Provider', subtitle: 'S3-compatible' }),
        h(AndroidRow, { title: 'Endpoint', subtitle: 'https://s3.home.lan' }),
        h(AndroidRow, { title: 'Region', subtitle: 'us-east-1' }),
        h(AndroidRow, { title: 'Bucket', subtitle: 'my-bucket' }),
        h(AndroidRow, { title: 'Access key ID', subtitle: props.keyId || 'AKIA4EXAMPLEOLD' }),
        h(AndroidRow, { title: 'Replace key', button: true })),
      props.oldKey ? h('div', { className: 'bae-a-cloudhome-notice' }, h(AndroidNotice, { tone: 'info', dismiss: true, title: 'Saved the new S3 key.', subtitle: deleteOldKey(props.oldKey) })) : null);
  }

  // As MacKeptOn, on Android.
  function AndroidKeptOn(props) {
    if (props.bare) return h(AndroidRow, { title: 'Kept on', subtitle: props.name });
    return h('div', { className: 'bae-a-cloudhome' },
      h(AndroidSection, { title: 'Kept on ' + props.name }),
      h(AndroidCard, null, h(AndroidRow, { title: 'Connection', subtitle: KEPT_CONNECTION[props.via] })));
  }

  function AndroidS3KeyFields(props) {
    var focus = props.focus || 'secret';
    return h('div', { className: 'bae-a-s3key' },
      flag(props.refused) ? h(AndroidNotice, { quiet: true, tone: 'danger', title: 'Could not use this key', subtitle: 'Check the access key ID and secret access key.' }) : null,
      h(AndroidTextField, { label: 'Access key ID', value: props.keyId || '', state: focus === 'id' ? 'focused' : 'normal' }),
      h(AndroidTextField, { label: 'Secret access key', value: props.secret ? '•'.repeat(String(props.secret).length) : '', state: focus === 'secret' ? 'focused' : 'normal' }));
  }

  // As MacInviteFields', on Android, where a text button under the S3 key switches between their key and yours. `storage` has no 'icloud'.
  function AndroidInviteFields(props) {
    var storage = props.storage || 's3';
    var s3 = storage === 's3';
    var mine = s3 && (props.keyOwner || 'theirs') === 'mine';
    var email = storage === 'dropbox' || storage === 'onedrive' ? INVITE_EMAIL[storage] : '';
    return h('div', { className: 'bae-a-invitefields' },
      email ? h(AndroidTextField, { label: email, value: 'dan@example.com', state: 'focused', helper: inviteWhy(storage) }) : null,
      s3 && !mine ? h(AndroidTextField, { label: 'Access key ID', value: 'AKIAEXAMPLEKEY', state: 'focused' }) : null,
      s3 && !mine ? h(AndroidTextField, { label: 'Secret access key', value: '••••••••••••••••', helper: INVITE_THEIR_KEY }) : null,
      mine ? h('div', { className: 'bae-a-invitefields-mine' }, INVITE_MINE) : null,
      s3 ? h('div', { className: 'bae-a-invitefields-switch' }, h(AndroidButton, { kind: 'text', alignTo: mine ? 'text' : 'field' }, mine ? 'Use their own key instead' : 'Use my key instead')) : null,
      h(AndroidSegmentedControl, { label: 'Role', options: 'Member,Admin', selected: 'Member' }),
      h(AndroidSegmentedControl, { label: 'Invite lasts', options: '7 days,30 days', selected: '7 days' }));
  }

  // As MacSyncStatus', on Android: when this device last synced is a line in the same tile, under the rest.
  function AndroidSyncStatus(props) {
    var tone = props.tone;
    var more = !!(props.cause || props.fix || props.lastSynced);
    var head = more
      ? h('div', { className: 'bae-a-syncstatus-line' },
        h('div', { className: 'bae-a-syncstatus-lines' },
          h('div', { className: 'bae-a-syncstatus-title' }, 'Status'),
          props.status ? h('div', { className: cx('bae-a-syncstatus-value', tone && 'bae-tone-' + tone) }, tone ? h('span', { className: 'bae-dot', 'aria-hidden': true }) : null, props.status) : null))
      : h(AndroidRow, { title: 'Status', subtitle: props.status, tone: tone });
    return h(AndroidCard, null,
      h('div', { className: 'bae-a-syncstatus' },
        head,
        props.cause ? h('div', { className: 'bae-a-syncstatus-cause' }, props.cause, props.countdown ? h('div', { className: 'bae-a-syncstatus-countdown' }, props.countdown) : null) : null,
        props.fix ? h('div', { className: 'bae-a-syncstatus-fix' }, h(AndroidButton, null, props.fix)) : null,
        props.lastSynced ? h('div', { className: 'bae-a-syncstatus-when' }, 'Last synced ' + props.lastSynced) : null));
  }
