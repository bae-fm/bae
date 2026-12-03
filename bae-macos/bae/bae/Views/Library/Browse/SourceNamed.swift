import BaeKit
import Foundation

/// A source the app names to the person.
protocol SourceNamed {
    /// The source's name.
    var name: String { get }
}

extension BridgePersonSource: SourceNamed {
    /// The source's name on a menu line.
    var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        }
    }
}

extension BridgeFetchedSource: SourceNamed {
    /// The source's name on a pictures section's heading.
    var name: String {
        switch self {
        case .musicBrainz: "MusicBrainz"
        case .discogs: "Discogs"
        case .wikipedia: "Wikipedia"
        case .commons: String(localized: "Wikimedia Commons")
        }
    }
}

extension Array where Element: SourceNamed {
    /// The sources named in one phrase, joined by "or" unless `type` says
    /// another word.
    func named(
        _ type: ListFormatStyle<StringStyle, [String]>.ListType = .or
    ) -> String {
        map(\.name).formatted(.list(type: type))
    }
}
