package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.ImageSlot
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeOtherName

/** The side of a kept picture's round tile in the editor. */
private val KEPT_TILE = 64.dp

/** The width of the accent ring around the main picture's tile. */
private val RING = 3.dp

/** The side of the chevron after a source's name. */
private val SOURCE_CHEVRON = 16.dp

/**
 * One picture of a person: a square or [round] tile of [picture] [size] across, with the chip of the main picture
 * when it is [main], and the accent ring when it is [selected].
 */
@Composable
internal fun PictureTile(
    picture: BridgeImageRef?,
    size: Dp,
    modifier: Modifier = Modifier,
    round: Boolean = false,
    main: Boolean = false,
    selected: Boolean = false,
) {
    PictureTile(
        content = picture?.let { ImageContent.LibraryImage(it) },
        size = size,
        modifier = modifier,
        round = round,
        chip = if (main) stringResource(R.string.person_edit_main) else null,
        selected = selected,
    )
}

/**
 * One picture of a person from any [content], a square or [round] tile [size] across, with a [chip] over its
 * bottom-left corner when it has one, and the accent ring when it is [selected].
 */
@Composable
internal fun PictureTile(
    content: ImageContent?,
    size: Dp,
    chip: String?,
    modifier: Modifier = Modifier,
    round: Boolean = false,
    selected: Boolean = false,
) {
    val radius = if (round) size / 2 else ThemeRadius.artwork
    val ring = if (selected) Modifier.border(RING, MaterialTheme.colorScheme.primary, CircleShape) else Modifier
    Box(modifier = modifier.size(size).countsLayout("PictureTile")) {
        ImageSlot(
            content = content,
            cornerRadius = radius,
            iconPadding = size / 4,
            modifier = Modifier.size(size).then(ring),
        )
        if (chip != null) {
            Text(
                text = chip,
                style = ThemeText.chip.style,
                color = MaterialTheme.colorScheme.onPrimary,
                modifier =
                    Modifier
                        .align(Alignment.BottomStart)
                        .padding(ThemeSpace.compact)
                        .clip(RoundedCornerShape(ThemeRadius.chip))
                        .background(MaterialTheme.colorScheme.primary)
                        .padding(horizontal = ThemeSpace.compact, vertical = ThemeSpace.line),
            )
        }
    }
}

/** A label that opens a section of the editor, in tertiary text. */
@Composable
internal fun EditSection(title: String) {
    Text(
        text = title,
        style = ThemeText.detail.style,
        color = BaeTheme.colors.textTertiary,
        modifier = Modifier.countsLayout("EditSection"),
    )
}

/**
 * A field of the editor: its [label], with at the end the pop-up button that names the [source] its value comes from
 * (none while the value has none), over the [value] as text the person cannot type into. The button opens the
 * source menu, which [menu] draws.
 */
@Composable
internal fun SourceField(
    label: String,
    value: String,
    source: String?,
    expanded: Boolean,
    onExpand: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    menu: @Composable ColumnScope.() -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        modifier = modifier.countsLayout("SourceField"),
    ) {
        Row(
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(text = label, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Box {
                SourceButton(source) { onExpand(true) }
                AndroidMenu(expanded = expanded, onDismissRequest = { onExpand(false) }, content = menu)
            }
        }
        Text(text = value, style = ThemeText.body.style)
    }
}

/** The pop-up button at the end of a field's label: the source's name, when the value has one, and a chevron. */
@Composable
internal fun SourceButton(
    source: String?,
    onClick: () -> Unit,
) {
    val description = stringResource(R.string.person_edit_source)
    Row(
        modifier =
            Modifier
                .clickable(role = Role.Button, onClickLabel = description, onClick = onClick)
                .semantics { contentDescription = description }
                .countsLayout("SourceButton"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        source?.let { Text(text = it, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.primary) }
        Icon(
            imageVector = SymbolIcons.ExpandMore,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.primary,
            modifier = Modifier.size(SOURCE_CHEVRON),
        )
    }
}

/**
 * The person's kept pictures as round tiles, the main one ringed, with Browse sources… and Add picture… under them.
 */
@Composable
internal fun KeptPictures(
    pictures: List<BridgePersonPicture>,
    onBrowse: () -> Unit,
    onAdd: () -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.countsLayout("KeptPictures"),
    ) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group)) {
            pictures.forEach { PictureTile(it.image, KEPT_TILE, round = true, main = it.isMain, selected = it.isMain) }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
            AndroidButton(onClick = onBrowse, kind = ButtonKind.OUTLINED) {
                Text(stringResource(R.string.person_edit_browse_sources))
            }
            AndroidButton(onClick = onAdd, kind = ButtonKind.OUTLINED) {
                Text(stringResource(R.string.person_edit_add_picture))
            }
        }
    }
}

