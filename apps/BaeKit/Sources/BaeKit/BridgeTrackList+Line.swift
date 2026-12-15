import Foundation

/// A list of tracks as one line of text, which a drag of tracks carries so the
/// drop can ask core for the picked tracks in the list's order.
extension BridgeTrackList {
    /// The list's kind, then for a list that one id or text names, a space
    /// and that name in base 64, so no newline occurs in the line.
    public var line: String {
        switch self {
        case .release: "release"
        case .playlist(let playlistId): Self.line("playlist", playlistId)
        case .upNext: "upNext"
        case .upcoming: "upcoming"
        case .history(let person):
            person.map { Self.line("history", $0) } ?? "history"
        case .search(let query): Self.line("search", query)
        case .work(let workId): Self.line("work", workId)
        case .composerCredits(let personId):
            Self.line("composerCredits", personId)
        }
    }

    /// The list `line` names, or nil for a line no list made.
    public init?(line: String) {
        let parts = line.split(separator: " ", omittingEmptySubsequences: false)
        let name = parts.count == 2 ? Self.name(String(parts[1])) : nil
        switch (parts[0], parts.count, name) {
        case ("release", 1, _): self = .release
        case ("playlist", 2, let name?): self = .playlist(playlistId: name)
        case ("upNext", 1, _): self = .upNext
        case ("upcoming", 1, _): self = .upcoming
        case ("history", 1, _): self = .history(member: nil)
        case ("history", 2, let name?): self = .history(member: name)
        case ("search", 2, let name?): self = .search(query: name)
        case ("work", 2, let name?): self = .work(workId: name)
        case ("composerCredits", 2, let name?):
            self = .composerCredits(personId: name)
        default: return nil
        }
    }

    private static func line(_ kind: String, _ name: String) -> String {
        "\(kind) \(Data(name.utf8).base64EncodedString())"
    }

    private static func name(_ encoded: String) -> String? {
        Data(base64Encoded: encoded)
            .flatMap { String(data: $0, encoding: .utf8) }
    }
}
