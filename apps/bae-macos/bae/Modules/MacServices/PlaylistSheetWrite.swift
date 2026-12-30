import BaeKit

/// Where the write of a playlist sheet is: Create's in the New playlist sheet,
/// Save's in the Edit playlist sheet. A sheet runs one write at a time.
public enum PlaylistSheetWrite {
    /// The person fills in the sheet, which says why its last write failed,
    /// if that one did.
    case editing(error: DisplayError?)
    /// The write runs.
    case writing

    /// Why the last write failed, which a running write no longer says.
    public var error: DisplayError? {
        switch self {
        case .editing(let error): error
        case .writing: nil
        }
    }

    public var isRunning: Bool {
        switch self {
        case .editing: false
        case .writing: true
        }
    }
}
