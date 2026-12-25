/// What happens to the open library and the windows beside the primary one, as
/// core or the person ends, replaces or leaves them.
enum AppLifecycleInteraction: Hashable, Sendable {
    /// Core decides the open copy is behind, which closes it, resets it and
    /// opens it again.
    case resetBehindCopy
    /// Core's wait for that decision ends with none.
    case cancelCopyResetWait
    /// Core decides the open copy is behind, and the reset fails.
    case failResetBehindCopy
    /// Retry on the welcome screen resets the copy whose reset failed.
    case retryResetBehindCopy
    /// Quit closes the library and lets the app end.
    case quit
    /// Quit while the library's close fails, which keeps the app open.
    case quitWithFailingClose
    /// The person closes the Storage Manager.
    case closeStorageManager
    /// View ▸ Storage Manager with its window already open.
    case showOpenStorageManager
    /// The library closes while Settings and the Storage Manager are open.
    case closeLibraryBesideSideWindows
    /// File ▸ Open Library while Settings and the Storage Manager are open.
    case switchLibraryBesideSideWindows
    /// A settings change fails while its library closes.
    case failWriteDuringClose
}
