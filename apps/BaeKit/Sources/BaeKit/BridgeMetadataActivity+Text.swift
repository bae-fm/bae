import Foundation

extension BridgeMetadataActivity {
    /// What the Downloading metadata line says at its end: what the downloads
    /// wait for, else how many people are done ("3 of 12 people"), from
    /// core's catalog.
    public var countText: String {
        wait?.text
            ?? localizedCoreString(
                "core.activity.metadata_people",
                Int64(batch.done),
                Int64(batch.total)
            )
    }

    /// The share of the batch's people done, which the line's bar shows.
    public var share: Double {
        Double(batch.done) / Double(batch.total)
    }
}
