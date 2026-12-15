package fm.bae.app.fakecore

import fm.bae.app.BAND_RECORD
import fm.bae.app.BAND_SITE
import fm.bae.app.CATALOG_BIO
import fm.bae.app.CATALOG_NAME
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.MATCH_NOTE
import fm.bae.app.OTHER_MATCH
import fm.bae.app.OTHER_SEARCH
import fm.bae.app.WIKIPEDIA_BIO
import fm.bae.app.data.TestImages
import uniffi.bae_bridge_people.BridgeArtistSearchResult
import uniffi.bae_bridge_people.BridgeCatalogArtistMatch
import uniffi.bae_bridge_people.BridgeCatalogSays
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeEditLanguage
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_people.BridgeLinksMenu
import uniffi.bae_bridge_people.BridgeLinksMenuRow
import uniffi.bae_bridge_people.BridgeLinksRowState
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePerson
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgeMergedPage
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListCount
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePeopleListView
import uniffi.bae_bridge_people.BridgePersonBio
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonEditTextRequest
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSection
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonSections
import uniffi.bae_bridge_people.BridgePersonShownText
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonSourceMenus
import uniffi.bae_bridge_people.BridgePersonSourcePictures
import uniffi.bae_bridge_people.BridgePictureSection
import uniffi.bae_bridge_people.BridgePictureSectionState
import uniffi.bae_bridge_people.BridgeSourcePicture
import uniffi.bae_bridge_people.BridgeTextMenu
import uniffi.bae_bridge_people.BridgeTextMenuRow
import uniffi.bae_bridge_people.BridgeTextRowState
import uniffi.bae_bridge_people.BridgeWebLink
import uniffi.bae_bridge_people.NoHandle
import uniffi.bae_bridge_people.PeopleListCountSubscription
import uniffi.bae_bridge_people.PeopleListViewSubscription
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeExistingPerson
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import uniffi.bae_bridge_shared.BridgeLinkSite
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeOtherName

/** The head, editor text, and section windows that the bridge reads for one person. */
internal class PersonPageModel(
    var head: BridgePersonHead,
    val sections: MutableList<PersonSectionModel>,
    var text: BridgePersonShownText = BridgePersonShownText(null, null),
) {
    val pictures = mutableListOf<BridgePersonPicture>()
    val sectionReads = Delivery<BridgePersonSections>()
    val pictureReads = Delivery<BridgePersonPictures>()
}

internal class PersonSectionModel(
    var section: BridgePersonSection,
    var rows: BridgePeopleListRows,
)

/** A call or a keyed read the person screens made. */
internal sealed interface PersonCall {
    data class Edit(
        val id: String,
        val edit: BridgePersonEdit,
    ) : PersonCall

    data class Link(
        val id: String,
        val catalog: BridgeLookupCatalog,
        val record: String,
    ) : PersonCall

    data class CatalogSearch(
        val catalog: BridgeLookupCatalog,
        val name: String,
    ) : PersonCall

    data class SourceMenus(
        val id: String,
        val language: String?,
    ) : PersonCall

    data class KeepPicture(
        val id: String,
        val bytes: List<Byte>,
        val origin: String?,
    ) : PersonCall

    data class KeepSource(
        val id: String,
        val url: String,
    ) : PersonCall

    data class MainPicture(
        val id: String,
        val picture: String,
    ) : PersonCall

    data class RemovePicture(
        val id: String,
        val picture: String,
    ) : PersonCall

    data class MergePreview(
        val first: String,
        val second: String,
    ) : PersonCall

    data class Merge(
        val first: String,
        val second: String,
        val kept: BridgeKeptName,
    ) : PersonCall
}

