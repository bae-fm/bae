import AppKit
import SwiftUI

@testable import MacServices
@testable import bae
@testable import baeTestSupport

/// A view hosted over the stores and the core of the running app, the ones
/// its own windows read, on the library the run's fixture wrote.
@MainActor
enum HostedInApp {
    /// Hosts `view` in a window of `size` with the app's environment
    /// installed (`AppService.installEnvironment`), once no other test uses
    /// the app's stores, and runs `body` with the window and its host. What
    /// `view` sets itself for the environment keys the app installs wins
    /// over the app's value, as a fake a test needs for a write does.
    static func hosting<Content: View, Value>(
        _ view: Content,
        size: NSSize,
        _ body: (NSWindow, NSView) async throws -> Value
    ) async throws -> Value {
        _ = try await GridHost.library()
        guard let service = GridHost.delegate.appService else {
            preconditionFailure("the library closed while a test began")
        }
        return try await GridHost.alone {
            try await SnapshotTestSupport.withHostedWindow(
                service.installEnvironment(view),
                size: size
            ) { window, host in
                try await body(window, host)
            }
        }
    }

    /// Runs `body` with the app's own `UiStore`, once no other test uses the
    /// app's stores, and clears the error the test left in it.
    static func withUiStore<Value>(
        _ body: (UiStore) async throws -> Value
    ) async throws -> Value {
        let target = try await GridHost.library()
        return try await GridHost.alone {
            defer { target.uiStore.clearError() }
            return try await body(target.uiStore)
        }
    }
}
