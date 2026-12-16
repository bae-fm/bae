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
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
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
    val bio: BridgePersonBio? = null,
    val links: List<BridgeWebLink>? = null,
    val linksSource: BridgePersonSource? = null,
) {
    fun shown() = BridgePersonShownText(bio, links)
}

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
    private val editTexts = mutableListOf<FakeDetailRead<BridgePersonEditTextRequest, BridgePersonEditText>>()
    private val catalogReads = mutableMapOf<String, FakeCatalogArtistSearchSubscription>()
    val sectionReads = mutableListOf<BridgePeopleList.PersonSection>()
    val mergeQueries = mutableListOf<BridgePeopleList.PersonMerge>()
    var failNextPreview = false
    var offersSwedish = false
    private var nextPicture = 0
    private val sourceKeptReads = mutableMapOf<Pair<String, String>, Delivery<Boolean>>()

    fun openHead() =
        synchronized(this) {
            FakeDetailRead<String, BridgePersonHead>(line) { id -> synchronized(this) { people[id]?.head } }.also { heads += it }
        }

    fun openEditText() =
        synchronized(this) {
            FakeDetailRead(line, ::editText).also { editTexts += it }
        }

    private fun person(id: String) = people.getValue(id)

    private fun editText(request: BridgePersonEditTextRequest): BridgePersonEditText? =
        synchronized(this) {
            val page = people[request.personId] ?: return@synchronized null
            val language = if (offersSwedish && request.language == "sv") "sv" else "en"
            val text = page.texts[language]
            val languages =
                if (offersSwedish) {
                    listOf(BridgeEditLanguage("en", "English", language == "en"), BridgeEditLanguage("sv", "Svenska", language == "sv"))
                } else {
                    null
                }
            BridgePersonEditText(page.nameSource, text?.linksSource, language, text?.bio, text?.links.orEmpty(), languages)
        }

    fun shownText(
        id: String,
        deviceLanguage: String,
    ) = synchronized(this) {
        val page = person(id)
        val language = if (offersSwedish && deviceLanguage.substringBefore('-') == "sv") "sv" else "en"
        val read = page.shownTextReads.getOrPut(language) { Delivery() }
        read.publish(page.texts[language]?.shown() ?: BridgePersonShownText(null, null))
        FakePersonShownTextSubscription(line).also { read.add(it.pulls::deliver) }
    }

    private fun publishText(page: PersonPageModel) {
        editTexts.removeAll { it.cancelled }
        editTexts.forEach { it.reload() }
        page.shownTextReads.forEach { (language, read) ->
            read.publish(page.texts[language]?.shown() ?: BridgePersonShownText(null, null))
        }
    }

    private fun reloadHeads() {
        heads.removeAll { it.cancelled }
        heads.forEach { it.reload() }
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
        val names =
            page.head.alsoKnownAs.orEmpty().mapNotNull { other ->
                when (val change = edit.nameChanges[other.key]) {
                    is BridgeNameChange.Rename -> otherName(change.name)
                    BridgeNameChange.Remove -> null
                    null -> other
                }
            } + edit.addedNames.map(::otherName)
        val texts =
            edit.texts.associate { change ->
                val previous = page.texts[change.language] ?: PersonText()
                val bio = change.bio
                val links = change.links
                change.language to
                    previous.copy(
                        bio =
                            if (bio == null) {
                                previous.bio
                            } else {
                                bio.text.takeIf { it.isNotBlank() }?.let {
                                    val source = bio.picked ?: previous.bio?.source ?: unfaked("editPerson with a new bio without a source")
                                    BridgePersonBio(it, source)
                                }
                            },
                        links =
                            if (links == null) {
                                previous.links
                            } else {
                                links.urls
                                    .filter { it.isNotBlank() }
                                    .map(::webLink)
                                    .ifEmpty { null }
                            },
                        linksSource = if (links == null) previous.linksSource else links.source,
                    )
            }
        edit.name?.let { page.nameSource = it.source }
        page.head = page.head.copy(name = edit.name?.name ?: page.head.name, alsoKnownAs = names.ifEmpty { null })
        page.texts += texts
        reloadHeads()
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
        page.texts["en"] = PersonText(bio?.let { BridgePersonBio(it, BridgePersonSource.WIKIPEDIA) }, links.map(::webLink).ifEmpty { null })
        reloadHeads()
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
                    BridgePersonBio(WIKIPEDIA_BIO, BridgePersonSource.WIKIPEDIA),
                    listOf(webLink(WIKIPEDIA_URL)),
                    BridgePersonSource.WIKIPEDIA,
                )
        }
        reloadHeads()
        publishText(page)
        publishSourcePictures(id, page)
    }

    fun catalogSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ) = synchronized(this) {
        recorded += PersonCall.CatalogSearch(catalog, name)
        if (catalog != BridgeLookupCatalog.MUSIC_BRAINZ) unfaked("subscribeCatalogArtistSearch of $catalog")
        FakeCatalogArtistSearchSubscription(line).also {
            catalogReads[name] = it
            it.pulls.deliver(BridgeCatalogSearchState.Searching)
        }
    }

    fun finishCatalogSearch(name: String) =
        synchronized(this) {
            val read = checkNotNull(catalogReads.remove(name)) { "the app did not subscribe to the catalog search for $name" }
            val match =
                when (name) {
                    HARBOR_ARTIST -> catalogMatch(BAND_RECORD, CATALOG_NAME, MATCH_NOTE)
                    OTHER_SEARCH -> catalogMatch(OTHER_RECORD, OTHER_MATCH, "the other band")
                    else -> null
                }
            read.pulls.deliver(BridgeCatalogSearchState.Found(listOfNotNull(match), match?.recordId))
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
    ): uniffi.bae_bridge_people.SourcePictureKeptSubscription =
        synchronized(this) {
            val reads = sourceKeptReads.getOrPut(id to url) { Delivery() }
            reads.publish(sourceKept(id, url))
            FakeSourcePictureKeptSubscription(line).also { reads.add(it.pulls::deliver) }
        }

    private fun sourceKept(
        id: String,
        url: String,
    ) = person(id).pictures.any { it.originUrl == url }

    fun sourcePictureBytes(url: String): ByteArray {
        check(url == SOURCE_PICTURE)
        return personPictureJpeg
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
        reloadHeads()
        publishPictures(page)
        publishSourcePictures(id, page)
    }

    fun openView(request: BridgePeopleList): PeopleListViewSubscription =
        synchronized(this) {
            val pulls = PullChannel<BridgePeopleListView>(line)
            when (request) {
                is BridgePeopleList.PersonSection -> {
                    sectionReads += request
                    val model = section(request, "subscribeListView")
                    model.publish()
                    model.views.add(pulls::deliver)
                }

                is BridgePeopleList.PersonMerge -> {
                    mergeQueries += request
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
                ) {}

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
    ) = people[request.personId]?.sections?.firstOrNull { it.section.kind == request.section }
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
                val one = mergePerson(first)
                val two = mergePerson(second)
                val merged = mergedAlbums(first, second, "subscribeMergePreview")
                val section = BridgeMergeSection(BridgePersonSectionKind.Albums, merged.size.toULong())
                it.pulls.deliver(BridgeMergePreview(one, two, BridgeMergedPage(null, listOf(section))))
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
        val albums = mergedAlbums(first, second, "mergePeople")
        val target = survivor.sections.single()
        target.rows = BridgePeopleListRows.Albums(albums)
        val count = albums.size.toULong()
        target.section = target.section.copy(count = count, showsSeeAll = count > target.section.shown)
        if (kept == BridgeKeptName.OTHER) survivor.head = survivor.head.copy(name = other.head.name)
        survivor.sectionReads.publish(BridgePersonSections(survivor.sections.map { it.section }))
        target.publish()
        reloadHeads()
    }

    private fun mergedAlbums(
        first: String,
        second: String,
        method: String,
    ): List<BridgeAlbumAppearance> {
        fun albums(id: String): List<BridgeAlbumAppearance> {
            val section = people[id]?.sections?.singleOrNull()
            return (section?.rows as? BridgePeopleListRows.Albums)?.rows
                ?: unfaked("$method for $id, which has no album-only page")
        }
        return (albums(first) + albums(second)).distinctBy { it.album.id }.sortedBy { it.album.title }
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
