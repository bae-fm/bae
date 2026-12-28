package fm.bae.app.data

import fm.bae.app.BugReports
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_people.BridgeCataloguedSection
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeListedAlbum
import uniffi.bae_bridge_people.BridgeListedRows
import uniffi.bae_bridge_people.BridgeListedWork
import uniffi.bae_bridge_people.BridgeMembershipSection
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/**
 * [answer], which is null when a list's read answered another list's rows or count, which core never does. That is a
 * bug of [operation], which goes to this reporter, and the read fails with it.
 */
internal fun <Answer : Any> BugReports.ownListAnswer(
    answer: Answer?,
    operation: String,
): Answer {
    if (answer != null) return answer
    val error =
        BridgeException.Diagnostic(
            BridgeErrorCategory.Internal,
            "the read answered another list's rows or count",
        )
    // The failed read shows where the person is looking, so no snackbar says it too.
    reportShownInPlace(operation, error)
    throw error
}

/** The album grid's rows, as its view or a page of it delivers them; null for another list's. */
internal fun albumRows(rows: BridgeAlbumsListRows): List<BridgeAlbumAppearance>? =
    (rows as? BridgeAlbumsListRows.Albums)?.rows

/** The composer list's rows, as its view or a page of it delivers them; null for another list's. */
internal fun composerRows(rows: BridgeAlbumsListRows): List<BridgeComposerSummary>? =
    (rows as? BridgeAlbumsListRows.Composers)?.rows

/** A composer's page rows, as its view or a page of it delivers them; null for another list's. */
internal fun composerPageRows(rows: BridgePeopleListRows): List<BridgeComposerDetailRow>? =
    (rows as? BridgePeopleListRows.ComposerPage)?.rows

/** The rows of a merge's finder: each person found, with the sections their page has; null for another list's. */
internal fun personMergeRows(rows: BridgePeopleListRows): List<BridgeMergeCandidate>? =
    (rows as? BridgePeopleListRows.PersonMerge)?.rows

/**
 * Which read lists the rows of a section of a person's page: the one of a list the catalogs add to, or the one of the
 * library's people alone.
 */
sealed interface PersonSectionSource {
    data class Catalogued(
        val section: BridgeCataloguedSection,
    ) : PersonSectionSource

    data class Membership(
        val section: BridgeMembershipSection,
    ) : PersonSectionSource
}

/** The read that lists the rows of a section of [this] kind. */
val BridgePersonSectionKind.source: PersonSectionSource
    get() =
        when (this) {
            BridgePersonSectionKind.Albums -> {
                PersonSectionSource.Catalogued(BridgeCataloguedSection.Albums)
            }

            BridgePersonSectionKind.Works -> {
                PersonSectionSource.Catalogued(BridgeCataloguedSection.Works)
            }

            is BridgePersonSectionKind.Role -> {
                PersonSectionSource.Catalogued(BridgeCataloguedSection.Role(role))
            }

            BridgePersonSectionKind.Members -> {
                PersonSectionSource.Membership(BridgeMembershipSection.MEMBERS)
            }

            BridgePersonSectionKind.MemberOf -> {
                PersonSectionSource.Membership(BridgeMembershipSection.MEMBER_OF)
            }
        }

/** The rows of the list of [section], as its view delivers them; null for those of another kind of section. */
internal fun listedRows(
    section: BridgeCataloguedSection,
    rows: BridgeListedRows,
): List<PersonRow>? =
    when (rows) {
        is BridgeListedRows.Albums -> {
            rows.rows.takeIf { section != BridgeCataloguedSection.Works }?.map { album ->
                when (album) {
                    is BridgeListedAlbum.Held -> PersonRow.Album(album.album)
                    is BridgeListedAlbum.Lacked -> PersonRow.LackedAlbum(album.item)
                }
            }
        }

        is BridgeListedRows.Works -> {
            rows.rows.takeIf { section == BridgeCataloguedSection.Works }?.map { work ->
                when (work) {
                    is BridgeListedWork.Credited -> PersonRow.Work(work.work)
                    is BridgeListedWork.Catalogued -> PersonRow.CataloguedWork(work.work)
                    is BridgeListedWork.Lacked -> PersonRow.LackedWork(work.item)
                }
            }
        }
    }

/** Where a section ends whose list with what the catalogs list has [rows]. */
internal fun sectionEnd(rows: BridgeListedRows): PersonSectionEnd =
    when (rows) {
        is BridgeListedRows.Albums -> PersonSectionEnd.Listed(rows.count.toInt(), rows.discogsPage)
        is BridgeListedRows.Works -> PersonSectionEnd.Shown(rows.shown.toInt())
    }

/** Where the membership section that has [rows] ends; null for the rows of another list. */
internal fun sectionEnd(rows: BridgePeopleListRows): PersonSectionEnd? =
    when (rows) {
        is BridgePeopleListRows.PersonMembers -> {
            PersonSectionEnd.Members(rows.count.toInt(), rows.discogsPages)
        }

        is BridgePeopleListRows.ComposerPage,
        is BridgePeopleListRows.ArtistSearch,
        is BridgePeopleListRows.PersonMerge,
        is BridgePeopleListRows.WorkChildren,
        -> {
            null
        }
    }
