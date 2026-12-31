package fm.bae.app.ui.library

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.namesLine
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonSource

/** The source a fetched source stands for in a stored value; Wikimedia Commons gives pictures only, so none. */
private fun BridgeFetchedSource.personSource(): BridgePersonSource? =
    when (this) {
        BridgeFetchedSource.WIKIPEDIA -> BridgePersonSource.WIKIPEDIA
        BridgeFetchedSource.DISCOGS -> BridgePersonSource.DISCOGS
        BridgeFetchedSource.MUSIC_BRAINZ -> BridgePersonSource.MUSIC_BRAINZ
        BridgeFetchedSource.COMMONS -> null
    }

/** A source's name; Commons is the one that is no person source. */
@Composable
internal fun BridgeFetchedSource.siteName(): String = LocalContext.current.siteName(this)

/** [source]'s name, outside composition. */
internal fun Context.siteName(source: BridgeFetchedSource): String =
    source.personSource()?.siteName() ?: getString(R.string.person_source_commons)

/** The names of sources on one line, the last after "or" ("Wikipedia or Discogs"). */
@Composable
internal fun List<String>.orLine(): String = namesEndingIn(R.string.source_names_or)

/** The names of sources on one line, the last after "and" ("Wikimedia Commons and Discogs"). */
@Composable
internal fun List<String>.andLine(): String = namesEndingIn(R.string.source_names_and)

/** The names on one line, the last joined to the others by [lastJoin]. */
@Composable
private fun List<String>.namesEndingIn(lastJoin: Int): String {
    val last = lastOrNull() ?: return ""
    return if (size == 1) {
        last
    } else {
        stringResource(lastJoin, LocalContext.current.namesLine(dropLast(1)), last)
    }
}
