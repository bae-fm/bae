import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// An S3 key's two fields, under what the sheet says about the key.
@MainActor
@Suite("S3 key fields")
struct MacS3KeyFieldsTests {
    private static let size = NSSize(width: 400, height: 300)
    private static let accessKey = "AKIA4EXAMPLENEW"
    private static let secretKey = "abcdefghijkl"

    @Test("A refusal stands over the typed key and keeps the focus chosen")
    func refusalStandsOverTheTypedKeyAndKeepsTheFocusChosen() async throws {
        let key = TypedKey(access: Self.accessKey, secret: Self.secretKey)
        try await SnapshotTestSupport.withHostedWindow(
            KeyFixture(key: key)
                .frame(height: Self.size.height, alignment: .top)
                .environment(BugReports.recording()),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let access = try accessField(in: host)
            let secret = try #require(
                host.firstDescendant(ofType: NSSecureTextField.self)
            )
            try HostedInput.click(
                at: NSPoint(x: access.bounds.midX, y: access.bounds.midY),
                in: access
            )
            try await SnapshotTestSupport.settle(host)
            let aboveNothing = top(of: access)

            key.refused = true
            try await SnapshotTestSupport.settle(host)

            #expect(access.stringValue == Self.accessKey)
            #expect(secret.stringValue == Self.secretKey)
            // The window's y runs up.
            #expect(top(of: access) < aboveNothing)
            #expect(top(of: secret) < top(of: access))

            try HostedInput.type("B", in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(key.access != Self.accessKey)
            #expect(key.access.contains("B"))
            #expect(key.secret == Self.secretKey)
        }
    }

    /// The editable field that draws its text.
    private func accessField(in host: NSView) throws -> NSTextField {
        try #require(
            SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .first { $0.isEditable && !($0 is NSSecureTextField) }
        )
    }

    private func top(of field: NSView) -> CGFloat {
        field.convert(field.bounds, to: nil).maxY
    }
}

@MainActor
@Observable
private final class TypedKey {
    var access: String
    var secret: String
    var refused = false

    init(access: String, secret: String) {
        self.access = access
        self.secret = secret
    }
}

private struct KeyFixture: View {
    @Bindable
    var key: TypedKey

    var body: some View {
        MacS3KeyFields(accessKey: $key.access, secretKey: $key.secret) {
            if key.refused {
                MacNotice(
                    title: "Could not use this key",
                    advice: "Check the access key ID and secret access key.",
                    error: nil,
                    look: .quiet
                )
            }
        }
    }
}
