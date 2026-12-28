package fm.bae.app.ui.library

import android.content.Context
import fm.bae.app.R
import uniffi.bae_bridge_shared.BridgeLackedFailure

/**
 * Why the page of an album the library lacks has no tracks or credits of it. [catalog] names the catalog that failed.
 * A phone stores no Discogs key and has no import settings, so a missing or refused key says to open the page on a
 * computer that has one: what that computer reads of the album syncs to the phone's page.
 */
fun Context.lackedAlbumFailureLine(
    failure: BridgeLackedFailure,
    catalog: String,
): String =
    when (failure) {
        BridgeLackedFailure.UNREACHABLE -> getString(R.string.lacked_album_unreachable, catalog)
        BridgeLackedFailure.NEEDS_KEY, BridgeLackedFailure.KEY_REFUSED -> getString(R.string.lacked_discogs_no_key)
        BridgeLackedFailure.NO_RECORD -> getString(R.string.lacked_album_no_record, catalog)
        BridgeLackedFailure.UNREADABLE -> getString(R.string.lacked_album_unreadable, catalog)
    }

/** Why the page of a work the library lacks has no credits or parts of it. [catalog] names the catalog that failed. */
fun Context.lackedWorkFailureLine(
    failure: BridgeLackedFailure,
    catalog: String,
): String =
    when (failure) {
        BridgeLackedFailure.UNREACHABLE -> getString(R.string.lacked_work_unreachable, catalog)

        // MusicBrainz takes no key, so only a Discogs page meets these.
        BridgeLackedFailure.NEEDS_KEY, BridgeLackedFailure.KEY_REFUSED -> getString(R.string.lacked_discogs_no_key)

        BridgeLackedFailure.NO_RECORD -> getString(R.string.lacked_work_no_record, catalog)

        BridgeLackedFailure.UNREADABLE -> getString(R.string.lacked_work_unreadable, catalog)
    }
