import Foundation

extension BridgeLibraryStanding {
    /// The state in the person's language: sync's state as the Sync page
    /// words it, or that this device holds changes it hasn't uploaded.
    public var statusLine: String {
        switch state {
        case .unsentChanges: String(localized: "Unsent changes")
        case .sync(let shown): shown.statusLine
        }
    }

    public var statusTone: StatusTone {
        switch state {
        case .unsentChanges: .warning
        case .sync(let shown): shown.statusTone
        }
    }
}
