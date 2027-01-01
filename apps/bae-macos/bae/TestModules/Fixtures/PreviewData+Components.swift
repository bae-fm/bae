import BaeKit
import SwiftUI

@testable import MacServices

// Fixtures for the component shots.
@MainActor
extension PreviewData {
    /// A core diagnostic: a generic line and a copyable detail.
    public static let displayErrorWithDetail: DisplayError = {
        guard
            let error = DisplayError(
                BridgeError.Diagnostic(
                    category: .database,
                    detail: "no such table: releases (code 1)"
                ) as any Error
            )
        else {
            fatalError("a Diagnostic error always yields a DisplayError")
        }
        return error
    }()

    /// A failure a second try can get past: a core line with a detail, from
    /// a call that reached no one.
    public static let displayErrorRetryable = DisplayError(
        line: "Could not connect. Check your network connection.",
        detail: "timed out connecting to the library's storage"
    )
}

// The record fixtures stay off the main actor: the library fixtures that
// give a release its records are built there too.
extension PreviewData {
    /// A release the two asked catalogs describe — what an import that
    /// paired a MusicBrainz release with a Discogs one commits.
    public static var releaseRecordsPair: [BridgeReleaseRecord] {
        [
            record(.musicBrainz, "mb-release-1"),
            record(.discogs, "424242"),
        ]
    }
}
