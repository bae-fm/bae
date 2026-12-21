import AppKit
import SwiftUI

@testable import MacServices
@testable import baeTestSupport

/// Hosts a component with the app's stores on an empty fake library.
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
        try await AppHostedWindow.with(view, in: .stores, size: size) {
            window,
            host in
            try await body(window, host)
        }
    }

    /// Gives the error alert test a fresh store for the windows it opens.
    static func withUiStore<Value>(
        _ body: (UiStore) async throws -> Value
    ) async throws -> Value {
        try await GridHost.alone {
            try await body(UiStore())
        }
    }
}
