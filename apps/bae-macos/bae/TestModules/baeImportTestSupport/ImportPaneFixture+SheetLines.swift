import BaeKit
import FakeCore

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A folder whose CUE sheet has a FILE line that no audio is bound to.
extension ImportPaneFixture {
    /// The fixture's folder with a CUE sheet that no audio is bound to.
    static var candidateWithAnUnboundSheet: FakeImportCandidates.Candidate {
        .init(
            MappingFixtures.reads(
                mapping: MappingFixtures.unboundSheetTable,
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
    }

    /// Core offers the folder's audio file to each FILE line.
    static func answerSheetLines(on fake: FakeImport) {
        fake.candidates.sheetLineOptions.change {
            $0 = { _, _ in
                BridgeSheetLineOptions(options: [
                    BridgeSheetBindingOption(
                        fileId: MappingFixtures.containerId,
                        name: MappingFixtures.containerId,
                        offer: .offered
                    )
                ])
            }
        }
    }

    /// Opens the pop-up of the sheet's FILE line, and returns once it lists
    /// the folder's audio file.
    static func openAudioMenu(in run: HarnessWindow) async throws {
        try run.click(at: run.middle(of: "Audio file", as: .popUpButton))
        try await run.settled("the pop-up to list the audio file") {
            OpenMenu.line(MappingFixtures.containerId) != nil
        }
    }
}
