# IosPinningRow

One release on the Pinning screen: its name with Cancel (the circled ×) on its line, its files and size, then its state (`state`): Queued to pin; `active`, a bar filled to `progress` over the bytes so far (`bytes`); or `failed`, Could not pin with Details and Retry, and the reason when bae can name one (`failure`). A release since removed from the library (no `title`) is named in secondary text, so it doesn't read as a title.

**In the code:** iOS: `IosPinningRow` (`apps/bae-ios/bae/Modules/IosComponents/IosPinningRow.swift`).
