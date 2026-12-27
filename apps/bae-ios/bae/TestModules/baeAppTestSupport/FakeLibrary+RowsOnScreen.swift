import BaeKit
import FakeCore
import XCTest

extension FakeLibrary {
    /// The rows on screen as a list last reported them with `call`.
    @MainActor
    func lastRowsOnScreen(_ call: String) throws -> BridgeRowsOnScreen {
        let reported = try XCTUnwrap(line.calls.all.last { $0.name == call })
        return try XCTUnwrap(BridgeRowsOnScreen(recorded: reported.arguments))
    }
}
