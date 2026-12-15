package fm.bae.app

import fm.bae.app.data.TestImages
import java.io.File

/**
 * [BrowseTestApp] with catalogs that answer: MusicBrainz knows [HARBOR_ARTIST] as a band with [BAND_MEMBER] in it, and
 * finds [OTHER_MATCH] for [OTHER_SEARCH]; Wikidata, Wikipedia and Wikimedia Commons answer for the band's record.
 */
class CatalogTestApp : BrowseTestApp() {
    val catalogs by lazy { TestCatalogs(catalogAnswers()) }

    override fun onCreate() {
        // The host reads the server's address when a library opens, which is after the app's startup.
        File(filesDir, ".bae").apply { mkdirs() }.resolve(CATALOG_SERVER_FILE).writeText(catalogs.origin)
        super.onCreate()
    }

    override fun onTerminate() {
        super.onTerminate()
        catalogs.close()
    }
}

/**
 * The file in bae's folder under the app's files that the host build reads its server's address from (bae-app-dir's
 * `host_test_catalog_server`).
 */
private const val CATALOG_SERVER_FILE = "host-test-catalog-server"

/** The MusicBrainz id of [HARBOR_ARTIST]'s record. */
const val BAND_RECORD = "mb-harbor"

/** The name MusicBrainz gives [HARBOR_ARTIST]. */
const val CATALOG_NAME = "The Harbor Kettle Choir"

/** What MusicBrainz says of [HARBOR_ARTIST] in its search's results. */
const val MATCH_NOTE = "the harbor singers"

/** The one member MusicBrainz names of [HARBOR_ARTIST]. */
const val BAND_MEMBER = "Nils Brindle"

/** A name a test types on the search screen, and the one artist MusicBrainz finds for it. */
const val OTHER_SEARCH = "Teaspoon Band"
const val OTHER_MATCH = "Teaspoon Band Quartet"

/** MusicBrainz' and Wikipedia's bios of [HARBOR_ARTIST]. */
const val CATALOG_BIO = "MusicBrainz writes of the choir."
const val WIKIPEDIA_BIO = "Wikipedia writes of the choir."

/** The address MusicBrainz links as [HARBOR_ARTIST]'s own site. */
const val BAND_SITE = "https://example.test/harbor-kettle-choir"

private const val BAND_DOCUMENT =
    """{"id":"$BAND_RECORD","name":"$CATALOG_NAME","type":"Group","annotation":"$CATALOG_BIO","relations":[
      {"type":"wikidata","url":{"resource":"https://www.wikidata.org/wiki/Q42"}},
      {"type":"official homepage","url":{"resource":"$BAND_SITE"}},
      {"type":"member of band","target-type":"artist","direction":"backward","attributes":["piano"],
       "artist":{"id":"mb-member","name":"$BAND_MEMBER"}}]}"""

private const val WIKIDATA_DOCUMENT =
    """{"entities":{"Q42":{"type":"item","id":"Q42",
      "claims":{"P18":[{"mainsnak":{"snaktype":"value","property":"P18",
        "datavalue":{"value":"Harbor Choir.jpg","type":"string"},"datatype":"commonsMedia"},
        "type":"statement","rank":"normal"}]},
      "sitelinks":{"enwiki":{"site":"enwiki","title":"Harbor Kettle Choir","badges":[]}}}}}"""

private const val WIKIPEDIA_SUMMARY =
    """{"title":"Harbor Kettle Choir","extract":"$WIKIPEDIA_BIO",
      "content_urls":{"desktop":{"page":"https://en.wikipedia.org/wiki/Harbor_Kettle_Choir"}}}"""

/** A search's answer: the one artist [name] with the record [id], of which MusicBrainz says [note]. */
private fun found(
    id: String,
    name: String,
    note: String,
) = CatalogAnswer.json("""{"artists":[{"id":"$id","name":"$name","disambiguation":"$note"}]}""")

private fun catalogAnswers(): List<Pair<String, CatalogAnswer>> =
    listOf(
        "/ws/2/artist/$BAND_RECORD" to CatalogAnswer.json(BAND_DOCUMENT),
        OTHER_SEARCH to found("mb-teaspoon", OTHER_MATCH, "the other band"),
        HARBOR_ARTIST to found(BAND_RECORD, CATALOG_NAME, MATCH_NOTE),
        "Special:EntityData/Q42" to CatalogAnswer.json(WIKIDATA_DOCUMENT),
        "/page/summary/Harbor_Kettle_Choir" to CatalogAnswer.json(WIKIPEDIA_SUMMARY),
        "Special:FilePath/Harbor_Choir.jpg" to CatalogAnswer(TestImages.jpeg(64), "image/jpeg"),
    )
