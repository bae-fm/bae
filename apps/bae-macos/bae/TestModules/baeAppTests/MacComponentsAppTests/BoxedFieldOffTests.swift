import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import FormFields
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct BoxedFieldOffTests {
    /// A field that is off, whatever view turned it off, looks like one that is
    /// on and dimmed as a whole. AppKit's own dimming of the text does not add
    /// to it.
    @Test(arguments: [false, true])
    func dimsAsAWhole(secret: Bool) async throws {
        let field = BoxedField(text: .constant("us-east-1"), secret: secret)
        let dimmed = try await picture(field.opacity(ThemeOpacity.off))
        let off = try await picture(field.disabled(true))
        #expect(off == dimmed)
    }

    private func picture(_ field: some View) async throws -> Data {
        try await SnapshotTestSupport.withHostedWindow(
            field.frame(width: 200),
            size: NSSize(width: 200, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let bitmap = try SnapshotTestSupport.bitmap(of: host)
            return try #require(bitmap.tiffRepresentation)
        }
    }
}
