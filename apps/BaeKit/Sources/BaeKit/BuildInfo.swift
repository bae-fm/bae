import Foundation

public enum AppEdition: String, Sendable {
    case bae
    case baeium
}

/// Info.plist values shared by diagnostics, crash-reporting setup and the About
/// pane. Values may be missing, empty or left as unsubstituted `$(...)`
/// placeholders in dev builds.
public enum BuildInfo {
    /// The trimmed string for `key` in `info`, the app's Info.plist, or nil
    /// when absent, empty, or an unsubstituted `$(...)` placeholder.
    public static func infoString(
        _ key: String,
        in info: [String: Any]? = Bundle.main.infoDictionary
    ) -> String? {
        guard let value = info?[key] as? String else {
            return nil
        }
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty || trimmed.hasPrefix("$(") {
            return nil
        }
        return trimmed
    }

    /// What a warning says of the keys in `values` that have no value.
    static func notConfigured(
        _ values: [(key: String, value: String?)]
    ) -> String {
        let missing = values.filter { $0.value == nil }.map(\.key)
        return "not configured at build time "
            + "(missing \(missing.joined(separator: ", ")))"
    }
}
