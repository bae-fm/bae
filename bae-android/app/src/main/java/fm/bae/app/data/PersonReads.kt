package fm.bae.app.data

import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.pulled
import uniffi.bae_bridge.BridgeComposerDetailItem
import uniffi.bae_bridge.BridgeComposerDetailRow
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgePersonSections
import uniffi.bae_bridge.BridgePersonShownText

/** The sections the page of [artistId] has, with their counts. */
internal fun Library.personSections(artistId: String): PulledSubscription<BridgePersonSections> =
    handle.subscribePersonSections(artistId).let { pulled(it::next, it::cancel) }

/** The work a Works section row names; the section lists works only, so another kind of row is a bug. */
private fun workRow(row: BridgeComposerDetailRow): PersonRow.Work =
    when (val item = row.item) {
        is BridgeComposerDetailItem.Work -> {
            PersonRow.Work(item.work, item.part, row.id)
        }

        is BridgeComposerDetailItem.ReleaseCredit, is BridgeComposerDetailItem.TrackCredit -> {
            error("a person's Works section delivered a row that is no work")
        }
    }

/** The bio and links the page of [artistId] shows for a device set to the language [deviceLanguage], a language tag. */
internal fun Library.personShownText(
    artistId: String,
    deviceLanguage: String,
): PulledSubscription<BridgePersonShownText> =
    handle.subscribePersonShownText(artistId, deviceLanguage).let { pulled(it::next, it::cancel) }

/**
 * The rows of one section of [artistId]'s page: albums for the Albums and role sections, a composer page's
 * rows for Works.
 */
internal fun Library.personSectionList(
    artistId: String,
    section: BridgePersonSectionKind,
): ListReads<PersonRow> =
    listReads(BridgeList.PersonSection(artistId, section)) { rows ->
        when (section) {
            BridgePersonSectionKind.Works -> composerPageRows(rows).map(::workRow)
            else -> albumRows(rows).map(PersonRow::Album)
        }
    }
