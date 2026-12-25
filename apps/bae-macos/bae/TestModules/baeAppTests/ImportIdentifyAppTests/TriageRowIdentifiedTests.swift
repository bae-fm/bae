import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import MacServices
@testable import ReleaseEditing

/// What a candidate row draws about its release. Which reading a row holds is
/// core's answer and core tests it; these are about the summary and the arrow
/// the row draws from it. Which line an unidentified row draws, and the card
/// the library's facts line opens, are the `import-release-queue` and
/// `release-records-card` shots', and how the arrow looks the
/// `import-rows-record-arrow` shot's.
@Suite("Triage row rendering")
struct TriageRowIdentifiedTests {
    @MainActor
    @Test("a row filled from tags summarizes its draft")
    func prefilledRowSummarizesItsDraft() throws {
        let album = try #require(
            PreviewData.triageRowPrefilledFromTags.reading.album
        )
        let summary = ImportReleaseSummary(album: album)
        #expect(summary.title == "Album Title Twelve")
        #expect(summary.artist == "Artist Name")
    }

    /// The summary names the album and its artist, and nothing about where
    /// they came from: what the arrow says is said by the arrow.
    @MainActor
    @Test("a row read from a record summarizes its draft alone")
    func aRowReadFromARecordSummarizesItsDraft() throws {
        let album = try #require(
            PreviewData.triageRowReadFromRecord.reading.album
        )
        let summary = ImportReleaseSummary(album: album)
        #expect(summary.title == "Album Title Fifteen")
        #expect(summary.artist == "Artist Name")
    }

    /// Every folder check resolves to a sentence from the app's `Core` table
    /// rather than falling back to its key.
    @Test(
        "every folder check resolves to its own sentence",
        arguments: [
            BridgeFolderCheck.sourceTracksUnknown,
            .mediumDisagrees(folder: .cdRip),
            .mediumDisagrees(folder: .notCdAudio(sampleRateHz: 96_000)),
        ]
    )
    func everyFolderCheckResolvesToItsOwnSentence(
        _ folderCheck: BridgeFolderCheck
    ) throws {
        let text = try #require(folderCheck.localizedText)
        #expect(!text.isEmpty)
        #expect(text != bridgeFolderCheckKey(folderCheck: folderCheck))
        #expect(!text.contains("%"), "every operand is filled in")
    }

    /// Audio no CD holds is stated with its rate, which a row does not have
    /// at hand: without it there is no sentence to show.
    @Test("audio no CD holds needs its rate to be stated")
    func audioNoCdHoldsNeedsItsRateToBeStated() {
        let stated = BridgeFolderCheck.mediumDisagrees(
            folder: .notCdAudio(sampleRateHz: 96_000)
        )
        #expect(stated.localizedText?.contains("96") == true)
        #expect(
            BridgeFolderCheck.mediumDisagrees(
                folder: .notCdAudio(sampleRateHz: nil)
            )
            .localizedText == nil
        )
    }
}
