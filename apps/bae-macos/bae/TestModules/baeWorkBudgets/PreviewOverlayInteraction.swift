/// Actions the person can take on the audio preview's sheet.
enum PreviewOverlayInteraction: Hashable, Sendable {
    /// Close stops the preview.
    case close
    /// Escape stops the preview.
    case pressEscape
    /// A click on the scrim stops the preview.
    case clickScrim
    /// A click on the sheet itself does nothing.
    case clickSheet
    /// Pause pauses the preview.
    case pause
    /// Play plays the paused preview on.
    case play
    /// A click on the seek bar seeks.
    case seek
}
