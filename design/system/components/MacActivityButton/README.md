# MacActivityButton

The title bar's Activity button, which opens the Activity panel. `state` says what the sync queue does:

- `moving`: a progress ring (`MacProgressRing`), while bae moves files or downloads metadata. It fills as far as `progress` (0 to 1), the share of the first of these lines that moves in the panel: Uploading, Pinning, Moving to This Mac, Downloading metadata, then Syncing changes, while bae sends a file. Without a share it turns its arc.
- `attention`: the warning mark, while something needs the person.
- `paused`: a pause symbol, while the queue is held (Paused, or Waiting for network) with nothing moving, so the person can see the hold.

In every state it is one button, which VoiceOver reads as Activity. With nothing moving or held, the title bar has no Activity button. The exception is metadata that waits while Activity is open: the button stays, with the pause symbol, until the person closes Activity.

**In the code:** macOS: `MacActivityButton` (`apps/bae-macos/bae/Modules/bae/MacActivityButton.swift`).
