import BaeKit
import SearchSignals
import Testing

struct SignalBadgeStyleTests {
    @Test(
        "a sentence names each lookup step",
        arguments: [
            (BridgeLookupStep.discId, "Disc ID"),
            (.barcode, "barcode"),
            (.catalog, "catalog number"),
            (.isrc, "ISRC"),
            (.titleSearch, "title search"),
            (.pressing, "pressing lookup"),
        ]
    )
    func sentenceLabelNamesEachLookupStep(
        step: BridgeLookupStep,
        label: String
    ) {
        #expect(SignalBadgeStyle.sentenceLabel(for: step) == label)
    }
}
