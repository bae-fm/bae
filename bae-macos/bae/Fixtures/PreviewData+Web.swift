import Foundation

@testable import bae

extension PreviewData {
    /// The URL a fixture's catalog page address names. Core hands the app
    /// parsed addresses, and each fixture address is a literal that parses.
    static func web(_ address: String) -> URL {
        guard let url = URL(string: address) else {
            preconditionFailure(
                "the fixture address \(address) does not parse"
            )
        }
        return url
    }
}
