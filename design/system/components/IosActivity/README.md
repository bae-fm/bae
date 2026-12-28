# IosActivity

What the Activity sheet shows under its bar (an `IosSheet` titled Activity, with Done): Needs attention, with the caller's notices (the children), bae couldn't read sync's status (`error`), and sync's own problem with Open sync settings (`attention`); then Transfers, syncing (`syncing`), uploading (`uploads`, `uploadsWait`, `uploadProgress`) and pinning (`pins`, `downloadsWait`, `pinProgress`), each a line with its bar, the pinning line opening the Pinning screen; or Everything is up to date.

Downloading metadata (`metadata`, "3 of 12 people"; `metadataProgress`) comes last under Transfers, one line for the pictures, bios and lists of albums and works that bae downloads about people. Its count and its bar are in people, a person done once their downloads are. What the downloads wait for stands in place of the count (`metadataWait`): MusicBrainz is busy, Waiting for network, or Retrying at 6:40 PM when a source is down. The line has no Pause. The Activity button shows its progress ring while bae downloads metadata, whatever holds the other lines. Metadata that only waits does not make the button appear, but an open Activity stays open, with its button showing the pause symbol, until the person closes it, so they can read what the downloads wait for.

**In the code:** iOS: `IosActivity` (`apps/bae-ios/bae/Modules/IosComponents/IosActivity.swift`).
