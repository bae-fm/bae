# IosDiscogsDataNotice

The notice Discogs' terms require next to data taken from Discogs: "Data provided by Discogs." as one link that opens the Discogs page that has the data. The detail style in the secondary colour, with no icon. It reads on one line and wraps where its width is short, VoiceOver reads it as a link, and it takes a press as tall as a control while the words keep their place. The words are the terms', so they show in English in each language.

`IosReleaseDetails` shows it last, under the release's links. `IosLightbox` shows it under the shown picture's name while that picture is from Discogs, on its dark ground (`stage`) in the dark ground's secondary colour.

**In the code:** iOS: `IosDiscogsDataNotice` (`apps/bae-ios/bae/Modules/IosComponents/IosDiscogsDataNotice.swift`).
