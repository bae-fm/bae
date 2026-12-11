import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportSheetCaption`, one shot for each row of its preview.
    public static let macImportSheetCaptionScenes: [ShotScene] = [
        component(
            "mac.component.import-sheet-caption.default",
            page: true,
            width: 580,
            height: 110
        ) {
            VStack(alignment: .leading, spacing: 0) {
                ReleaseSheetCaption(
                    sheet: PreviewData.fieldRecordingsSheet(
                        1,
                        bound: .describes(
                            container: PreviewData.fieldRecordingsContainer
                        )
                    ),
                    actions: inertMappingActions().sheetCaption
                )
                ReleaseSheetCaption(
                    sheet: PreviewData.fieldRecordingsSheet(
                        2,
                        bound: .unresolved(
                            requested: ["Field Recordings CD2.flac"]
                        )
                    ),
                    actions: inertMappingActions().sheetCaption
                )
            }
            .frame(width: 580, alignment: .leading)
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
            unboundReferences: bound ? nil : [reference],
            assigned: .disc(1),
            sideChoices: BridgeSheetSideChoice.discs(2)
        )
        return component(id, width: width, height: 40) {
            ReleaseSheetCaption(
                sheet: sheet,
                actions: inertMappingActions().sheetCaption
            )
            .frame(width: width, alignment: .leading)
        }
    }
}
