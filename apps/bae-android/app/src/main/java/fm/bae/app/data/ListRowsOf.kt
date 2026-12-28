package fm.bae.app.data

import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeComposerSummary

/** The album grid's rows, as its view or a page of it delivers them. */
internal fun albumRows(rows: BridgeAlbumsListRows): List<BridgeAlbumAppearance> =
    (rows as? BridgeAlbumsListRows.Albums)?.rows ?: error("the album grid delivered rows of another list")

/** The composer list's rows, as its view or a page of it delivers them. */
internal fun composerRows(rows: BridgeAlbumsListRows): List<BridgeComposerSummary> =
    (rows as? BridgeAlbumsListRows.Composers)?.rows ?: error("the composer list delivered rows of another list")

/** A composer's page rows, as its view or a page of it delivers them. */
internal fun composerPageRows(rows: BridgePeopleListRows): List<BridgeComposerDetailRow> =
    (rows as? BridgePeopleListRows.ComposerPage)?.rows ?: error("a composer's page delivered rows of another list")

/** The rows of a merge's finder: each person found, with the sections their page has. */
internal fun personMergeRows(rows: BridgePeopleListRows): List<BridgeMergeCandidate> =
    (rows as? BridgePeopleListRows.PersonMerge)?.rows ?: error("a merge's finder delivered rows of another list")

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
