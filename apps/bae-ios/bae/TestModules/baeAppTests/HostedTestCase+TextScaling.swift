import Foundation
import XCTest

@testable import baeAppTestSupport

extension HostedTestCase {
    /// Skips a test that reads text larger than the default size's, which an
    /// iPhone app on a Mac does not scale.
    func skipWhereNoTextScales() throws {
        try XCTSkipIf(
            ProcessInfo.processInfo.isiOSAppOnMac,
            "An iPhone app on a Mac scales no text."
        )
    }
}
