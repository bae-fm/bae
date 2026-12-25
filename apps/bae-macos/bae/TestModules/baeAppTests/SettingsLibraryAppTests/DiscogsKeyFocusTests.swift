import AppKit
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppTestSupport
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

    @Test("the key field selects its text and points in the chosen accent")
    func theKeyFieldSelectsInTheChosenAccent() async throws {
        let size = NSSize(width: 500, height: 200)
        let accent = AccentChoice.mint
        let search = SearchSwitch()
        search.isOn = true
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedKeyRows(search: search)
                .frame(width: size.width, height: size.height)
                .appearance(mode: .dark, accent: accent, tone: .midnight),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .darkAqua)
            let field = try keyField(in: host)
            try await Wait.untilLaidOut(host) {
                field.currentEditor() != nil
                    && field.currentEditor() === window.firstResponder
            }
            let editor = try #require(window.firstResponder as? NSTextView)
            try SnapshotTestSupport.expectColours(
                of: editor,
                in: window,
                are: accent
            )
        }
    }

    @Test("Undo and Redo reach the typed key")
    func undoAndRedoReachTheDraft() async throws {
        let size = NSSize(width: 500, height: 200)
        let search = SearchSwitch()
        search.isOn = true
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedKeyRows(search: search)
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            let field = try keyField(in: host)
            try await Wait.untilLaidOut(host) {
                field.currentEditor() != nil
                    && field.currentEditor() === window.firstResponder
            }
            // Typing replaces the key, which the focus selected.
            try HostedInput.type("typed-key", in: window)
            #expect(search.draft == "typed-key")

            try HostedInput.undo(in: window)
            #expect(search.draft == "fixture-key")

            try HostedInput.redo(in: window)
            #expect(search.draft == "typed-key")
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

            // The box shows its focus ring from the first typed character.
            try HostedInput.type("typed-key", in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(search.draft == "typed-key")

            search.isOn = false
            try await Wait.untilLaidOut(host) {
                !field.isAccessibilityEnabled() && field.currentEditor() == nil
            }
            #expect(field.stringValue == "typed-key")
            // The box loses its focus ring: it draws as one that was never
            // focused.
            try await SnapshotTestSupport.settle(host)
            let untouched = SearchSwitch()
            untouched.draft = search.draft
            let neverOn = try await SnapshotTestSupport.picture(
                of: SwitchedKeyRows(search: untouched)
                    .frame(width: size.width, height: size.height),
                size: size
            )
            #expect(try SnapshotTestSupport.picture(of: host) == neverOn)
            // SwiftUI dims the entire box. AppKit must draw the draft at full opacity.
            #expect(field.isEnabled)
        }
    }
}

/// The Search Discogs switch's state and the typed key, which the key's rows
/// follow.
@MainActor
@Observable
private final class SearchSwitch {
    var isOn = false
    var draft = "fixture-key"
}

private struct SwitchedKeyRows: View {
    let search: SearchSwitch

    var body: some View {
        @Bindable
        var search = search
        DiscogsSettingsContent(
            draft: $search.draft,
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
