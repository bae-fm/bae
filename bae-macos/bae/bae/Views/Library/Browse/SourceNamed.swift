import BaeKit
import Foundation

/// A source the app names to the person.
protocol SourceNamed {
    /// The source's name.
    var name: String { get }
}

extension BridgePersonSource: SourceNamed {}

extension BridgeFetchedSource: SourceNamed {}

extension Array where Element: SourceNamed {
    /// The sources named in one phrase, joined by "or" unless `type` says
    /// another word.
    func named(
        _ type: ListFormatStyle<StringStyle, [String]>.ListType = .or
    ) -> String {
        map(\.name).formatted(.list(type: type))
    }
}
