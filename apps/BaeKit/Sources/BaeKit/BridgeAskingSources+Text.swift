import Foundation

extension BridgeAskingSources {
    /// The pictures sheet's line while sources are still asked: their names,
    /// or that a busy MusicBrainz keeps them waiting.
    public var text: String {
        switch self {
        case .named(let sources):
            String(
                localized: "Fetching pictures from \(sources.named(.and))…",
                table: "Person",
                bundle: .baeKit
            )
        case .musicBrainzBusy: .musicBrainzBusy
        }
    }
}
