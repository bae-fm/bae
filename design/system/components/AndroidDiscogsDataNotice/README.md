# AndroidDiscogsDataNotice

The notice Discogs' terms require next to data taken from Discogs: "Data provided by Discogs." as one link that opens the Discogs page that has the data. The detail style in the secondary colour, with no icon. It reads on one line and wraps where its width is short, TalkBack reads it as a link, and it takes a press as tall as a control while the words keep their place. The words are the terms', so they show in English in each language. When no app on the phone opens the page, the notice a link row shows goes under it.

`AndroidReleaseDetails` shows it last, under the release's links. `AndroidLightboxCaption` shows it under the shown picture's name while that picture is from Discogs, on the dark backdrop (`stage`) in the backdrop's secondary colour.

**In the code:** Android: `AndroidDiscogsDataNotice` (`apps/bae-android/app/src/main/java/fm/bae/app/ui/components/AndroidDiscogsDataNotice.kt`).
