import BaeKit

/// What starting the app came to, as `BridgeStartup` says it, with the session
/// over the library that opened.
public struct LibraryStartup<Opening> {
    public enum Answer {
        /// A removal has files left to delete, and no library opens until it
        /// finishes.
        case removalUnfinished(BridgeUnfinishedRemoval)
        /// Why the unfinished removals or the libraries on this device can't
        /// be read.
        case librariesNotFound(any Error)
        case noLibrary
        /// The first library can't open, because its settings can't be read.
        case unreadable(libraryId: String, BridgeError)
        /// What opening the first library came to.
        case library(libraryId: String, Opening)
        /// A newer open took the start's place.
        case superseded
    }

    public let answer: Answer
    /// A removal that stopped before its library was deleted, which the app
    /// tells of over whatever `answer` shows.
    public let notRemoved: BridgeUnfinishedRemoval?
}
