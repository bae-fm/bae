import BaeKit

@testable import MacServices

extension PreviewData {
    /// What a fixture's pressing is: a country by its ISO code or a
    /// region, and its media. Every other fact is unstated unless a
    /// fixture names it.
    public static func pressingFacts(
        country: String? = nil,
        region: BridgeRegion? = nil,
        media: [BridgeMediaCount] = [],
        status: BridgeReleaseStatus? = nil,
        packaging: BridgePackaging? = nil,
        discogsDetails: [BridgeDiscogsDetail] = []
    ) -> BridgePressingFacts {
        BridgePressingFacts(
            area: country.map { .country(code: $0) }
                ?? region.map { .region(region: $0) },
            media: media,
            status: status,
            packaging: packaging,
            discogsDetails: discogsDetails
        )
    }

    /// `count` of one medium.
    public static func media(_ medium: BridgeMedium, _ count: UInt32 = 1)
        -> [BridgeMediaCount]
    {
        [BridgeMediaCount(medium: medium, count: count)]
    }
}
extension BridgePressing {
    /// A fixture's pressing row, stating what its lead record states: its
    /// records agree, so no value names a catalog. Unless a fixture says so,
    /// the row does not hold the candidate's linked release, and bae is not
    /// reading it as identification's own pick.
    init(
        releases: [BridgeMetadataResult],
        labels: [BridgeEditionLabel] = [],
        documentFailure: BridgeLookupFailure? = nil,
        pick: BridgePressingLink,
        chosen: Bool = false,
        pickBeingRead: Bool = false,
        inLibrary: Bool = false,
        agreements: BridgeAgreements? = nil
    ) {
        let lead = releases.first
        let facts = lead?.facts ?? PreviewData.pressingFacts()
        let area = bridgeEditionTerms(year: nil, labels: [], area: facts.area)
        let media = bridgeMediaTerms(media: facts.media)
        self.init(
            releases: releases,
            labels: labels.map { line in
                BridgeStatedLabelLine(
                    names: line.name.map { [$0] } ?? [],
                    catalogNumbers: line.catalogNumbers.map {
                        BridgeTextStatement(text: $0, catalogs: [])
                    }
                )
            },
            years: (lead?.year)
                .map {
                    [BridgeYearStatement(year: $0, catalogs: [])]
                } ?? [],
            documentFailure: documentFailure,
            pick: pick,
            areas: area.isEmpty
                ? [] : [BridgeTermsStatement(terms: area, catalogs: [])],
            media: media.isEmpty
                ? [] : [BridgeTermsStatement(terms: media, catalogs: [])],
            details: bridgePressingDetails(facts: facts),
            chosen: chosen,
            pickBeingRead: pickBeingRead,
            inLibrary: inLibrary,
            agreements: agreements
        )
    }
}

extension BridgeRawPressingEdit {
    /// A fixture's pressing form, its empty-list flags following `facts` as
    /// core sets them.
    init(
        year: String,
        labels: [BridgeLabelRow],
        barcodes: [BridgeBarcodeRow],
        facts: BridgePressingFacts
    ) {
        self.init(
            year: year,
            labels: labels,
            barcodes: barcodes,
            facts: facts,
            mediaIsEmpty: facts.media.isEmpty,
            discogsDetailsAreEmpty: facts.discogsDetails.isEmpty
        )
    }

    /// Make `changes` to the label rows as core makes them.
    mutating func apply(_ changes: [BridgeLabelChange]) throws {
        labels = BridgeLabelRow.rows(
            try bridgeLabelsAfter(
                labels: labels.map(\.label),
                changes: changes
            )
        )
    }

    /// Make `changes` to the barcode rows as core makes them.
    mutating func apply(_ changes: [BridgeBarcodeChange]) throws {
        barcodes = BridgeBarcodeRow.rows(
            try bridgeBarcodesAfter(
                barcodes: barcodes.map(\.barcode),
                changes: changes
            )
        )
    }
}
