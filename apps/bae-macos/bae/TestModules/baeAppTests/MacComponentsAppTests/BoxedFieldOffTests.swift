import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import FormFields
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct BoxedFieldOffTests {
    /// The field `MacTextField` dims while it is off draws its text as bright
    /// as one that is on, so that the row's dimming is the one dimming the
    /// text takes.
    @Test(arguments: [false, true])
    func drawsTheSameTextOffAsOn(secret: Bool) async throws {
        let on = try await picture(off: false, secret: secret)
        let off = try await picture(off: true, secret: secret)
        #expect(on == off)
    }

    private func picture(off: Bool, secret: Bool) async throws -> Data {
        try await SnapshotTestSupport.withHostedWindow(
            BoxedField(text: .constant("us-east-1"), secret: secret)
                .disabled(off)
                .frame(width: 200),
            size: NSSize(width: 200, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let bitmap = try SnapshotTestSupport.bitmap(of: host)
            return try #require(bitmap.tiffRepresentation)
        }
    }
}
