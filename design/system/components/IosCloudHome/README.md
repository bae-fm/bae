# IosCloudHome

A library's cloud home in the Sync settings, as MacCloudHome on iOS: the Cloud home section over where its data is (`provider`: 's3', the default, 'dropbox', 'onedrive' or 'icloud'). On S3 it lists the endpoint, region and bucket, the access key this iPhone uses (`keyId`) and Replace key; on Dropbox or OneDrive the account and folder (`account`, `folder`) and Open in browser. `oldKey`: the S3 key the person just replaced, which a notice under the list asks them to delete in their provider's console.

**In the code:** iOS: `IosCloudHome` (`apps/bae-ios/bae/Modules/IosComponents/IosCloudHome.swift`), which the Sync page fills from the library's storage location and the access key it records, with the line after a key was replaced as its `notice`.
