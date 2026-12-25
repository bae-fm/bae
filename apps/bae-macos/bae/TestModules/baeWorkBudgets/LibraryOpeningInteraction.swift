/// Actions the person can take as libraries are read, open and give way to one
/// another.
enum LibraryOpeningInteraction: Hashable, Sendable {
    /// Details shows why bae could not read the libraries.
    case showListFailureDetails
    /// Retry reads the libraries again after a failed read.
    case retryList
    /// Picking the open library in File ▸ Open Library shows it again.
    case pickOpenLibrary
    /// Picking another library in File ▸ Open Library while the keychain
    /// refuses shows the locked screen.
    case lockedSwitch
    /// Picking another library in File ▸ Open Library that fails to open
    /// leaves the open one, with the failure in Activity.
    case failedSwitch
    /// Create in the Add library sheet makes a library, which opens in place
    /// of the open one.
    case createOverOpenOne
    /// Try again, or unlocking the Mac, while the keychain still refuses
    /// shows the locked screen again.
    case retryStillLocked
}
