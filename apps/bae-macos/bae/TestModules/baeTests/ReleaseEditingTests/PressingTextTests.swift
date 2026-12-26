import BaeKit
import FakeCore
import Testing

@testable import MacServices

/// A pressing's lines read the same shape whichever catalog stated it: the
/// place and the media, then what sets it apart.
struct PressingTextTests {
    private var separator: String {
        localizedCoreString("core.audio.list_separator")
    }

    /// Where a pressing was released and what it is made of, as core words
    /// them onto its record.
    private func summary(_ facts: BridgePressingFacts) -> String {
        PressingText.line(
            bridgeEditionTerms(year: nil, labels: [], area: facts.area)
                + bridgeMediaTerms(media: facts.media),
            reportingTo: BugReports(RecordingBugReporter())
        )
    }

    private func details(_ facts: BridgePressingFacts) -> String {
        PressingText.line(
            bridgePressingDetails(facts: facts),
            reportingTo: BugReports(RecordingBugReporter())
        )
    }

    @Test("A work's release lists its medium before its given name")
    func workReleaseListsMediumFirst() {
        let release = BridgeWorkReleaseSummary(
            releaseId: "release",
            albumId: "album",
            albumTitle: "Album Title",
            name: .named(name: "2014 reissue"),
            media: [.worded(label: .verbatim(text: "LP"))],
            cover: nil
        )
        #expect(
            release.metadataText(
                reportingTo: BugReports(RecordingBugReporter())
            )
                == ["LP", "2014 reissue"].joined(separator: separator)
        )
    }

    @Test("a MusicBrainz and a Discogs record of one pressing read alike")
    func bothCatalogsReadTheSameShape() {
        let musicBrainz = PreviewData.pressingFacts(
            country: "JP",
            media: PreviewData.media(.cd),
            status: .official,
            packaging: .jewelCase
        )
        let discogs = PreviewData.pressingFacts(
            country: "JP",
            media: PreviewData.media(.cd),
            status: .promotion,
            discogsDetails: [.reissue, .flac]
        )

        #expect(
            summary(musicBrainz) == summary(discogs)
        )
        #expect(
            summary(discogs)
                == [
                    PressingText.countryName(
                        "JP",
                        reportingTo: BugReports(RecordingBugReporter())
                    ), "CD",
                ]
                .joined(separator: separator)
        )
        #expect(
            details(musicBrainz)
                == localizedCoreString("core.pressing.packaging.jewel_case"),
            "an official release is not set apart by being official"
        )
        #expect(
            details(discogs)
                == [
                    localizedCoreString("core.pressing.status.promotion"),
                    localizedCoreString("core.pressing.discogs.reissue"),
                    "FLAC",
                ]
                .joined(separator: separator)
        )
    }

    @Test("a region is named through the catalog")
    func regionName() {
        let facts = PreviewData.pressingFacts(region: .ukAndEurope)
        #expect(
            summary(facts)
                == localizedCoreString("core.pressing.region.uk_and_europe")
        )
        #expect(
            summary(facts) != "core.pressing.region.uk_and_europe"
        )
    }

    @Test("each label is followed by its own catalog numbers")
    func labelsCarryTheirNumbers() {
        let within = localizedCoreString("core.label.list_separator")
        let terms = bridgeEditionTerms(
            year: .year(year: 2001),
            labels: [
                BridgeEditionLabel(
                    name: "Harbor Records",
                    catalogNumbers: ["HR-1", "HR-2"]
                ),
                BridgeEditionLabel(name: nil, catalogNumbers: ["TW-7"]),
            ],
            area: nil
        )
        #expect(
            PressingText.line(
                terms,
                reportingTo: BugReports(RecordingBugReporter())
            )
                == ["2001", "Harbor Records HR-1\(within)HR-2\(within)TW-7"]
                .joined(separator: separator)
        )
    }
}