/** The names the credits print besides the person's own, each in a field with Remove, then the field that adds one. */
@Composable
internal fun OtherNames(
    names: List<BridgeOtherName>,
    onRename: (String, String) -> Unit,
    onRemove: (String) -> Unit,
    adding: String,
    onAddingChange: (String) -> Unit,
    onAdd: () -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        modifier = Modifier.countsLayout("OtherNames"),
    ) {
        names.forEach { name ->
            NameRow {
                Box(modifier = Modifier.weight(1f)) {
                    AndroidTextField(
                        value = name.name,
                        onValueChange = { onRename(name.key, it) },
                        label = stringResource(R.string.person_edit_other_name),
                    )
                }
                AndroidButton(onClick = { onRemove(name.key) }, kind = ButtonKind.TEXT) {
                    Text(stringResource(R.string.person_edit_remove))
                }
            }
        }
        NameRow {
            Box(modifier = Modifier.weight(1f)) {
                AndroidTextField(
                    value = adding,
                    onValueChange = onAddingChange,
                    label = stringResource(R.string.person_edit_another_name),
                )
            }
            AndroidButton(onClick = onAdd, kind = ButtonKind.TEXT, enabled = adding.isNotBlank()) {
                Text(stringResource(R.string.person_edit_add_name))
            }
        }
    }
}

/** The catalog records the person links, each a chip that opens its catalog page, and why a wrong link stays. */
@Composable
internal fun LinkedRecords(
    records: List<BridgeLinkedRecord>,
    unlinked: List<BridgeLookupCatalog>,
    onLink: (BridgeLookupCatalog) -> Unit,
) {
    val uriHandler = LocalUriHandler.current
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.countsLayout("LinkedRecords"),
    ) {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            records.forEach { record ->
                Row(
                    modifier =
                        Modifier
                            .clip(RoundedCornerShape(ThemeRadius.chip))
                            .background(BaeTheme.surfaces.well)
                            .clickable(role = Role.Button) { uriHandler.openUri(record.url) }
                            .padding(
                                start = ThemeSpace.fieldInset,
                                end = ThemeSpace.related,
                                top = ThemeSpace.compact,
                                bottom = ThemeSpace.compact,
                            ),
                    horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                    verticalAlignment = Alignment.Bottom,
                ) {
                    Text(text = record.catalog.catalogName(), style = ThemeText.heading.style)
                    Text(text = record.recordId, style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary)
                    Text(text = "↗", style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary)
                }
            }
            unlinked.forEach { catalog ->
                Text(
                    text = stringResource(R.string.person_edit_link_catalog, catalog.catalogName()),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.clickable(role = Role.Button) { onLink(catalog) },
                )
            }
        }
        Text(
            text = stringResource(R.string.person_edit_link_fix),
            style = ThemeText.detail.style,
            color = BaeTheme.colors.textTertiary,
        )
    }
}

/** A catalog's name. */
@Composable
internal fun BridgeLookupCatalog.catalogName(): String =
    stringResource(
        when (this) {
            BridgeLookupCatalog.MUSIC_BRAINZ -> R.string.site_musicbrainz
            BridgeLookupCatalog.DISCOGS -> R.string.site_discogs
        },
    )

/** A field with the button at its end. */
@Composable
private fun NameRow(content: @Composable RowScope.() -> Unit) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        verticalAlignment = Alignment.CenterVertically,
        content = content,
        modifier = Modifier.countsLayout("NameRow"),
    )
}
