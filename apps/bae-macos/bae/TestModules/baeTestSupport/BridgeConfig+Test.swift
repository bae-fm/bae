import BaeKit
import FakeCore

extension BridgeConfig {
    /// The configuration of a freshly opened library in a test: every setting
    /// at core's default, with both metadata catalogs asked. A test names
    /// nothing.
    static func test() -> BridgeConfig {
        .fake(libraryId: "lib-test")
    }
}
