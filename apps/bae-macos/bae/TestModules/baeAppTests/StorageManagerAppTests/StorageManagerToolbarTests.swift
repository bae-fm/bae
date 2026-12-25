import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Inspector button in the Storage manager's toolbar, which shows and
/// hides the inspector beside the list and draws on while it shows.
@MainActor
@Suite("The Storage manager's Inspector button", .serialized)
struct StorageManagerToolbarTests {
    @Test("A press while the inspector shows hides it and turns the button off")
    func theInspectorButtonAsksToHideTheInspectorAndTurnsOff() async throws {
        try await StorageManagerFixture.open { run, _ in
            #expect(try run.lists("Select a release"))
            #expect(try Self.inspectorButtonIsOn(in: run))

            let over = try await run.overBudget(
                .storageManager(.hideInspector),
                performing: { try run.press("Inspector") }
            )

            #expect(try !run.lists("Select a release"))
            #expect(try !Self.inspectorButtonIsOn(in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A press while the inspector is hidden shows it and turns on")
    func theInspectorButtonAsksToShowTheInspectorAndTurnsOn() async throws {
        try await StorageManagerFixture.open(inspectorPresented: false) {
            run,
            _ in
            #expect(try !run.lists("Select a release"))
            #expect(try !Self.inspectorButtonIsOn(in: run))

            let over = try await run.overBudget(
                .storageManager(.showInspector),
                performing: { try run.press("Inspector") }
            )

            #expect(try run.lists("Select a release"))
            #expect(try Self.inspectorButtonIsOn(in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Whether the Inspector button draws any of the accent, which it draws
    /// its glyph in while it is on. The accessibility tree says nothing of
    /// that look.
    private static func inspectorButtonIsOn(in run: HarnessWindow) throws
        -> Bool
    {
        let box = run.frame(of: try run.control("Inspector"))
        var resolved: NSColor?
        run.window.effectiveAppearance.performAsCurrentDrawingAppearance {
            resolved = NSColor(Theme.accent).usingColorSpace(.sRGB)
        }
        let accent = try #require(resolved)
        // The toolbar is outside the content view, in the window's frame.
        let frame = try #require(run.window.contentView?.superview)
        let inWindow = NSRect(
            origin: run.inWindow(CGPoint(x: box.minX, y: box.maxY)),
            size: box.size
        )
        let bitmap = try SnapshotTestSupport.bitmap(
            of: frame,
            in: frame.convert(inWindow, from: nil)
        )
        for x in 0..<bitmap.pixelsWide {
            for y in 0..<bitmap.pixelsHigh {
                let colour = try #require(
                    bitmap.colorAt(x: x, y: y)?.usingColorSpace(.sRGB)
                )
                // The capture's colour profile moves each part of the accent
                // by less than 0.1.
                if abs(colour.redComponent - accent.redComponent) < 0.1,
                    abs(colour.greenComponent - accent.greenComponent) < 0.1,
                    abs(colour.blueComponent - accent.blueComponent) < 0.1
                {
                    return true
                }
            }
        }
        return false
    }
}
