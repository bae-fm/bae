package fm.bae.app.fakecore

import android.net.Uri
import fm.bae.app.BAND_RECORD
import fm.bae.app.BAND_SITE
import fm.bae.app.CATALOG_BIO
import fm.bae.app.CATALOG_NAME
import fm.bae.app.DISCOGS_BIO
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.MATCH_NOTE
import fm.bae.app.OTHER_MATCH
import fm.bae.app.OTHER_SEARCH
import fm.bae.app.WIKIPEDIA_BIO
import uniffi.bae_bridge_people.BridgeArtistSearchResult
import uniffi.bae_bridge_people.BridgeCatalogArtistMatch
import uniffi.bae_bridge_people.BridgeCatalogSays
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeEditLanguage
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_people.BridgeLinkedSourceMenus
import uniffi.bae_bridge_people.BridgeLinksMenu
import uniffi.bae_bridge_people.BridgeLinksMenuRow
import uniffi.bae_bridge_people.BridgeLinksRowState
import uniffi.bae_bridge_people.BridgeMembershipDiscogsPages
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePerson
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgeMergedPage
import uniffi.bae_bridge_people.BridgeNameChange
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
import uniffi.bae_bridge_people.SourcePictureKeptSubscription
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeExistingPerson
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import uniffi.bae_bridge_shared.BridgeLinkSite
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeOtherName
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicReference

/** The head, editor text, and section windows that the bridge reads for one person. */
internal class PersonPageModel(
    var head: BridgePersonHead,
    val sections: MutableList<PersonSectionModel>,
) {
    var nameSource: BridgePersonSource? = null

    /** The page of the Discogs record core gives with the editor's text and menus; none while they name none. */
    var discogsRecordPage: Uri? = null

    /** Whether the person links a record; a seeded Discogs record counts, which the head doesn't list. */
    val linksARecord: Boolean get() = head.linked.isNotEmpty() || discogsRecordPage != null
    val texts = mutableMapOf<String, PersonText>()
    val shownTextReads = mutableMapOf<String, Delivery<BridgePersonShownText>>()
    val sourcePictureReads = Delivery<BridgePersonSourcePictures>()

    /** The page of the Discogs section's notice; none while the person has no such section. */
    var discogsSectionPage: Uri? = null
    val pictures = mutableListOf<BridgePersonPicture>()
    val sectionReads = Delivery<BridgePersonSections>()
    val sectionLists = mutableMapOf<BridgePersonSectionKind, PersonSectionReads>()
    val pictureReads = Delivery<BridgePersonPictures>()

    val pictureOrigins: Iterable<String> get() = pictures.asSequence().mapNotNull(BridgePersonPicture::originUrl).asIterable()
}

internal data class PersonText(
    val shown: BridgePersonShownText = BridgePersonShownText(null, null, null),
    val linksSource: BridgePersonSource? = null,
)

internal class PersonSectionModel(
    val section: BridgePersonSection,
    val rows: BridgePeopleListRows,
)

/** The open list reads of a section, including while it has no rows. */
internal class PersonSectionReads {
    val views = Delivery<BridgePeopleListView>()
    val counts = Delivery<BridgePeopleListCount>()

    fun publish(
        kind: BridgePersonSectionKind,
        model: PersonSectionModel?,
    ) {
        val rows =
            model?.rows ?: when (kind) {
                BridgePersonSectionKind.Albums, is BridgePersonSectionKind.Role -> {
                    BridgePeopleListRows.Albums(emptyList(), 0uL)
                }

                BridgePersonSectionKind.Works -> {
                    BridgePeopleListRows.PersonWorks(emptyList(), 0uL)
                }

                BridgePersonSectionKind.Members, BridgePersonSectionKind.MemberOf -> {
                    BridgePeopleListRows.PersonMembers(emptyList(), 0uL, BridgeMembershipDiscogsPages(null, null))
                }
            }
        val size =
            when (rows) {
                is BridgePeopleListRows.Albums -> rows.rows.size
                is BridgePeopleListRows.PersonWorks -> rows.rows.size
                is BridgePeopleListRows.PersonMembers -> rows.rows.size
                else -> unfaked("subscribeListView or subscribeListCount of $kind")
            }
        views.publish(BridgePeopleListView(0uL, rows, 0L))
        counts.publish(BridgePeopleListCount(size.toULong(), model?.section?.count ?: 0uL))
    }
}

