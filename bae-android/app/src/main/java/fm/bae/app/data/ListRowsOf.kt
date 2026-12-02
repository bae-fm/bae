package fm.bae.app.data

import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeComposerDetailRow
import uniffi.bae_bridge.BridgeComposerSummary
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge.BridgeMergeCandidate
import uniffi.bae_bridge.BridgePersonMember
import uniffi.bae_bridge.BridgePersonWork

/** The album grid's rows, as its view or a page of it delivers them. */
internal fun albumRows(rows: BridgeListRows): List<BridgeAlbumAppearance> =
    (rows as? BridgeListRows.Albums)?.rows ?: error("the album grid delivered rows of another list")

/** The composer list's rows, as its view or a page of it delivers them. */
internal fun composerRows(rows: BridgeListRows): List<BridgeComposerSummary> =
    (rows as? BridgeListRows.Composers)?.rows ?: error("the composer list delivered rows of another list")

/** A composer's page rows, as its view or a page of it delivers them. */
internal fun composerPageRows(rows: BridgeListRows): List<BridgeComposerDetailRow> =
    (rows as? BridgeListRows.ComposerPage)?.rows ?: error("a composer's page delivered rows of another list")

/** The rows of a merge's finder: each person found, with the sections their page has. */
internal fun personMergeRows(rows: BridgeListRows): List<BridgeMergeCandidate> =
    (rows as? BridgeListRows.PersonMerge)?.rows ?: error("a merge's finder delivered rows of another list")

/** The rows of a person's Members or Member of section. */
internal fun personMemberRows(rows: BridgeListRows): List<BridgePersonMember> =
    (rows as? BridgeListRows.PersonMembers)?.rows ?: error("a person's members delivered rows of another list")

/** The rows of a person's Works section. */
internal fun personWorkRows(rows: BridgeListRows): List<BridgePersonWork> =
    (rows as? BridgeListRows.PersonWorks)?.rows ?: error("a person's works delivered rows of another list")
