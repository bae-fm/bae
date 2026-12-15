import Foundation

extension [String] {
    /// The parts on one line with the language's comma; empty when there are
    /// none.
    public var commaLine: String {
        enumerated()
            .reduce("") { line, part in
                part.offset == 0
                    ? part.element
                    : String(
                        localized: "\(line), \(part.element)",
                        table: "Person",
                        bundle: .baeKit
                    )
            }
    }

    /// The parts on one line, or `nil` when there are none, for a line that
    /// is left out then.
    public var commaJoined: String? {
        isEmpty ? nil : commaLine
    }
}
