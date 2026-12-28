# MacActivityButton

The title bar's Activity button, which opens the Activity panel. `state` says what the sync queue does:

- `moving`: a spinner, while bae moves files or downloads metadata.
- `attention`: the warning mark, while something needs the person.
- `paused`: a pause symbol, while the queue is held (Paused, or Waiting for network) with nothing moving, so the person can see the hold.

In every state it is one button, which VoiceOver reads as Activity. With nothing moving or held, the title bar has no Activity button. The exception is metadata that waits while Activity is open: the button stays, with the pause symbol, until the person closes Activity.

**In the code:** macOS: `MacActivityButton` (`apps/bae-macos/bae/Modules/bae/MacActivityButton.swift`).