internal class PersonPages(
    private val line: AnswerLine,
    people: Map<String, PersonPageModel>,
) {
    private val people = people.toMutableMap()
    private val mergedInto = mutableMapOf<String, String>()
    private val publishedHeads = AtomicReference(headSnapshot())

    data class ListWindow(
        val list: BridgePeopleList,
        val first: ULong,
        val last: ULong,
    )

    private val openedWindows = mutableListOf<ListWindow>()
    private val reportedWindows = ConcurrentLinkedQueue<ListWindow>()
    val listViews: List<ListWindow> get() = synchronized(this) { openedWindows.toList() }
    val visibleWindows: List<ListWindow> get() = reportedWindows.toList()
    val sectionReads: List<BridgePeopleList.PersonSection> get() = listViews.mapNotNull { it.list as? BridgePeopleList.PersonSection }
    val mergeQueries: List<BridgePeopleList.PersonMerge> get() = listViews.mapNotNull { it.list as? BridgePeopleList.PersonMerge }

    private val recorded = mutableListOf<PersonCall>()
    val calls: List<PersonCall> get() = synchronized(this) { recorded.toList() }
    private val heads = mutableListOf<FakeDetailRead<String, BridgePersonHead>>()
    private val editTexts = mutableListOf<FakeDetailRead<BridgePersonEditTextRequest, BridgePersonEditText>>()

    private data class CatalogRead(
        val name: String,
        val subscription: FakeCatalogArtistSearchSubscription,
    )

    private var catalogRead: CatalogRead? = null
    var failNextPreview = false
    var offersSwedish = false

    /** The Discogs search page a catalog's search answers with; none while it names none. */
    var catalogSearchPage: Uri? = null
    private var nextPicture = 0
    private val sourceKeptReads = mutableMapOf<Pair<String, String>, Delivery<Boolean>>()

    /** Gives [id]'s page the sections [sections], before the app opens it. */
    fun setSections(
        id: String,
        sections: List<PersonSectionModel>,
    ) = synchronized(this) {
        person(id).sections.clear()
        person(id).sections += sections
    }

    /**
     * The window of the section [kind] of [id]'s page answers [rows], the kept row [movedBy] rows further down. A section
     * answered before the page opens it answers no count until [answerSectionCount] gives one.
     */
    fun answerSectionRows(
        id: String,
        kind: BridgePersonSectionKind,
        rows: BridgePeopleListRows,
        movedBy: Long,
    ) = synchronized(this) {
        person(id)
            .sectionLists
            .getOrPut(kind) { PersonSectionReads() }
            .views
            .publish(BridgePeopleListView(0uL, rows, movedBy))
    }

    /** The open read of [id]'s sections answers [sections]. */
    fun answerSections(
        id: String,
        sections: List<BridgePersonSection>,
    ) = synchronized(this) {
        person(id).sectionReads.publish(BridgePersonSections(sections))
    }

    /** The open count of the section [kind] of [id]'s page answers [rows] rows of [items] items. */
    fun answerSectionCount(
        id: String,
        kind: BridgePersonSectionKind,
        rows: Int,
        items: Int,
    ) = synchronized(this) {
        person(id)
            .sectionLists
            .getValue(kind)
            .counts
            .publish(BridgePeopleListCount(rows.toULong(), items.toULong()))
    }

    fun openHead() =
        synchronized(this) {
            val published = publishedHeads
            FakeDetailRead<String, BridgePersonHead>(line) { id -> published.get()[id] }.also { heads += it }
        }

    private fun headSnapshot(): Map<String, BridgePersonHead> {
        val current = people.mapValues { it.value.head }
        return current + mergedInto.mapValues { current.getValue(it.value) }
    }

    private fun publishHeads() {
        publishedHeads.set(headSnapshot())
        reload(heads)
    }

    /** Take the person [id] from the library, as a change on another device does: the open head reads answer none. */
    fun remove(id: String) =
        synchronized(this) {
            people.remove(id)
            publishHeads()
        }

    fun openEditText() =
        synchronized(this) {
            FakeDetailRead(line, ::editText).also { editTexts += it }
        }

    private fun shownId(id: String) = mergedInto[id] ?: id

    private fun person(id: String) = people.getValue(shownId(id))

    private fun personForWrite(id: String) = people[id] ?: changedMeanwhile("person $id no longer has a page of their own")

    private fun changedMeanwhile(detail: String): Nothing = throw BridgeException.Diagnostic(BridgeErrorCategory.ChangedMeanwhile, detail)

    private fun editText(request: BridgePersonEditTextRequest): BridgePersonEditText? =
        synchronized(this) {
            val page = people[shownId(request.personId)] ?: return@synchronized null
            val language = if (offersSwedish && request.language == "sv") "sv" else "en"
            val text = page.texts[language]
            val languages =
                if (offersSwedish) {
                    listOf(BridgeEditLanguage("en", "English", language == "en"), BridgeEditLanguage("sv", "Svenska", language == "sv"))
                } else {
                    null
                }
            BridgePersonEditText(
                page.nameSource,
                text?.linksSource,
                language,
                text?.shown?.bio,
                text?.shown?.links.orEmpty(),
                languages,
                page.discogsRecordPage,
            )
        }

    fun shownText(
        id: String,
        deviceLanguage: String,
    ) = synchronized(this) {
        val page = person(id)
        val language = if (offersSwedish && deviceLanguage.substringBefore('-') == "sv") "sv" else "en"
        val read = page.shownTextReads.getOrPut(language) { Delivery() }
        read.publish(page.texts[language]?.shown ?: BridgePersonShownText(null, null, null))
        FakePersonShownTextSubscription(line).also { read.add(it.pulls::deliver) }
    }

    private fun publishText(page: PersonPageModel) {
        reload(editTexts)
        page.shownTextReads.forEach { (language, read) ->
            read.publish(page.texts[language]?.shown ?: BridgePersonShownText(null, null, null))
        }
    }

    private fun reload(reads: MutableList<out FakeDetailRead<*, *>>) {
        reads.removeAll { it.cancelled }
        reads.forEach { it.reload() }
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
        val page = personForWrite(id)
        val name = edit.name?.name ?: page.head.name
        val names =
            page.head.alsoKnownAs.orEmpty().mapNotNull { other ->
                when (val change = edit.nameChanges[other.key]) {
                    is BridgeNameChange.Rename -> otherName(change.name)
                    BridgeNameChange.Remove -> null
                    null -> other
                }
            } + edit.addedNames.map(::otherName)
        val otherNames = keepOtherNames(name, names)
        val texts =
            edit.texts.associate { change ->
                val previous = page.texts[change.language] ?: PersonText()
                val bio = change.bio
                val links = change.links
                val shown =
                    previous.shown.copy(
                        bio =
                            if (bio == null) {
                                previous.shown.bio
                            } else {
                                bio.text.takeIf { it.isNotBlank() }?.let {
                                    val source = bio.picked ?: unfaked("editPerson with a bio without a source")
                                    BridgePersonBio(it, source)
                                }
                            },
                        links =
                            if (links == null) {
                                previous.shown.links
                            } else {
                                links.urls
                                    .filter { it.isNotBlank() }
                                    .map(::webLink)
                                    .ifEmpty { null }
                            },
                    )
                change.language to PersonText(shown, if (links == null) previous.linksSource else links.source)
            }
        edit.name?.let { page.nameSource = it.source }
        page.head = page.head.copy(name = name, alsoKnownAs = otherNames)
        page.texts += texts
        publishHeads()
        publishText(page)
    }

    fun describe(
        id: String,
        names: List<String>,
        bio: String?,
        links: List<String>,
        source: BridgePersonSource = BridgePersonSource.WIKIPEDIA,
        discogsPage: Uri? = null,
    ) = synchronized(this) {
        val page = person(id)
        page.head = page.head.copy(alsoKnownAs = names.map(::otherName).ifEmpty { null })
        page.texts["en"] =
            PersonText(
                BridgePersonShownText(
                    bio?.let { BridgePersonBio(it, source) },
                    links.map(::webLink).ifEmpty { null },
                    discogsPage = discogsPage,
                ),
            )
        publishHeads()
        publishText(page)
    }

    fun link(
        id: String,
        catalog: BridgeLookupCatalog,
        record: String,
    ) = synchronized(this) {
        recorded += PersonCall.Link(id, catalog, record)
        if (catalog != BridgeLookupCatalog.MUSIC_BRAINZ || record !in setOf(BAND_RECORD, OTHER_RECORD)) {
            unfaked("linkPersonCatalogRecord of $catalog record $record")
        }
        linkMusicBrainz(id, record)
    }

    fun seedLink(id: String) = synchronized(this) { linkMusicBrainz(id, BAND_RECORD) }

    /**
     * Gives the person's editor the page of their Discogs record: their name came from Discogs when [nameFromDiscogs],
     * and their bio's menu offers Discogs' bio.
     */
    fun seedDiscogsRecord(
        id: String,
        page: Uri,
        nameFromDiscogs: Boolean,
    ) = synchronized(this) {
        val person = personForWrite(id)
        person.discogsRecordPage = page
        if (nameFromDiscogs) person.nameSource = BridgePersonSource.DISCOGS
    }

    private fun linkMusicBrainz(
        id: String,
        record: String,
    ) {
        val page = personForWrite(id)
        val catalog = BridgeLookupCatalog.MUSIC_BRAINZ
        page.head =
            page.head.copy(
                linked = listOf(BridgeLinkedRecord(catalog, record, "https://musicbrainz.org/artist/$record")),
                unlinked = page.head.unlinked - catalog,
            )
        if (record == BAND_RECORD) {
            page.texts["en"] =
                PersonText(
                    BridgePersonShownText(
                        BridgePersonBio(WIKIPEDIA_BIO, BridgePersonSource.WIKIPEDIA),
                        listOf(webLink(WIKIPEDIA_URL)),
                        discogsPage = null,
                    ),
                    BridgePersonSource.WIKIPEDIA,
                )
        }
        publishHeads()
        publishText(page)
        publishSourcePictures(page)
    }

    fun catalogSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ) = synchronized(this) {
        recorded += PersonCall.CatalogSearch(catalog, name)
        if (catalog != BridgeLookupCatalog.MUSIC_BRAINZ) unfaked("subscribeCatalogArtistSearch of $catalog")
        check(catalogRead?.subscription?.pulls?.cancelled != false) { "a catalog search is still pending" }
        FakeCatalogArtistSearchSubscription(line).also {
            catalogRead = CatalogRead(name, it)
            it.pulls.deliver(BridgeCatalogSearchState.Searching(false))
        }
    }

    fun finishCatalogSearch(name: String) =
        synchronized(this) {
            val read = checkNotNull(catalogRead?.takeIf { it.name == name }) { "the app did not subscribe to the catalog search for $name" }
            catalogRead = null
            val match =
                when (name) {
                    HARBOR_ARTIST -> catalogMatch(BAND_RECORD, CATALOG_NAME, MATCH_NOTE)
                    OTHER_SEARCH -> catalogMatch(OTHER_RECORD, OTHER_MATCH, "the other band")
                    else -> null
                }
            read.subscription.pulls.deliver(BridgeCatalogSearchState.Found(listOfNotNull(match), match?.recordId, catalogSearchPage))
        }

    fun sourceMenus(
        id: String,
        language: String?,
    ) = synchronized(this) {
        recorded += PersonCall.SourceMenus(id, language)
        if (!person(id).linksARecord) return@synchronized sourceMenusRead(BridgePersonSourceMenus.NoLinkedRecord)
        val name =
            BridgeTextMenu(
                listOf(textRow(BridgePersonSource.MUSIC_BRAINZ, CATALOG_NAME), textRow(BridgePersonSource.WIKIPEDIA, null)),
                null,
                musicbrainzBusy = false,
                discogsPage = null,
            )
        val discogsPage = person(id).discogsRecordPage
        val discogsRow = discogsPage?.let { textRow(BridgePersonSource.DISCOGS, DISCOGS_BIO) }
        val bio =
            BridgeTextMenu(
                listOfNotNull(
                    textRow(BridgePersonSource.MUSIC_BRAINZ, CATALOG_BIO),
                    discogsRow,
                    textRow(BridgePersonSource.WIKIPEDIA, WIKIPEDIA_BIO),
                ),
                null,
                musicbrainzBusy = false,
                discogsPage = discogsPage,
            )
        val links =
            BridgeLinksMenu(
                listOf(
                    BridgeLinksMenuRow(BridgePersonSource.MUSIC_BRAINZ, BridgeLinksRowState.Gives(listOf(BAND_SITE))),
                    BridgeLinksMenuRow(BridgePersonSource.WIKIPEDIA, BridgeLinksRowState.Gives(listOf(WIKIPEDIA_URL))),
                ),
                null,
                musicbrainzBusy = false,
                discogsPage = null,
            )
        sourceMenusRead(BridgePersonSourceMenus.Linked(BridgeLinkedSourceMenus(name, bio, links)))
    }

    private fun sourceMenusRead(menus: BridgePersonSourceMenus) = FakePersonSourceMenusSubscription(line).also { it.pulls.deliver(menus) }

    fun sourcePictures(id: String) =
        synchronized(this) {
            recorded += PersonCall.SourcePictures(id)
            val page = person(id)
            publishSourcePictures(page)
            FakePersonSourcePicturesSubscription(line).also { page.sourcePictureReads.add(it.pulls::deliver) }
        }

    private fun publishSourcePictures(
        page: PersonPageModel,
        keptUrls: Iterable<String> = page.pictureOrigins,
    ) {
        val commons =
            if (page.head.linked.none { it.recordId == BAND_RECORD }) {
                null
            } else {
                sourceSection(BridgeFetchedSource.COMMONS, SOURCE_PICTURE, keptUrls, discogsPage = null)
            }
        val discogs =
            page.discogsSectionPage?.let { sourceSection(BridgeFetchedSource.DISCOGS, DISCOGS_SOURCE_PICTURE, keptUrls, it) }
        page.sourcePictureReads.publish(BridgePersonSourcePictures(listOfNotNull(commons, discogs), null, null))
    }

    private fun sourceSection(
        source: BridgeFetchedSource,
        address: String,
        keptUrls: Iterable<String>,
        discogsPage: Uri?,
    ): BridgePictureSection {
        val picture = BridgeSourcePicture(address, address in keptUrls)
        return BridgePictureSection(source, BridgePictureSectionState.Pictures(listOf(picture), 1u, discogsPage))
    }

    /** Gives the person a Discogs section, and a picture kept from Discogs, whose notices open [discogsPage]. */
    fun showDiscogsPictures(
        id: String,
        discogsPage: Uri,
    ) = synchronized(this) {
        val page = personForWrite(id)
        page.discogsSectionPage = discogsPage
        addPicture(id, DISCOGS_SOURCE_PICTURE)
        page.pictures[page.pictures.lastIndex] = page.pictures.last().copy(discogsPage = discogsPage)
        picturesChanged(id, page)
    }

    fun subscribeSourceKept(
        id: String,
        url: String,
    ): SourcePictureKeptSubscription =
        synchronized(this) {
            recorded += PersonCall.SourcePictureKept(id, url)
            val reads = sourceKeptReads.getOrPut(shownId(id) to url) { Delivery() }
            reads.publish(sourceKept(id, url))
            FakeSourcePictureKeptSubscription(line).also { reads.add(it.pulls::deliver) }
        }

    private fun sourceKept(
        id: String,
        url: String,
    ) = url in person(id).pictureOrigins

    fun sourcePictureBytes(url: String): ByteArray =
        synchronized(this) {
            recorded += PersonCall.SourcePictureBytes(url)
            check(url == SOURCE_PICTURE || url == DISCOGS_SOURCE_PICTURE) { "sourcePictureBytes has no picture for $url" }
            personPictureJpeg
        }

    fun seedTwoPictures(id: String) {
        synchronized(this) {
            repeat(2) { addPicture(id, null) }
        }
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
        addPicture(id, url)
    }

    private fun addPicture(
        id: String,
        origin: String?,
    ): String {
        val page = personForWrite(id)
        val pictureId = "person-picture-${++nextPicture}"
        val image = BridgeImageRef(pictureId, pictureId, BridgeLibraryImageType.PERSON_PICTURE)
        page.pictures += BridgePersonPicture(pictureId, image, page.pictures.isEmpty(), origin, discogsPage = null)
        picturesChanged(id, page)
        origin?.let { sourceKeptReads[id to it]?.publish(true) }
        return pictureId
    }

    fun mainPicture(
        id: String,
        picture: String,
    ) = synchronized(this) {
        recorded += PersonCall.MainPicture(id, picture)
        val page = personForWrite(id)
        if (page.pictures.none { it.pictureId == picture }) changedMeanwhile("person $id no longer keeps picture $picture")
        page.pictures.replaceAll { it.copy(isMain = it.pictureId == picture) }
        picturesChanged(id, page)
    }

    fun removePicture(
        id: String,
        picture: String,
    ) = synchronized(this) {
        recorded += PersonCall.RemovePicture(id, picture)
        val page = personForWrite(id)
        val at = page.pictures.indexOfFirst { it.pictureId == picture }
        if (at < 0) changedMeanwhile("person $id no longer keeps picture $picture")
        val removed = page.pictures.removeAt(at)
        if (removed.isMain && page.pictures.isNotEmpty()) {
            page.pictures[0] = page.pictures.first().copy(isMain = true)
        }
        removed.originUrl?.let { sourceKeptReads[id to it]?.publish(sourceKept(id, it)) }
        picturesChanged(id, page)
    }

    private fun picturesChanged(
        id: String,
        page: PersonPageModel,
    ) {
        val main = page.pictures.firstOrNull { it.isMain }?.image
        page.head = page.head.copy(picture = main?.let { BridgeImageRef(id, it.version, BridgeLibraryImageType.ARTIST) })
        publishHeads()
        publishPictures(page)
        publishSourcePictures(page)
    }

    fun openView(
        request: BridgePeopleList,
        rows: BridgeRowsOnScreen,
    ): PeopleListViewSubscription =
        synchronized(this) {
            openedWindows += ListWindow(request, rows.first, rows.last)
            val pulls = PullChannel<BridgePeopleListView>(line)
            when (request) {
                is BridgePeopleList.PersonSection -> {
                    sectionList(request).views.add(pulls::deliver)
                }

                is BridgePeopleList.PersonMerge -> {
                    pulls.deliver(BridgePeopleListView(0uL, BridgePeopleListRows.PersonMerge(mergeCandidates(request)), 0L))
                }

                else -> {
                    unfaked("subscribeListView of $request")
                }
            }
            val windows = reportedWindows
            object : PeopleListViewSubscription(NoHandle) {
                override fun setVisible(rows: BridgeRowsOnScreen) {
                    windows += ListWindow(request, rows.first, rows.last)
                }

                override suspend fun next() = pulls.next()

                override suspend fun cancel() = pulls.cancel()

                override fun close() = pulls.cancel()
            }
        }

    fun openCount(request: BridgePeopleList): PeopleListCountSubscription =
        synchronized(this) {
            val pulls = PullChannel<BridgePeopleListCount>(line)
            when (request) {
                is BridgePeopleList.PersonSection -> {
                    sectionList(request).counts.add(pulls::deliver)
                }

                is BridgePeopleList.PersonMerge -> {
                    val size = mergeCandidates(request).size.toULong()
                    pulls.deliver(BridgePeopleListCount(size, size))
                }

                else -> {
                    unfaked("subscribeListCount of $request")
                }
            }
            object : PeopleListCountSubscription(NoHandle) {
                override suspend fun next() = pulls.next()

                override suspend fun cancel() = pulls.cancel()

                override fun close() = pulls.cancel()
            }
        }

    private fun sectionList(request: BridgePeopleList.PersonSection): PersonSectionReads {
        val page = person(request.personId)
        return page.sectionLists.getOrPut(request.section) {
            PersonSectionReads().also { read -> read.publish(request.section, page.section(request.section)) }
        }
    }

    private fun PersonPageModel.section(kind: BridgePersonSectionKind) = sections.firstOrNull { it.section.kind == kind }

    private fun mergeCandidates(request: BridgePeopleList.PersonMerge): List<BridgeMergeCandidate> =
        people.values
            .filter {
                request.text.isNotBlank() && it.head.personId != request.personId &&
                    it.head.name.contains(request.text, ignoreCase = true)
            }.map { model ->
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
                val pair = mergePair(first, second)
                it.pulls.deliver(pair?.preview())
            }
        }
    }

    private fun mergePair(
        first: String,
        second: String,
    ): PersonMerge? {
        if (first == second) return null
        val one = people[first] ?: return null
        val two = people[second] ?: return null
        return PersonMerge(one, two)
    }

    fun merge(
        first: String,
        second: String,
        kept: BridgeKeptName,
    ) = synchronized(this) {
        recorded += PersonCall.Merge(first, second, kept)
        check(first != second) { "mergePeople needs two people, got $first twice" }
        val merge = PersonMerge(personForWrite(first), personForWrite(second))
        val survivor = merge.survivor
        val other = merge.absorbed
        val survivorId = survivor.head.personId
        val otherId = other.head.personId
        val named = if (kept == BridgeKeptName.OTHER) merge.second else merge.first
        val sections = merge.sections("mergePeople")
        val main = merge.picture()
        val linked = (survivor.head.linked + other.head.linked).distinctBy { it.catalog }
        val names =
            survivor.head.alsoKnownAs.orEmpty() + other.head.alsoKnownAs.orEmpty() + otherName(other.head.name)

        survivor.nameSource = named.nameSource
        survivor.head =
            survivor.head.copy(
                name = named.head.name,
                picture = main?.copy(id = survivorId),
                alsoKnownAs = keepOtherNames(named.head.name, names),
                linked = linked,
                unlinked = survivor.head.unlinked.filterNot { catalog -> linked.any { it.catalog == catalog } },
            )
        survivor.pictures += other.pictures.map { it.copy(isMain = it.isMain && main == other.head.picture) }
        other.texts.forEach { (language, text) ->
            val current = survivor.texts[language]
            survivor.texts[language] =
                if (current == null) {
                    text
                } else {
                    PersonText(
                        BridgePersonShownText(
                            current.shown.bio ?: text.shown.bio,
                            current.shown.links ?: text.shown.links,
                            current.shown.discogsPage ?: text.shown.discogsPage,
                        ),
                        if (current.shown.links == null) text.linksSource else current.linksSource,
                    )
                }
        }
        survivor.sections.clear()
        survivor.sections += sections

        people.remove(otherId)
        mergedInto.replaceAll { _, shown -> if (shown == otherId) survivorId else shown }
        mergedInto[otherId] = survivorId
        publishHeads()

        other.shownTextReads.keys.forEach { survivor.shownTextReads.getOrPut(it) { Delivery() } }
        publishText(survivor)
        other.shownTextReads.forEach { (language, read) -> survivor.shownTextReads.getValue(language).takeReadersFrom(read) }

        publishPictures(survivor)
        survivor.pictureReads.takeReadersFrom(other.pictureReads)
        val keptUrls = survivor.pictureOrigins.toSet()
        publishSourcePictures(survivor, keptUrls)
        survivor.sourcePictureReads.takeReadersFrom(other.sourcePictureReads)
        val watchedUrls =
            sourceKeptReads.keys.mapNotNullTo(mutableSetOf()) { (id, url) ->
                url.takeIf { id == survivorId || id == otherId }
            }
        watchedUrls.forEach { url ->
            val from = sourceKeptReads.remove(otherId to url)
            val into = sourceKeptReads.getOrPut(survivorId to url) { Delivery() }
            into.publish(url in keptUrls)
            from?.let(into::takeReadersFrom)
        }

        survivor.sectionReads.publish(BridgePersonSections(survivor.sections.map { it.section }))
        survivor.sectionReads.takeReadersFrom(other.sectionReads)
        other.sectionLists.keys.forEach { survivor.sectionLists.getOrPut(it) { PersonSectionReads() } }
        survivor.sectionLists.forEach { (kind, read) ->
            read.publish(kind, survivor.section(kind))
            other.sectionLists[kind]?.let {
                read.views.takeReadersFrom(it.views)
                read.counts.takeReadersFrom(it.counts)
            }
        }
    }

    private class PersonMerge(
        val first: PersonPageModel,
        val second: PersonPageModel,
    ) {
        val survivor = if (first.head.personId < second.head.personId) first else second
        val absorbed = if (survivor === first) second else first

        fun picture() = survivor.head.picture ?: absorbed.head.picture

        fun preview() =
            BridgeMergePreview(
                first.mergePerson(),
                second.mergePerson(),
                BridgeMergedPage(picture(), sections("subscribeMergePreview").map { it.mergeSection() }),
            )

        fun sections(method: String): List<PersonSectionModel> =
            (survivor.sections + absorbed.sections)
                .groupBy { it.section.kind }
                .mapNotNull { (kind, group) ->
                    when (kind) {
                        BridgePersonSectionKind.Albums, is BridgePersonSectionKind.Role -> {
                            val albums =
                                group
                                    .flatMap {
                                        (it.rows as? BridgePeopleListRows.Albums)?.rows ?: unfaked("$method for $kind")
                                    }.distinctBy { it.album.id }
                                    .sortedBy { it.album.title }
                            PeopleLibrary.albumSection(kind, albums)
                        }

                        BridgePersonSectionKind.Works -> {
                            val works =
                                group
                                    .flatMap {
                                        (it.rows as? BridgePeopleListRows.PersonWorks)?.rows ?: unfaked("$method for $kind")
                                    }.distinctBy { it.work.workId to it.pageWorkId }
                                    .mapIndexed { index, work -> work.copy(id = index.toLong()) }
                            // The people a test merges have at most five works, so the page shows each row.
                            PeopleLibrary.workSection(works, shown = works.size)
                        }

                        BridgePersonSectionKind.Members, BridgePersonSectionKind.MemberOf -> {
                            val members =
                                group
                                    .flatMap {
                                        (it.rows as? BridgePeopleListRows.PersonMembers)?.rows ?: unfaked("$method for $kind")
                                    }.filter { it.personId != first.head.personId && it.personId != second.head.personId }
                                    .groupBy { it.personId }
                                    .values
                                    .map { rows -> rows.first().copy(instruments = rows.flatMap { it.instruments }.distinct()) }
                                    .sortedBy { it.name }
                            val count = members.size.toULong()
                            if (members.isEmpty()) {
                                null
                            } else {
                                PersonSectionModel(
                                    BridgePersonSection(kind, count, count, 5uL, false),
                                    BridgePeopleListRows.PersonMembers(members, count, BridgeMembershipDiscogsPages(null, null)),
                                )
                            }
                        }
                    }
                }.sortedBy { sectionRank(it.section.kind) }
    }

    companion object {
        private const val OTHER_RECORD = "mb-teaspoon"
        const val SOURCE_PICTURE = "https://example.test/harbor-choir.jpg"
        const val DISCOGS_SOURCE_PICTURE = "https://example.test/harbor-choir-discogs.jpg"
        private const val WIKIPEDIA_URL = "https://en.wikipedia.org/wiki/Harbor_Kettle_Choir"
    }
}

private fun otherName(name: String) = BridgeOtherName(name.lowercase(), name)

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

private fun PersonPageModel.mergePerson() = BridgeMergePerson(head, sections.map { it.mergeSection() })

private fun PersonSectionModel.mergeSection() = BridgeMergeSection(section.kind, section.count)

private fun sectionRank(kind: BridgePersonSectionKind): Int =
    when (kind) {
        BridgePersonSectionKind.Albums -> 0
        BridgePersonSectionKind.Works -> 1
        BridgePersonSectionKind.Members -> 2
        BridgePersonSectionKind.MemberOf -> 3
        is BridgePersonSectionKind.Role -> 4
    }

private fun keepOtherNames(
    name: String,
    names: List<BridgeOtherName>,
): List<BridgeOtherName>? {
    val ownKey = otherName(name).key
    return names.filterNot { it.key == ownKey }.distinctBy { it.key }.ifEmpty { null }
}
