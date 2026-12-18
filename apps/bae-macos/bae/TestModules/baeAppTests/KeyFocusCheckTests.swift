import AppKit
import SwiftUI
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The check that fails a case that can take the Mac's key focus outside a
/// foreground turn. Each case posts the notice AppKit posts as a window
/// becomes key or a sheet begins, and makes no window key and begins no
/// sheet: either would take the Mac's key focus, which the check keeps for
/// the turns.
@MainActor
@Suite("KeyFocusCheck")
struct KeyFocusCheckTests {
    @Test("a window that becomes key outside a turn fails the case")
    func keyOutsideATurnFails() {
        withKnownIssue {
            Self.becomeKey()
        } matching: {
            Self.isKeyChange($0)
        }
    }

    @Test("a sheet that begins outside a turn fails the case")
    func sheetOutsideATurnFails() {
        withKnownIssue {
            NotificationCenter.default.post(
                name: NSWindow.willBeginSheetNotification,
                object: Self.window()
            )
        } matching: {
            Self.isKeyChange($0)
        }
    }

    @Test(
        "a window that becomes key on the run loop fails the case of the hosted window open then"
    )
    func keyOnTheRunLoopFailsTheHostingCase() async throws {
        try await withKnownIssue {
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear,
                size: NSSize(width: 10, height: 10)
            ) { _, _ in
                // A block of the main queue runs outside the case's task,
                // as AppKit's own key change does.
                await withCheckedContinuation { done in
                    DispatchQueue.main.async {
                        MainActor.assumeIsolated { Self.becomeKey() }
                        done.resume()
                    }
                }
            }
        } matching: {
            Self.isKeyChange($0)
        }
    }

    @Test(
        "a window that becomes key during a turn passes",
        AppHost.foreground
    )
    func keyInATurnPasses() {
        Self.becomeKey()
    }

    private static func becomeKey() {
        NotificationCenter.default.post(
            name: NSWindow.didBecomeKeyNotification,
            object: window()
        )
    }

    /// A window that is never shown.
    private static func window() -> NSWindow {
        NSWindow(
            contentRect: .zero,
            styleMask: .borderless,
            backing: .buffered,
            defer: true
        )
    }

    nonisolated private static func isKeyChange(_ issue: Issue) -> Bool {
        issue.comments.contains {
            $0.rawValue.contains("while no case held a foreground turn")
        }
    }
}
