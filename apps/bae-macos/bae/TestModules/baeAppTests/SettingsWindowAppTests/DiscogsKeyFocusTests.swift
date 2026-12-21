import AppKit
import Observation
import SwiftUI
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
@Suite("The Discogs key's field")
struct DiscogsKeyFocusTests {
    private func keyField(in host: NSView) throws -> NSTextField {
        try #require(
            SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .first {
                    $0.accessibilityLabel() == String(localized: "API key")
                }
        )
    }

    /// The key field takes the keyboard as soon as it is in a window, which
    /// SwiftUI gives it only after installing it: Settings opened at the key
    /// lands the cursor in it.
    @Test("the key field takes the keyboard as it shows")
    func theKeyFieldTakesTheKeyboard() async throws {
        let size = NSSize(width: 500, height: 200)
        try await SnapshotTestSupport.withHostedWindow(
            DiscogsSettingsContent(
                draft: .constant(""),
                status: .notConfigured,
                isEnabled: true,
                isValidating: false,
                wasRejected: false,
                saveError: nil,
                readError: nil,
                onSave: {},
                onRecheck: {},
            )
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            let field = try keyField(in: host)
            try await Wait.untilLaidOut(host) {
                field.currentEditor() != nil
                    && field.currentEditor() === window.firstResponder
            }
        }
    }

    @Test("the key field follows the Search Discogs switch")
    func theKeyFieldFollowsTheSearchSwitch() async throws {
        let size = NSSize(width: 500, height: 200)
        let search = SearchSwitch()
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedKeyRows(search: search)
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            let field = try keyField(in: host)
            #expect(!field.isAccessibilityEnabled())
            #expect(field.currentEditor() == nil)

            search.isOn = true
            try await Wait.untilLaidOut(host) {
                field.isAccessibilityEnabled() && field.currentEditor() != nil
                    && field.currentEditor() === window.firstResponder
            }

            search.isOn = false
            try await Wait.untilLaidOut(host) {
                !field.isAccessibilityEnabled() && field.currentEditor() == nil
            }
            #expect(field.stringValue == "fixture-key")
            // SwiftUI dims the entire box. AppKit must draw the draft at full opacity.
            #expect(field.isEnabled)
        }
    }
}

/// The Search Discogs switch's state, which the key's rows follow.
@MainActor
@Observable
private final class SearchSwitch {
    var isOn = false
}

private struct SwitchedKeyRows: View {
    let search: SearchSwitch

    var body: some View {
        DiscogsSettingsContent(
            draft: .constant("fixture-key"),
            status: .notConfigured,
            isEnabled: search.isOn,
            isValidating: false,
            wasRejected: false,
            saveError: nil,
            readError: nil,
            onSave: {},
            onRecheck: {},
        )
    }
}
