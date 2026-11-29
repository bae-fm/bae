import Foundation

/// The "Restore on launch" preference: whether a library opens on what it
/// last played. A device where the person never set it restores, as the
/// Android app does. Settings › Playback writes it under `key`.
enum RestorePlayback {
    static let key = "persistPlayback"
    /// The preference on a device where the person never set it.
    static let standard = true

    static var isOn: Bool {
        UserDefaults.standard.object(forKey: key) as? Bool ?? standard
    }
}
