import AppKit
import SwiftUI
import Testing

@testable import FormFields
@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What bae's fields tell macOS's AutoFill they take. AppKit guesses at a
/// field that states nothing, and opens AutoFill's list under it when the
/// words around it read like a contact's name or a saved key.
@MainActor
@Suite("What fields tell AutoFill")
struct FieldAutoFillTests {
    @Test("A field that names nothing AutoFill stores leaves nothing to guess")
    func aPlainFieldLeavesNothingToGuess() throws {
        let type = try #require(EditingTextField().contentType)
        // AppKit guesses at a field with an empty type too.
        #expect(!type.rawValue.isEmpty)
    }

    @Test("The two fields of an S3 key take a saved name and its password")
    func anS3KeyTakesASavedNameAndPassword() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            MacS3KeyFields(accessKey: .constant(""), secretKey: .constant("")),
            size: NSSize(width: 400, height: 130)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            let secret = try #require(
                fields.first { $0 is NSSecureTextField }
            )
            let accessKey = try #require(
                fields.first { !($0 is NSSecureTextField) }
            )
            #expect(accessKey.contentType == .username)
            // AutoFill offers passwords under each secure field itself.
            #expect(secret.contentType == nil)
        }
    }
}
