package fm.bae.app.data

import fm.bae.app.BugReports
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgePeopleListRows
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

/** Where the section of a person's page that has [rows] ends; null for the rows of a list that is no such section. */
internal fun sectionEnd(rows: BridgePeopleListRows): PersonSectionEnd? =
    when (rows) {
        is BridgePeopleListRows.Albums -> {
            PersonSectionEnd.Listed(rows.count.toInt())
        }

        is BridgePeopleListRows.PersonMembers -> {
            PersonSectionEnd.Members(rows.count.toInt(), rows.discogsPages)
        }

        is BridgePeopleListRows.PersonWorks -> {
            PersonSectionEnd.Shown(rows.shown.toInt())
        }

        is BridgePeopleListRows.ComposerPage,
        is BridgePeopleListRows.ArtistSearch,
        is BridgePeopleListRows.PersonMerge,
        is BridgePeopleListRows.WorkChildren,
        -> {
            null
        }
    }
