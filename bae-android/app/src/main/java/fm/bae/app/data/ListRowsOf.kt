package fm.bae.app.data

import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/** The album grid's rows, as its view or a page of it delivers them. */
internal fun albumRows(rows: BridgeListRows): List<BridgeAlbumAppearance> =
    (rows as? BridgeListRows.Albums)?.rows ?: error("the album grid delivered rows of another list")

/** The composer list's rows, as its view or a page of it delivers them. */
internal fun composerRows(rows: BridgeListRows): List<BridgeComposerSummary> =
    (rows as? BridgeListRows.Composers)?.rows ?: error("the composer list delivered rows of another list")

/** A composer's page rows, as its view or a page of it delivers them. */
internal fun composerPageRows(rows: BridgePeopleListRows): List<BridgeComposerDetailRow> =
    (rows as? BridgePeopleListRows.ComposerPage)?.rows ?: error("a composer's page delivered rows of another list")

/** The rows of a merge's finder: each person found, with the sections their page has. */
internal fun personMergeRows(rows: BridgePeopleListRows): List<BridgeMergeCandidate> =
    (rows as? BridgePeopleListRows.PersonMerge)?.rows ?: error("a merge's finder delivered rows of another list")

/** The rows of a person's Members or Member of section. */
internal fun personMemberRows(rows: BridgePeopleListRows): List<BridgePersonMember> =
    (rows as? BridgePeopleListRows.PersonMembers)?.rows ?: error("a person's members delivered rows of another list")

/** The rows of a person's Works section. */
internal fun personWorkRows(rows: BridgePeopleListRows): List<BridgePersonWork> =
    (rows as? BridgePeopleListRows.PersonWorks)?.rows ?: error("a person's works delivered rows of another list")

/** The rows in a person's album section. */
internal fun peopleAlbumRows(rows: BridgePeopleListRows): List<BridgeAlbumAppearance> =
    (rows as? BridgePeopleListRows.Albums)?.rows ?: error("a person's albums delivered rows of another list")
