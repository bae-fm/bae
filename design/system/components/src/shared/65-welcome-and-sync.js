  // ---- Pieces that several screens share: welcome, cloud home, restore code, sync status, invites ----

  var RESTORE_CODE = 'CVR1-UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XTPLPFT7V4SEH2KVJ72CEUVW75EFR6EDT4SYWB5WKH7DNSIPZZ7FK4ZRI3R2WYOJFLJOOA7LQSAJ2XUID5ZZZZG6ZDMEN4KHVDGAJGXBENYJQWX6HH7566TFJGVQ6KBNXJBTFQXKWOVOMPZOM7WBBR6QMW4WXFOGO6MVN6A6WFHYM6L3VFZ5ZFKKIBJ5J6WJIBAGI3MNB';
  var RESTORE_NOTE = 'Print this code or save it in a password manager. It gets you back into your library if you lose all your devices.';
  // What the code is for in a library that a computer keeps (`name`: this Mac, Ana’s Mac): the code needs that computer, so it does not get back a person who lost it.
  function restoreKeptNote(name) { return 'Print this code or save it in a password manager. It adds a new device while ' + name + ' keeps this library. It cannot bring the library back if you lose ' + name + '.'; }
  function restoreNote(props) { return props.keptOn ? restoreKeptNote(props.keptOn) : RESTORE_NOTE; }
  // How a device reaches the computer that keeps its library (`via`), as the Sync page's Connection row says it.
  var KEPT_CONNECTION = { local: 'On your local network', internet: 'Over the internet', relay: 'Through bae’s relay' };
  // Whether the originals a notice names are several, given as a count (`10 files`), or one file's name.
  function originalsMany(files) { return /^\d+ files$/.test(files); }
  var RESTORE_S3_NOTE = 'You will also need your S3 access key and secret.';
  function flag(v) { return v === true || v === 'true'; }

  // What the Sync settings call each cloud provider.
  var CLOUD_PROVIDER = { s3: 'S3-compatible', dropbox: 'Dropbox', onedrive: 'OneDrive', icloud: 'iCloud' };

  function deleteOldKey(oldKey) { return 'Delete the old key, ' + oldKey + ', in your S3 provider’s console.'; }

  var INVITE_EMAIL = { dropbox: 'Dropbox email', onedrive: 'Microsoft account email', icloud: 'Apple Account email' };
  var INVITE_ACCOUNT = { dropbox: 'Dropbox account', onedrive: 'Microsoft account', icloud: 'Apple Account' };
  var INVITE_MINE = 'They will use your key. To remove them later, you make a new key for yourself and enter it on each of your devices.';
  var INVITE_THEIR_KEY = 'Their own key to the S3 storage, so they can join.';
  function inviteWhy(storage) { return 'The library is shared with this ' + INVITE_ACCOUNT[storage] + ' so they can join.'; }
