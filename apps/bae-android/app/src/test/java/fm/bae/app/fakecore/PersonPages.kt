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

/** The head, editor text, and section windows that the bridge reads for one person. */
internal class PersonPageModel(
    var head: BridgePersonHead,
    val sections: MutableList<PersonSectionModel>,
) {
    var nameSource: BridgePersonSource? = null
    val texts = mutableMapOf<String, PersonText>()
    val shownTextReads = mutableMapOf<String, Delivery<BridgePersonShownText>>()
    val sourcePictureReads = Delivery<BridgePersonSourcePictures>()
    val pictures = mutableListOf<BridgePersonPicture>()
    val sectionReads = Delivery<BridgePersonSections>()
    val pictureReads = Delivery<BridgePersonPictures>()
}

internal data class PersonText(
    val shown: BridgePersonShownText = BridgePersonShownText(null, null),
    val linksSource: BridgePersonSource? = null,
)

internal class PersonSectionModel(
    var section: BridgePersonSection,
    var rows: BridgePeopleListRows,
) {
    val views = Delivery<BridgePeopleListView>()
    val counts = Delivery<BridgePeopleListCount>()

    fun publish() {
        val size =
            when (val values = rows) {
                is BridgePeopleListRows.Albums -> values.rows.size
                is BridgePeopleListRows.PersonWorks -> values.rows.size
                is BridgePeopleListRows.PersonMembers -> values.rows.size
                else -> unfaked("subscribeListView or subscribeListCount of ${section.kind}")
            }
        views.publish(BridgePeopleListView(0uL, rows))
        counts.publish(BridgePeopleListCount(size.toULong(), section.count))
    }
}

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

    data class SourcePictures(
        val id: String,
    ) : PersonCall

    data class SourcePictureKept(
        val id: String,
        val url: String,
    ) : PersonCall

    data class SourcePictureBytes(
        val url: String,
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
    people: Map<String, PersonPageModel>,
) {
    private val people = people.toMutableMap()
    private val mergedInto = mutableMapOf<String, String>()

    data class ListWindow(
        val list: BridgePeopleList,
        val first: ULong,
        val last: ULong,
    )

    private val openedWindows = mutableListOf<ListWindow>()
    private val reportedWindows = mutableListOf<ListWindow>()
    val listViews: List<ListWindow> get() = synchronized(this) { openedWindows.toList() }
    val visibleWindows: List<ListWindow> get() = synchronized(this) { reportedWindows.toList() }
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
    private var nextPicture = 0
    private val sourceKeptReads = mutableMapOf<Pair<String, String>, Delivery<Boolean>>()

    fun openHead() =
        synchronized(this) {
            FakeDetailRead<String, BridgePersonHead>(line) { id -> synchronized(this) { people[shownId(id)]?.head } }.also { heads += it }
        }

    fun openEditText() =
        synchronized(this) {
            FakeDetailRead(line, ::editText).also { editTexts += it }
        }

    private fun shownId(id: String) = mergedInto[id] ?: id

    private fun person(id: String) = people.getValue(shownId(id))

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
            BridgePersonEditText(page.nameSource, text?.linksSource, language, text?.shown?.bio, text?.shown?.links.orEmpty(), languages)
        }

    fun shownText(
        id: String,
        deviceLanguage: String,
    ) = synchronized(this) {
        val page = person(id)
        val language = if (offersSwedish && deviceLanguage.substringBefore('-') == "sv") "sv" else "en"
        val read = page.shownTextReads.getOrPut(language) { Delivery() }
        read.publish(page.texts[language]?.shown ?: BridgePersonShownText(null, null))
        FakePersonShownTextSubscription(line).also { read.add(it.pulls::deliver) }
    }

    private fun publishText(page: PersonPageModel) {
        reload(editTexts)
        page.shownTextReads.forEach { (language, read) ->
            read.publish(page.texts[language]?.shown ?: BridgePersonShownText(null, null))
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
        val page = person(id)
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
        reload(heads)
        publishText(page)
    }

    fun describe(
        id: String,
        names: List<String>,
        bio: String?,
        links: List<String>,
    ) = synchronized(this) {
        val page = person(id)
        page.head = page.head.copy(alsoKnownAs = names.map(::otherName).ifEmpty { null })
        page.texts["en"] =
            PersonText(
                BridgePersonShownText(
                    bio?.let { BridgePersonBio(it, BridgePersonSource.WIKIPEDIA) },
                    links.map(::webLink).ifEmpty { null },
                ),
            )
        reload(heads)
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

    private fun linkMusicBrainz(
        id: String,
        record: String,
    ) {
        val page = person(id)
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
                    ),
                    BridgePersonSource.WIKIPEDIA,
                )
        }
        reload(heads)
        publishText(page)
        publishSourcePictures(id, page)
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
            it.pulls.deliver(BridgeCatalogSearchState.Searching)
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
            read.subscription.pulls.deliver(BridgeCatalogSearchState.Found(listOfNotNull(match), match?.recordId))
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
            recorded += PersonCall.SourcePictures(id)
            val page = person(id)
            publishSourcePictures(id, page)
            FakePersonSourcePicturesSubscription(line).also { page.sourcePictureReads.add(it.pulls::deliver) }
        }

    private fun publishSourcePictures(
        id: String,
        page: PersonPageModel,
    ) {
        val sections =
            if (page.head.linked.none { it.recordId == BAND_RECORD }) {
                emptyList()
            } else {
                val picture = BridgeSourcePicture(SOURCE_PICTURE, sourceKept(id, SOURCE_PICTURE))
                listOf(BridgePictureSection(BridgeFetchedSource.COMMONS, BridgePictureSectionState.Pictures(listOf(picture), 1u)))
            }
        page.sourcePictureReads.publish(BridgePersonSourcePictures(sections, null, null))
    }

    fun subscribeSourceKept(
        id: String,
        url: String,
    ): SourcePictureKeptSubscription =
        synchronized(this) {
            recorded += PersonCall.SourcePictureKept(id, url)
            val reads = sourceKeptReads.getOrPut(id to url) { Delivery() }
            reads.publish(sourceKept(id, url))
            FakeSourcePictureKeptSubscription(line).also { reads.add(it.pulls::deliver) }
        }

    private fun sourceKept(
        id: String,
        url: String,
    ) = person(id).pictures.any { it.originUrl == url }

    fun sourcePictureBytes(url: String): ByteArray =
        synchronized(this) {
            recorded += PersonCall.SourcePictureBytes(url)
            check(url == SOURCE_PICTURE) { "sourcePictureBytes has no picture for $url" }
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
        val page = person(id)
        val pictureId = "person-picture-${++nextPicture}"
        val image = BridgeImageRef(pictureId, pictureId, BridgeLibraryImageType.PERSON_PICTURE)
        page.pictures += BridgePersonPicture(pictureId, image, page.pictures.isEmpty(), origin)
        picturesChanged(id, page)
        origin?.let { sourceKeptReads[id to it]?.publish(true) }
        return pictureId
    }

    fun mainPicture(
        id: String,
        picture: String,
    ) = synchronized(this) {
        recorded += PersonCall.MainPicture(id, picture)
        val page = person(id)
        if (page.pictures.none { it.pictureId == picture }) unfaked("setMainPersonPicture of $picture")
        page.pictures.replaceAll { it.copy(isMain = it.pictureId == picture) }
        picturesChanged(id, page)
    }

    fun removePicture(
        id: String,
        picture: String,
    ) = synchronized(this) {
        recorded += PersonCall.RemovePicture(id, picture)
        val page = person(id)
        val at = page.pictures.indexOfFirst { it.pictureId == picture }
        if (at < 0) unfaked("removePersonPicture of $picture")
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
        reload(heads)
        publishPictures(page)
        publishSourcePictures(id, page)
    }

    fun openView(
        request: BridgePeopleList,
        first: ULong,
        last: ULong,
    ): PeopleListViewSubscription =
        synchronized(this) {
            openedWindows += ListWindow(request, first, last)
            val pulls = PullChannel<BridgePeopleListView>(line)
            when (request) {
                is BridgePeopleList.PersonSection -> {
                    val model = section(request, "subscribeListView")
                    model.publish()
                    model.views.add(pulls::deliver)
                }

                is BridgePeopleList.PersonMerge -> {
                    pulls.deliver(BridgePeopleListView(0uL, BridgePeopleListRows.PersonMerge(mergeCandidates(request))))
                }

                else -> {
                    unfaked("subscribeListView of $request")
                }
            }
            object : PeopleListViewSubscription(NoHandle) {
                override fun setVisible(
                    first: ULong,
                    last: ULong,
                ) {
                    synchronized(this@PersonPages) { reportedWindows += ListWindow(request, first, last) }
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
                    val model = section(request, "subscribeListCount")
                    model.publish()
                    model.counts.add(pulls::deliver)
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

    private fun section(
        request: BridgePeopleList.PersonSection,
        method: String,
    ) = people[shownId(request.personId)]?.sections?.firstOrNull { it.section.kind == request.section }
        ?: unfaked("$method of $request")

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
        val merge = mergePair(first, second) ?: unfaked("mergePeople for $first and $second")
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
                        BridgePersonShownText(current.shown.bio ?: text.shown.bio, current.shown.links ?: text.shown.links),
                        if (current.shown.links == null) text.linksSource else current.linksSource,
                    )
                }
        }
        val openSections = survivor.sections.associateBy { it.section.kind }
        survivor.sections.clear()
        survivor.sections +=
            sections.map { merged ->
                openSections[merged.section.kind]?.apply {
                    section = merged.section
                    rows = merged.rows
                } ?: merged
            }

        people.remove(otherId)
        mergedInto.replaceAll { _, shown -> if (shown == otherId) survivorId else shown }
        mergedInto[otherId] = survivorId
        reload(heads)
        publishText(survivor)
        publishPictures(survivor)
        publishSourcePictures(survivorId, survivor)
        survivor.sectionReads.publish(BridgePersonSections(survivor.sections.map { it.section }))
        survivor.sections.forEach { it.publish() }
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
                            val shown = group.maxOf { it.section.shown }
                            val count = albums.size.toULong()
                            PersonSectionModel(
                                BridgePersonSection(kind, count, minOf(shown, count), count > shown),
                                BridgePeopleListRows.Albums(albums),
                            )
                        }

                        BridgePersonSectionKind.Works -> {
                            val works =
                                group
                                    .flatMap {
                                        (it.rows as? BridgePeopleListRows.PersonWorks)?.rows ?: unfaked("$method for $kind")
                                    }.distinctBy { it.work.workId to it.pageWorkId }
                                    .mapIndexed { index, work -> work.copy(id = index.toLong()) }
                            PeopleLibrary.workSection(works)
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
                                    BridgePersonSection(kind, count, count, false),
                                    BridgePeopleListRows.PersonMembers(members),
                                )
                            }
                        }
                    }
                }.sortedBy { sectionRank(it.section.kind) }
    }

    companion object {
        private const val OTHER_RECORD = "mb-teaspoon"
        const val SOURCE_PICTURE = "https://example.test/harbor-choir.jpg"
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
