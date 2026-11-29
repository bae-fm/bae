  // ---- Pieces that several screens share: welcome, cloud home, restore code, sync status, invites ----

  var RESTORE_CODE = 'CVR1-UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XTPLPFT7V4SEH2KVJ72CEUVW75EFR6EDT4SYWB5WKH7DNSIPZZ7FK4ZRI3R2WYOJFLJOOA7LQSAJ2XUID5ZZZZG6ZDMEN4KHVDGAJGXBENYJQWX6HH7566TFJGVQ6KBNXJBTFQXKWOVOMPZOM7WBBR6QMW4WXFOGO6MVN6A6WFHYM6L3VFZ5ZFKKIBJ5J6WJIBAGI3MNB';
  var RESTORE_NOTE = 'Print this code or save it in a password manager. It gets you back into your library if you lose all your devices.';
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
