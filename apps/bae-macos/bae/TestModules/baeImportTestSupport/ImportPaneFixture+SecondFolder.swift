import BaeKit
import FakeCore

@testable import Fixtures
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A second Found folder beside the fixture's, for a selection of two.
extension ImportPaneFixture {
    /// The folder `addSecondFolder` lists under the fixture's.
    nonisolated static let secondTitle = "Release 02"
    nonisolated static let secondKey = ImportListFixture.key(
        for: secondTitle
    )

    /// The second folder. With `MappingFixtures.unboundSheetTable` as its
    /// mapping, its pane offers *Unlink*.
    static func secondFolder(
        mapping: PreviewMappingTable? = nil
    ) -> FakeImportCandidates.Candidate {
        .init(
            MappingFixtures.reads(
                mapping: mapping,
                candidateKey: secondKey,
                folderName: secondTitle
            )
        )
    }

    /// Lists a second folder under the fixture's, each row of which selects
    /// its own folder. The second row offers `offering`, a selection of both
    /// offers `offeringBoth`, and the second folder's pane reads `candidate`.
    static func addSecondFolder(
        to fake: FakeImport,
        offering action: BridgeCandidateAction? = nil,
        offeringBoth: BridgeCandidateAction = .import,
        candidate: FakeImportCandidates.Candidate = secondFolder()
    ) {
        let offers: [BridgeSelectionOffer] =
            action.map { [.fixture($0, count: 1, enabled: true)] } ?? []
        let rows = [
            ImportListFixture.item(title),
            ImportListFixture.item(secondTitle, offers: offers),
        ]
        fake.list.fixture.change {
            $0 = fixture(rows: rows)
        }
        fake.list.selectionSummary.change {
            $0 = { keys in
                guard keys.count > 1 else {
                    return .init(
                        count: 1,
                        single: .candidate(key: keys[0]),
                        offers: []
                    )
                }
                return .init(
                    count: UInt64(keys.count),
                    single: nil,
                    offers: [
                        .fixture(
                            offeringBoth,
                            count: UInt64(keys.count),
                            enabled: true
                        )
                    ]
                )
            }
        }
        fake.candidates.candidates.change { $0[secondKey] = candidate }
    }

    /// Clicks the second folder's row and returns once the pane reads that
    /// folder.
    static func showSecondFolder(in run: HarnessWindow) async throws {
        try HostedInput.click(row: 1, in: ImportListFixture.table(in: run))
        try await run.settled("the second folder's pane to show") {
            run.calls("importCandidateLeftOut.setId").last
                == ImportPaneFixture.secondKey.base64EncodedString()
        }
    }
}
