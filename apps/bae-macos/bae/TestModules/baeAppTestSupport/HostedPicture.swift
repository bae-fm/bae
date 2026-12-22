import AppKit
import SwiftUI
import Testing

@testable import baeTestSupport

/// A hosted view's drawn picture. Two are equal when their pixels are, and a
/// failed comparison prints the size of each.
public struct HostedPicture: Equatable {
    public let pixelsWide: Int
    public let pixelsHigh: Int
    public let tiff: Data
}

extension SnapshotTestSupport {
    /// What `view` draws in a window of `size`, which keeps that size. A
    /// window that takes its size from its content resizes at a time a test
    /// cannot tell, so two pictures of it could differ in size.
    @MainActor
    public static func picture(
        of view: some View,
        size: NSSize
    ) async throws -> HostedPicture {
        try await withHostedWindow(view, size: size, sizing: []) { _, host in
            try await settle(host)
            return try picture(of: host)
        }
    }

    /// What `host` draws now.
    @MainActor
    public static func picture(of host: NSView) throws -> HostedPicture {
        let bitmap = try bitmap(of: host)
        return HostedPicture(
            pixelsWide: bitmap.pixelsWide,
            pixelsHigh: bitmap.pixelsHigh,
            tiff: try #require(bitmap.tiffRepresentation)
        )
    }
}
