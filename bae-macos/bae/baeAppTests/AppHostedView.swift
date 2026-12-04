import AppKit
import SwiftUI

@testable import bae

/// A view hosted in a window past the displays, in the started bae: it
/// reads the app's own stores, which the app installs for its windows
/// (`AppService.installEnvironment`), over the library the run's fixture
/// wrote. The tests share those stores, so one runs at a time
/// (`GridHost.alone`).
@MainActor
enum AppHostedView {
    /// Hosts `view` with the app's environment for the length of `body`.
    static func open<Content: View, Result>(
        _ view: Content,
        size: NSSize,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, NSView) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            _ = try await GridHost.library()
            guard let service = GridHost.delegate.appService else {
                preconditionFailure("the library closed while a test began")
            }
            return try await SnapshotTestSupport.withHostedWindow(
                service.installEnvironment(view),
                size: size,
                file: file,
                line: line
            ) { window, host in
                try await body(window, host)
            }
        }
    }
}
