# AndroidActivityButton

The library header's Activity button, which opens Activity. `state` says what the sync queue does:

- `moving`: a spinner, while bae moves files or downloads metadata.
- `attention`: the warning mark, while something needs the person.
- `paused`: a pause symbol, while the queue is held with nothing moving, so the person can see the hold.

With nothing moving or held, the header has no Activity button. The exception is metadata that waits while Activity is open: the button stays, with the pause symbol, until the person closes Activity.

**In the code:** Android: `AndroidActivityButton` (`ui/activity/Activity.kt`), in the library's header (`ui/library/AndroidLibraryScreen.kt`).
