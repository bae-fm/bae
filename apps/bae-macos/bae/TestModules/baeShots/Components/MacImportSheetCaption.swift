import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportSheetCaption`, one shot for each row of its preview.
    public static var macImportSheetCaptionScenes: [ShotScene] {
        [
            component(
                "mac.component.import-sheet-caption.default",
                width: 842,
                height: 110
            ) {
                VStack(alignment: .leading, spacing: 0) {
                    MacImportSheetCaption(
                        sheet: PreviewData.fieldRecordingsSheet(
                            1,
                            bound: .describes(
                                container: PreviewData.fieldRecordingsContainer
                            )
                        ),
                        actions: captionActions
                    )
                    MacImportSheetCaption(
                        sheet: PreviewData.fieldRecordingsSheet(
                            2,
                            bound: .unresolved(
                                requested: ["Field Recordings CD2.flac"]
                            )
                        ),
                        actions: captionActions
                    )
                }
                .frame(width: 842, alignment: .leading)
            },
            longNameScene(
                "mac.component.import-sheet-caption.long-name-bound",
                width: 552,
                bound: true
            ),
            longNameScene(
                "mac.component.import-sheet-caption.long-name-unbound",
                width: 552,
                bound: false
            ),
            longNameScene(
                "mac.component.import-sheet-caption.long-name-bound-1200-points",
                width: 1200,
                bound: true
            ),
        ]
    }

    private static let captionActions = SheetCaptionActions(
        open: { _, _ in },
        place: { _, _ in },
        bind: { _, _, _ in }
    )

    private static let longAudioName =
        "A very long source filename that must remain inside its column.flac"

    /// A caption over a sheet and an audio file with long names, in a column
    /// `width` points wide: the release table's narrowest, or a wide one.
    private static func longNameScene(
        _ id: String,
        width: CGFloat,
        bound: Bool
    ) -> ShotScene {
        let audio = BridgeMappingContainer(
            fileId: longAudioName,
            name: longAudioName
        )
        let reference = BridgeSheetReferenceOptions(
            fileReference: longAudioName,
            bound: bound ? audio : nil,
            options: [
                BridgeSheetBindingOption(
                    fileId: longAudioName,
                    name: longAudioName,
                    offer: .offered
                )
            ]
        )
        let sheet = BridgeSheetGroup(
            sheetId: "descriptor.cue",
            name:
                "A long descriptor filename that must remain inside Source.cue",
            bound: bound
                ? .describes(container: audio)
                : .unresolved(requested: [longAudioName]),
            boundAudio: bound ? .one(reference: reference) : .none,
            unboundReferences: bound ? .none : .one(reference: reference),
            assigned: .disc(1),
            sideChoices: BridgeSheetSideChoice.discs(2)
        )
        return component(id, width: width, height: 40) {
            MacImportSheetCaption(
                sheet: sheet,
                actions: captionActions
            )
            .frame(width: width, alignment: .leading)
        }
    }
}
