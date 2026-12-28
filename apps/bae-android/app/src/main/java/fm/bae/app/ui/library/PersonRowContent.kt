package fm.bae.app.ui.library

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.creditLineText
import fm.bae.app.data.PersonRow
import fm.bae.app.namesLine
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge_people.BridgeLackedItem
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/** One row of a section: an album, or a work. */
@Composable
internal fun PersonRowContent(
    row: PersonRow,
    opens: PersonOpens,
) {
    val context = LocalContext.current
    when (row) {
        is PersonRow.Album -> {
            val album = row.appearance.album
            AndroidLibraryRow(
                title = album.title,
                subtitle = context.albumLine(row.appearance),
                art = album.cover,
                inset = true,
                onClick = { opens.onAlbum(album.id) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }

        is PersonRow.Member -> {
            AndroidLibraryRow(
                title = row.member.name,
                subtitle = context.namesLine(row.member.instruments),
                art = row.member.picture,
                missing = row.member.picture == null,
                inset = true,
                onClick = { opens.onPerson(row.member.personId) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }

        is PersonRow.Work -> {
            AndroidLibraryRow(
                title = row.work.work.title,
                subtitle = row.work.work.composerNames,
                art = row.work.work.representativeCover,
                part = row.work.part,
                inset = true,
                onClick = { opens.onWork(row.work.pageWorkId) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }

        is PersonRow.CataloguedWork -> {
            AndroidLibraryRow(
                title = row.work.title,
                subtitle = row.work.composerNames,
                art = row.work.representativeCover,
                inset = true,
                onClick = { opens.onWork(row.work.workId) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }

        is PersonRow.LackedAlbum -> {
            val counted = Modifier.countsLayout("PersonRowContent")
            val line = context.lackedAlbumLine(row.item)
            LackedRowContent(row.item, line, row.item.coverUrl, opens.onLackedAlbum, counted)
        }

        is PersonRow.LackedWork -> {
            val counted = Modifier.countsLayout("PersonRowContent")
            val credit = row.item.credit
            LackedRowContent(row.item, credit, coverUrl = null, opens.onLackedWork, counted)
        }
    }
}

/** The second line of an album that the library holds: the artist line the page shows for it, and its year. */
private fun Context.albumLine(appearance: BridgeAlbumAppearance): String =
    namesLine(listOf(appearance.displayArtistLine?.let(::creditLineText), appearance.album.year?.let(::yearText)))

/** The second line of an album that the library lacks: its credit and its year. */
private fun Context.lackedAlbumLine(item: BridgeLackedItem): String =
    namesLine(listOf(item.credit, item.year?.let { yearText(it.toLong()) }))

/** A row of an album or work that the library lacks, which opens its page; [coverUrl] is where its cover is. */
@Composable
private fun LackedRowContent(
    item: BridgeLackedItem,
    subtitle: String?,
    coverUrl: String?,
    onOpen: (itemId: String) -> Unit,
    modifier: Modifier,
) {
    AndroidLibraryRow(
        title = item.title,
        subtitle = subtitle,
        catalogCover = coverUrl,
        missing = coverUrl == null,
        inset = true,
        notInLibrary = true,
        onClick = { onOpen(item.id) },
        modifier = modifier.countsLayout("LackedRowContent"),
    )
}
