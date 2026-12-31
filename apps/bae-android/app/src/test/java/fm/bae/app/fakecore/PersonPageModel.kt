package fm.bae.app.fakecore

import android.net.Uri
import uniffi.bae_bridge_people.BridgeListedRows
import uniffi.bae_bridge_people.BridgeListedSection
import uniffi.bae_bridge_people.BridgeListsNotice
import uniffi.bae_bridge_people.BridgeMembershipDiscogsPages
import uniffi.bae_bridge_people.BridgePeopleListCount
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePeopleListView
import uniffi.bae_bridge_people.BridgePersonGallery
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonListing
import uniffi.bae_bridge_people.BridgePersonListingView
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonShownText
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonSourcePictures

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

    /** The reads of what the lightbox over the page shows, which a test answers. */
    val galleryReads = Delivery<BridgePersonGallery>()

    /** The page of the Discogs section's notice; none while the person has no such section. */
    var discogsSectionPage: Uri? = null
    val pictures = mutableListOf<BridgePersonPicture>()
    var notice: BridgeListsNotice? = null
    val listingReads = Delivery<BridgePersonListing>()
    val sectionLists = mutableMapOf<BridgePersonSectionKind, PersonSectionReads>()
    val pictureReads = Delivery<BridgePersonPictures>()

    val pictureOrigins: Iterable<String> get() = pictures.asSequence().mapNotNull(BridgePersonPicture::originUrl).asIterable()

    fun publishListing() = listingReads.publish(BridgePersonListing(sections.map { it.section }, notice))
}

internal data class PersonText(
    val shown: BridgePersonShownText = BridgePersonShownText(null, null, null),
    val linksSource: BridgePersonSource? = null,
)

internal class PersonSectionModel(
    val section: BridgeListedSection,
    val rows: PersonSectionRows,
)

/** The rows of a section's list: core reads those of members and those the catalogs add to as two kinds of list. */
internal sealed interface PersonSectionRows {
    /** The rows of a section of albums or works, with what the catalogs list. */
    data class Listed(
        val rows: BridgeListedRows,
    ) : PersonSectionRows

    /** The rows a membership section's read delivers. */
    data class Members(
        val rows: BridgePeopleListRows,
    ) : PersonSectionRows
}

/** The open list reads of a section, including while it has no rows. */
internal class PersonSectionReads {
    val membershipViews = Delivery<BridgePeopleListView>()
    val listingViews = Delivery<BridgePersonListingView>()
    val counts = Delivery<BridgePeopleListCount>()

    /** The window of the list answers [rows], the kept row [movedBy] rows further down. */
    fun publishView(
        rows: PersonSectionRows,
        movedBy: Long,
    ) = when (rows) {
        is PersonSectionRows.Listed -> listingViews.publish(BridgePersonListingView(0uL, rows.rows, movedBy))
        is PersonSectionRows.Members -> membershipViews.publish(BridgePeopleListView(0uL, rows.rows, movedBy))
    }

    fun publish(
        kind: BridgePersonSectionKind,
        model: PersonSectionModel?,
    ) {
        val rows = model?.rows ?: emptyRows(kind)
        val size =
            when (rows) {
                is PersonSectionRows.Listed -> {
                    when (val listed = rows.rows) {
                        is BridgeListedRows.Albums -> listed.rows.size
                        is BridgeListedRows.Works -> listed.rows.size
                    }
                }

                is PersonSectionRows.Members -> {
                    (rows.rows as? BridgePeopleListRows.PersonMembers)?.rows?.size
                        ?: unfaked("subscribeListView or subscribeListCount of $kind")
                }
            }
        publishView(rows, movedBy = 0L)
        counts.publish(BridgePeopleListCount(size.toULong(), model?.section?.count ?: 0uL))
    }

    private fun emptyRows(kind: BridgePersonSectionKind): PersonSectionRows =
        when (kind) {
            BridgePersonSectionKind.Albums, is BridgePersonSectionKind.Role -> {
                PersonSectionRows.Listed(BridgeListedRows.Albums(emptyList(), 0uL, null))
            }

            BridgePersonSectionKind.Works -> {
                PersonSectionRows.Listed(BridgeListedRows.Works(emptyList(), 0uL))
            }

            BridgePersonSectionKind.Members, BridgePersonSectionKind.MemberOf -> {
                PersonSectionRows.Members(
                    BridgePeopleListRows.PersonMembers(emptyList(), 0uL, BridgeMembershipDiscogsPages(null, null)),
                )
            }
        }
}
