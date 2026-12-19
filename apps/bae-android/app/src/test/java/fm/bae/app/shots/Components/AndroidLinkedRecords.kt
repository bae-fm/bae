package fm.bae.app.shots

import fm.bae.app.ui.library.LinkedRecords
import org.junit.Test
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/**
 * The component shots of `AndroidLinkedRecords`, one for each row of its preview, in a 364-wide column. The app links
 * two catalogs, MusicBrainz and Discogs, so a row that the preview draws with a Wikidata record shows the catalogs the app has.
 */
class AndroidLinkedRecordsShots : BaeBoardShot() {
    @Test
    fun androidComponentLinkedRecordsTwoRecords() =
        component("android.component.linked-records.two-records") {
            LinkedRecords(
                records = listOf(record(BridgeLookupCatalog.DISCOGS, "284731")),
                unlinked = listOf(BridgeLookupCatalog.MUSIC_BRAINZ),
                onLink = {},
            )
        }

    @Test
    fun androidComponentLinkedRecordsEveryCatalogLinked() =
        component("android.component.linked-records.every-catalog-linked") {
            LinkedRecords(
                records = listOf(record(BridgeLookupCatalog.DISCOGS, "284731"), record(BridgeLookupCatalog.MUSIC_BRAINZ, "7d1c0e52")),
                unlinked = emptyList(),
                onLink = {},
            )
        }
}

private fun record(
    catalog: BridgeLookupCatalog,
    id: String,
) = BridgeLinkedRecord(catalog, id, "https://example.test/$id")
