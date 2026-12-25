import AppKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct PinFieldOffTests {
    /// The pairing sheet turns its field off while a PIN is out.
    @Test("a PIN field turned off draws no ring and takes the keyboard back")
    func theRingFollowsTheKeyboard() async throws {
        try await SnapshotTestSupport.expectNoRingWhileOff(
            MacPinField(
                digits: 4,
                value: .constant("48"),
                focusesWhenOn: true
            ),
            size: NSSize(width: 300, height: 60)
        )
    }
}
