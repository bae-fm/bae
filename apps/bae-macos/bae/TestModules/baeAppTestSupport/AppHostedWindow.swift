import AppKit
import SwiftUI

@testable import ShotsHarness
@testable import baeTestSupport

/// A component in a window past the displays, with the app's stores over a
/// fresh empty fake library. Tests that share the display run in turns.
@MainActor
enum AppHostedWindow {
    /// What a hosted view draws with, beside the app's stores.
    enum Surroundings {
        /// Only what the app installs for its windows
        /// (`AppService.installEnvironment`).
        case stores
        /// Also what the primary window installs for its views: its window
        /// background, and its shell actions (Settings, the Storage Manager,
        /// the bug reporter) as the preview ones, which write a log line in
        /// place of opening a window.
        case mainWindow
    }

    /// `view` in `surroundings`, framed to `size` and hosted for the length
    /// of `body`, as `SnapshotTestSupport.withHostedWindow` hosts it.
    static func with<Value>(
        _ view: some View,
        in surroundings: Surroundings,
        size: NSSize,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, HostedView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await GridHost.alone {
            try await RunningApp.host.withFakeEnvironment(
                for: view,
                in: surroundings
            ) { installed, answers in
                try await SnapshotTestSupport.withHostedWindow(
                    installed,
                    size: size,
                    fake: answers,
                    file: file,
                    line: line,
                    body
                )
            }
        }
    }

    /// Moves `window` onto the virtual display, whose frames a wait for the
    /// app to settle reads.
    static func putOnDisplay(_ window: NSWindow) throws {
        let display = try GridHost.display()
        let area = try display.screen().visibleFrame
        window.setFrameTopLeftPoint(NSPoint(x: area.minX, y: area.maxY))
    }
}
