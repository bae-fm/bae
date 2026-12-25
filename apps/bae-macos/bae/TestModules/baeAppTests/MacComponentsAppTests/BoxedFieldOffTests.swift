import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import FormFields
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct BoxedFieldOffTests {
    /// A field that is off, whatever view turned it off, looks like one that is
    /// on and dimmed as a whole. AppKit's own dimming of the text does not add
    /// to it.
    @Test(arguments: [false, true])
    func dimsAsAWhole(secret: Bool) async throws {
        let field = BoxedField(
            text: .constant("us-east-1"),
            kind: secret ? .secret : .plain()
        )
        let dimmed = try await picture(field.opacity(ThemeOpacity.off))
        let off = try await picture(field.disabled(true))
        #expect(off == dimmed)
    }

    private func picture(_ field: some View) async throws -> HostedPicture {
        try await SnapshotTestSupport.picture(
            of: field.frame(width: 200),
            size: NSSize(width: 200, height: 40)
        )
    }
}
