import AppKit
import BaeKit
import BaeKitServices
import Foundation
import SwiftUI
import Testing

@testable import MacServices
@testable import baeTestSupport

/// The catalog controls in Settings › Import, a switch in a build without
/// mirrors and a menu of servers in one with them, and what the Find online
/// pane says when they leave nothing to ask.
@MainActor
@Suite("The metadata source switches")
struct FindOnlineSourceSwitchTests {
    /// The settings tab's controls write through Importer calls that pass the
    /// catalog and the value it is being set to straight through. Absolute,
    /// not a flip, so two windows disagreeing cannot leave the setting
    /// inverted.
    @Test("the write carries the source and the value it is being set to")
    func theWriteCarriesTheValueItIsSetTo() async throws {
        let recorder = SourceSwitchRecorder()
        let importer = recorder.importer

        try await importer.setCatalogEnabled(.discogs, false)
        try await importer.setCatalogServer(.musicBrainz, .official)

        #expect(
            recorder.writes == [
                .enabled(.discogs, false), .server(.musicBrainz, .official),
            ]
        )
    }

    /// A refusal from core reaches the surface, which is what puts the checkbox
    /// back where it was and shows the reason.
    @Test("a refused write is thrown, not swallowed")
    func aRefusedWriteIsThrown() async {
        let recorder = SourceSwitchRecorder()
        recorder.refusal = StubError.notImplemented

        await #expect(throws: StubError.self) {
            try await recorder.importer.setCatalogEnabled(.discogs, false)
        }
    }

    /// Every string these controls introduced ships translated everywhere the
    /// rest of the catalog does.
    @Test("the source-switch strings ship in every locale")
    func theSourceSwitchStringsShipInEveryLocale() throws {
        let strings = try StringCatalog.strings()

        func locales(_ key: String) throws -> Set<String> {
            let entry = try #require(strings[key] as? [String: Any])
            let localizations = try #require(
                entry["localizations"] as? [String: Any]
            )
            return Set(localizations.keys)
        }

        let reference = try locales("Search")
        for key in [
            "Search %@",
            "bae mirror",
            "MusicBrainz server",
            "Discogs server",
            "Discogs key",
            "Turn off Discogs?",
            "No source to search",
            "Add %@ to find more pressings",
            "Many regional releases, reissues and vinyl pressings are only on %@. Tokens are free: create one in your %@ account settings.",
        ] {
            #expect(try locales(key) == reference, "\(key) is missing locales")
        }
    }
}

/// Collects what the catalog controls write, and optionally refuses the way
/// core does when a write would leave nothing to ask.
@MainActor
private final class SourceSwitchRecorder {
    enum Write: Equatable {
        case enabled(BridgeLookupCatalog, Bool)
        case server(BridgeLookupCatalog, BridgeCatalogServer)
    }

    var writes: [Write] = []
    var refusal: (any Error)?

    var importer: Importer {
        Importer(
            setCatalogServer: { [self] catalog, server in
                if let refusal { throw refusal }
                writes.append(.server(catalog, server))
            },
            setCatalogEnabled: { [self] catalog, enabled in
                if let refusal { throw refusal }
                writes.append(.enabled(catalog, enabled))
            }
        )
    }
}
