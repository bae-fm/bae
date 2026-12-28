# AndroidActivityButton

The library header's Activity button, which opens Activity. `state` says what the sync queue does:

- `moving`: a progress ring (`AndroidProgressRing`), while bae moves files or downloads metadata. It fills as far as `progress` (0 to 1), the share of the first of these lines that moves in Activity: Uploading, Pinning, Moving to this device, Downloading metadata, then Syncing changes, while bae sends a file. Without a share it turns its arc.
- `attention`: the warning mark, while something needs the person.
- `paused`: a pause symbol, while the queue is held with nothing moving, so the person can see the hold.

With nothing moving or held, the header has no Activity button. The exception is metadata that waits while Activity is open: the button stays, with the pause symbol, until the person closes Activity.

**In the code:** Android: `AndroidActivityButton` (`ui/activity/Activity.kt`), in the library's header (`ui/library/AndroidLibraryScreen.kt`).
