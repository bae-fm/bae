/// What the person does in the Activity panel, and what happens to it while
/// it is open.
enum ActivityInteraction: Hashable, Sendable {
    /// A click on the Activity button, with problems listed, opens the panel.
    case openWithProblems
    /// A problem's Dismiss takes it off the panel.
    case dismissProblem
    /// A click on a line's button pauses or resumes its queue.
    case pressPause
    /// A step of the uploads moves their bar.
    case barStep
    /// Open sync settings on sync's failure closes the panel and opens
    /// Settings.
    case openSyncSettings
    /// Open Subsonic settings closes the panel and opens Settings.
    case openSubsonicSettings
    /// A click on a problem's row closes the panel and opens its alert.
    case openProblem
    /// The last transfer ends, and the button leaves with its open panel.
    case lastTransferEnds
    /// Core's downloads of metadata start to wait, and the open panel says
    /// for what.
    case metadataStartsWaiting
}
