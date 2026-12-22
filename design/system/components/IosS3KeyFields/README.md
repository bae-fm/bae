# IosS3KeyFields

The two fields of an S3 access key, as Replace key asks for them in its sheet: the fields in a list, and `note` under it says what the key is for. `focus`: 'id' or 'secret' (the default), the field with the caret. `refused`: S3 storage turned the key down, said above the list. `checking`: bae is checking the key, with the fields off and a spinner under the list in place of the note.

**In the code:** iOS: `IosS3KeyFields` (`apps/bae-ios/bae/Modules/IosComponents/IosS3KeyFields.swift`), which the Sync page's S3 key sheet (`S3KeyReplacementSheet`) shows; while bae checks the key, the fields are off.
