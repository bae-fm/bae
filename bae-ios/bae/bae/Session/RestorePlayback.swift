import Foundation

/// The "Restore on launch" preference: whether a library opens on what it
/// last played. A device where the person never set it restores, as the
/// Android app does.
enum RestorePlayback {
    private static let key = "persistPlayback"

    static var isOn: Bool {
        UserDefaults.standard.object(forKey: key) as? Bool ?? true
    }
}