internal class PersonPages(
    private val line: AnswerLine,
    private val people: Map<String, PersonPageModel>,
) {
    private val recorded = mutableListOf<PersonCall>()
    val calls: List<PersonCall> get() = synchronized(this) { recorded.toList() }
    private val heads = mutableListOf<FakeDetailRead<String, BridgePersonHead>>()
    val sectionReads = mutableListOf<BridgePeopleList.PersonSection>()
    val mergeQueries = mutableListOf<BridgePeopleList.PersonMerge>()
    var failNextPreview = false
    var offersSwedish = false
    private var nextPicture = 0
    private val sourceKeptReads = mutableMapOf<Pair<String, String>, Delivery<Boolean>>()

    fun trackHead(read: FakeDetailRead<String, BridgePersonHead>) {
        synchronized(this) { heads += read }
    }

    fun head(id: String): BridgePersonHead? = synchronized(this) { people[id]?.head }

    private fun person(id: String) = people.getValue(id)

    fun editText(request: BridgePersonEditTextRequest): BridgePersonEditText =
        synchronized(this) {
            val language = request.language ?: "en"
            val text = person(request.personId).text
            val languages =
                if (offersSwedish) {
                    listOf(BridgeEditLanguage("en", "English", language == "en"), BridgeEditLanguage("sv", "Svenska", language == "sv"))
                } else {
                    null
                }
            BridgePersonEditText(null, null, language, text.bio.takeIf { language == "en" }, text.links.orEmpty(), languages)
        }

    fun shownText(id: String) =
        synchronized(this) {
            FakePersonShownTextSubscription(line).also { it.pulls.deliver(person(id).text) }
        }

    fun sections(id: String) =
        synchronized(this) {
            val page = person(id)
            page.sectionReads.publish(BridgePersonSections(page.sections.map { it.section }))
            FakePersonSectionsSubscription(line).also { page.sectionReads.add(it.pulls::deliver) }
        }

    fun pictures(id: String) =
        synchronized(this) {
            val page = person(id)
            publishPictures(page)
            FakePersonPicturesSubscription(line).also { page.pictureReads.add(it.pulls::deliver) }
        }

    private fun publishPictures(page: PersonPageModel) {
        page.pictureReads.publish(BridgePersonPictures(page.pictures.toList(), page.pictures.size.toUInt()))
    }

    fun edit(
        id: String,
        edit: BridgePersonEdit,
    ) = synchronized(this) {
        recorded += PersonCall.Edit(id, edit)
        val page = person(id)
        val added = edit.addedNames.map { BridgeOtherName(it, it) }
        page.head = page.head.copy(alsoKnownAs = page.head.alsoKnownAs.orEmpty() + added)
        heads.forEach { it.reload() }
    }

    fun describe(
        id: String,
        names: List<String>,
        bio: String?,
        links: List<String>,
    ) = synchronized(this) {
        val page = person(id)
        page.head = page.head.copy(alsoKnownAs = names.map { BridgeOtherName(it, it) }.takeIf { it.isNotEmpty() })
        page.text = BridgePersonShownText(bio?.let { BridgePersonBio(it, BridgePersonSource.WIKIPEDIA) }, links.map(::webLink))
        heads.forEach { it.reload() }
    }

    fun link(
        id: String,
        catalog: BridgeLookupCatalog,
        record: String,
    ) = synchronized(this) {
        recorded += PersonCall.Link(id, catalog, record)
        seedLink(id)
    }

    fun seedLink(id: String) =
        synchronized(this) {
            val page = person(id)
            val catalog = BridgeLookupCatalog.MUSIC_BRAINZ
            page.head =
                page.head.copy(
                    linked = listOf(BridgeLinkedRecord(catalog, BAND_RECORD, "https://musicbrainz.org/artist/$BAND_RECORD")),
                    unlinked = page.head.unlinked - catalog,
                )
            page.text = BridgePersonShownText(BridgePersonBio(WIKIPEDIA_BIO, BridgePersonSource.WIKIPEDIA), listOf(webLink(WIKIPEDIA_URL)))
            heads.forEach { it.reload() }
        }

    fun catalogSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ) = synchronized(this) {
        recorded += PersonCall.CatalogSearch(catalog, name)
        check(catalog == BridgeLookupCatalog.MUSIC_BRAINZ)
        val match =
            when (name) {
                HARBOR_ARTIST -> catalogMatch(BAND_RECORD, CATALOG_NAME, MATCH_NOTE)
                OTHER_SEARCH -> catalogMatch("mb-teaspoon", OTHER_MATCH, "the other band")
                else -> null
            }
        FakeCatalogArtistSearchSubscription(line).also {
            it.pulls.deliver(BridgeCatalogSearchState.Searching)
            it.pulls.deliver(BridgeCatalogSearchState.Found(listOfNotNull(match), match?.recordId))
        }
    }

    fun sourceMenus(
        id: String,
        language: String?,
    ) = synchronized(this) {
        recorded += PersonCall.SourceMenus(id, language)
        val name =
            BridgeTextMenu(
                listOf(textRow(BridgePersonSource.MUSIC_BRAINZ, CATALOG_NAME), textRow(BridgePersonSource.WIKIPEDIA, null)),
                null,
            )
        val bio =
            BridgeTextMenu(
                listOf(textRow(BridgePersonSource.MUSIC_BRAINZ, CATALOG_BIO), textRow(BridgePersonSource.WIKIPEDIA, WIKIPEDIA_BIO)),
                null,
            )
        val links =
            BridgeLinksMenu(
                listOf(
                    BridgeLinksMenuRow(BridgePersonSource.MUSIC_BRAINZ, BridgeLinksRowState.Gives(listOf(BAND_SITE))),
                    BridgeLinksMenuRow(BridgePersonSource.WIKIPEDIA, BridgeLinksRowState.Gives(listOf(WIKIPEDIA_URL))),
                ),
                null,
            )
        FakePersonSourceMenusSubscription(line).also { it.pulls.deliver(BridgePersonSourceMenus(name, bio, links)) }
    }

    fun sourcePictures(id: String) =
        synchronized(this) {
            val sections =
                if (person(id).head.linked.isEmpty()) {
                    emptyList()
                } else {
                    val picture = BridgeSourcePicture(SOURCE_PICTURE, sourceKept(id, SOURCE_PICTURE))
                    listOf(BridgePictureSection(BridgeFetchedSource.COMMONS, BridgePictureSectionState.Pictures(listOf(picture), 1u)))
                }
            FakePersonSourcePicturesSubscription(line).also { it.pulls.deliver(BridgePersonSourcePictures(sections, null, null)) }
        }

    fun subscribeSourceKept(
        id: String,
        url: String,
    ): uniffi.bae_bridge_people.SourcePictureKeptSubscription =
        synchronized(this) {
            val reads = sourceKeptReads.getOrPut(id to url) { Delivery() }
            reads.publish(sourceKept(id, url))
            SourcePictureKeptSubscriptionFake(line).also { reads.add(it.pulls::deliver) }
        }

    private fun sourceKept(
        id: String,
        url: String,
    ) = person(id).pictures.any { it.originUrl == url }

    fun sourcePictureBytes(url: String): ByteArray {
        check(url == SOURCE_PICTURE)
        return TestImages.jpeg(64)
    }

    fun seedPictures(
        id: String,
        count: Int,
    ) = synchronized(this) {
        repeat(count) { addPicture(id, null) }
    }

    fun keepPicture(
        id: String,
        bytes: ByteArray,
        origin: String?,
    ) = synchronized(this) {
        recorded += PersonCall.KeepPicture(id, bytes.toList(), origin)
        addPicture(id, origin)
    }

    fun keepSource(
        id: String,
        url: String,
    ) = synchronized(this) {
        check(url == SOURCE_PICTURE)
        recorded += PersonCall.KeepSource(id, url)
        addPicture(id, url).also { sourceKeptReads[id to url]?.publish(true) }
    }

    private fun addPicture(
        id: String,
        origin: String?,
    ): String {
        val page = person(id)
        val pictureId = "person-picture-${++nextPicture}"
        val image = BridgeImageRef(pictureId, "1", BridgeLibraryImageType.PERSON_PICTURE)
        page.pictures += BridgePersonPicture(pictureId, image, page.pictures.isEmpty(), origin)
        publishPictures(page)
        return pictureId
    }

    fun mainPicture(
        id: String,
        picture: String,
    ) = synchronized(this) {
        recorded += PersonCall.MainPicture(id, picture)
        val page = person(id)
        page.pictures.replaceAll { it.copy(isMain = it.pictureId == picture) }
        publishPictures(page)
    }

    fun removePicture(
        id: String,
        picture: String,
    ) = synchronized(this) {
        recorded += PersonCall.RemovePicture(id, picture)
        val page = person(id)
        check(page.pictures.removeAll { it.pictureId == picture })
        publishPictures(page)
    }

    fun openView(request: BridgePeopleList): PeopleListViewSubscription =
        synchronized(this) {
            when (request) {
                is BridgePeopleList.PersonSection -> sectionReads += request
                is BridgePeopleList.PersonMerge -> mergeQueries += request
                else -> unfaked("subscribeListView of $request")
            }
            val pulls = PullChannel<BridgePeopleListView>(line)
            pulls.deliver(BridgePeopleListView(0uL, listValue(request).first))
            object : PeopleListViewSubscription(NoHandle) {
                override fun setVisible(
                    first: ULong,
                    last: ULong,
                ) {}

                override suspend fun next() = pulls.next()

                override suspend fun cancel() = pulls.cancel()

                override fun close() = pulls.cancel()
            }
        }

    fun openCount(request: BridgePeopleList): PeopleListCountSubscription =
        synchronized(this) {
            val pulls = PullChannel<BridgePeopleListCount>(line)
            pulls.deliver(listValue(request).second)
            object : PeopleListCountSubscription(NoHandle) {
                override suspend fun next() = pulls.next()

                override suspend fun cancel() = pulls.cancel()

                override fun close() = pulls.cancel()
            }
        }

    private fun listValue(request: BridgePeopleList): Pair<BridgePeopleListRows, BridgePeopleListCount> =
        when (request) {
            is BridgePeopleList.PersonSection -> {
                val model = person(request.personId).sections.single { it.section.kind == request.section }
                val rows =
                    when (val values = model.rows) {
                        is BridgePeopleListRows.Albums -> values.rows.size
                        is BridgePeopleListRows.PersonWorks -> values.rows.size
                        is BridgePeopleListRows.PersonMembers -> values.rows.size
                        else -> error("${values::class.simpleName} is no person section")
                    }
                model.rows to BridgePeopleListCount(rows.toULong(), model.section.count)
            }

            is BridgePeopleList.PersonMerge -> {
                val matches =
                    people.values.filter {
                        request.text.isNotBlank() && it.head.personId != request.personId &&
                            it.head.name.contains(request.text, ignoreCase = true)
                    }
                val rows =
                    matches.map { model ->
                        val head = model.head
                        BridgeMergeCandidate(
                            BridgeArtistSearchResult(
                                BridgeExistingPerson(head.personId, head.name, null, null, null),
                                head.picture,
                                null,
                                null,
                            ),
                            model.sections.map { it.section.kind },
                        )
                    }
                BridgePeopleListRows.PersonMerge(rows) to BridgePeopleListCount(rows.size.toULong(), rows.size.toULong())
            }

            else -> {
                unfaked("the people list $request")
            }
        }

    fun mergePreview(
        first: String,
        second: String,
    ) = synchronized(this) {
        recorded += PersonCall.MergePreview(first, second)
        FakeMergePreviewSubscription(line).also {
            if (failNextPreview) {
                failNextPreview = false
                it.pulls.fail(BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "database is busy"))
            } else {
                val one = mergePerson(first)
                val two = mergePerson(second)
                val count = one.sections.single().count + two.sections.single().count
                it.pulls.deliver(
                    BridgeMergePreview(one, two, BridgeMergedPage(null, listOf(BridgeMergeSection(BridgePersonSectionKind.Albums, count)))),
                )
            }
        }
    }

    private fun mergePerson(id: String): BridgeMergePerson {
        val page = person(id)
        return BridgeMergePerson(page.head, page.sections.map { BridgeMergeSection(it.section.kind, it.section.count) })
    }

    fun merge(
        first: String,
        second: String,
        kept: BridgeKeptName,
    ) = synchronized(this) {
        recorded += PersonCall.Merge(first, second, kept)
        val survivor = person(first)
        val other = person(second)
        val target = survivor.sections.single()
        val added = other.sections.single()
        val albums = (target.rows as BridgePeopleListRows.Albums).rows + (added.rows as BridgePeopleListRows.Albums).rows
        target.rows = BridgePeopleListRows.Albums(albums.sortedBy { it.album.title })
        target.section = target.section.copy(count = albums.size.toULong())
        if (kept == BridgeKeptName.OTHER) survivor.head = survivor.head.copy(name = other.head.name)
        survivor.sectionReads.publish(BridgePersonSections(survivor.sections.map { it.section }))
        heads.forEach { it.reload() }
    }

    companion object {
        const val SOURCE_PICTURE = "https://example.test/harbor-choir.jpg"
        private const val WIKIPEDIA_URL = "https://en.wikipedia.org/wiki/Harbor_Kettle_Choir"
    }
}

private class SourcePictureKeptSubscriptionFake(
    line: AnswerLine,
) : uniffi.bae_bridge_people.SourcePictureKeptSubscription(NoHandle) {
    val pulls = PullChannel<Boolean>(line)

    override suspend fun next() = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

private fun textRow(
    source: BridgePersonSource,
    value: String?,
) = BridgeTextMenuRow(source, value?.let { BridgeTextRowState.Gives(it) } ?: BridgeTextRowState.Nothing)

private fun catalogMatch(
    id: String,
    name: String,
    note: String,
) = BridgeCatalogArtistMatch(id, name, BridgeCatalogSays.MusicBrainz(note, null, null, null, null))

private fun webLink(url: String): BridgeWebLink {
    val wikipedia = url.startsWith("https://en.wikipedia.org/")
    return BridgeWebLink(url, if (wikipedia) BridgeLinkSite.WIKIPEDIA else BridgeLinkSite.WEBSITE, opensAtOnce = wikipedia)
}
