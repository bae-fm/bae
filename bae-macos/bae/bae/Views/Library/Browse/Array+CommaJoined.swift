import Foundation

extension [String] {
    /// The parts on one line with the catalog's comma; empty when there are
    /// none.
    var commaLine: String { commaJoined ?? "" }

    /// The parts on one line, each after the last with the catalog's comma;
    /// `nil` when there are none.
    var commaJoined: String? {
        guard var line = first else {
            return nil
        }
        for part in dropFirst() {
            line = String(localized: "\(line), \(part)")
        }
        return line
    }
}
