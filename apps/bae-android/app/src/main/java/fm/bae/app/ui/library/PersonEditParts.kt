package fm.bae.app.ui.library

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.ButtonTone
import fm.bae.app.ui.components.wholeLink
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeOtherName

/** The side of a kept picture's round tile in the editor. */
private val KEPT_TILE = 64.dp

/** The chevron after a source's name: its box, the stroke's distance from the box's edges, and the stroke's width. */
private val CHEVRON_WIDTH = 10.dp
private val CHEVRON_HEIGHT = 6.dp
private val CHEVRON_INSET = 1.dp
private val CHEVRON_STROKE = 1.6.dp

/** A label that opens a section of the editor, in tertiary text. */
@Composable
fun AndroidEditSection(title: String) {
    Text(
        text = title,
        style = ThemeText.detail.style,
        color = BaeTheme.colors.textTertiary,
        modifier = Modifier.countsLayout("AndroidEditSection"),
    )
}

/** The language section above the bio and links, with the selected language. */
@Composable
fun AndroidEditSection(
    languages: List<String>,
    selected: Int,
    onSelect: (Int) -> Unit,
) {
    AndroidSegmentedControl(
        options = languages,
        selected = selected,
        onSelect = onSelect,
        modifier = Modifier.padding(top = ThemeSpace.compact).countsLayout("AndroidEditSection"),
    )
}

/**
 * A field of the editor: its [label], with at the end the pop-up button that names the [source] its value comes from
 * (none while the value has none), over the [value] as text the person cannot type into. The button opens the
 * source menu, which [menu] draws.
 */
@Composable
fun AndroidSourceField(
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
        modifier = modifier.countsLayout("AndroidSourceField"),
    ) {
        Row(
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(text = label, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Box {
                SourceButton(source) { onExpand(true) }
                AndroidMenu(
                    expanded = rememberUpdatedState(expanded),
                    onDismissRequest = { onExpand(false) },
                    shape = SOURCE_MENU_SHAPE,
                    shadowElevation = SOURCE_MENU_ELEVATION,
                    verticalPadding = SOURCE_MENU_PADDING,
                    content = menu,
                )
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
        SourceChevron()
    }
}

/** The pop-up button's chevron, drawn as the board draws it: a 1.6-point stroke with round ends over a 10 by 6 box. */
@Composable
private fun SourceChevron() {
    val color = MaterialTheme.colorScheme.primary
    Canvas(modifier = Modifier.size(CHEVRON_WIDTH, CHEVRON_HEIGHT).countsLayout("SourceChevron")) {
        val inset = CHEVRON_INSET.toPx()
        val path =
            Path().apply {
                moveTo(inset, inset)
                lineTo(size.width / 2, size.height - inset)
                lineTo(size.width - inset, inset)
            }
        drawPath(
            path,
            color,
            style = Stroke(width = CHEVRON_STROKE.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
        )
    }
}

/**
 * The person's kept pictures as round tiles, the main one ringed, with Browse sources… and Add picture… under them.
 */
@Composable
fun AndroidKeptPictures(
    pictures: List<BridgePersonPicture>,
    onBrowse: () -> Unit,
    onAdd: () -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.countsLayout("AndroidKeptPictures"),
    ) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group)) {
            pictures.forEach { PictureTile(it.image, KEPT_TILE, round = true, main = it.isMain, selected = it.isMain) }
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
            AndroidButton(onClick = onBrowse, kind = ButtonKind.TEXT) {
                Text(stringResource(R.string.person_edit_browse_sources))
            }
            AndroidButton(onClick = onAdd, kind = ButtonKind.TEXT) {
                Text(stringResource(R.string.person_edit_add_picture))
            }
        }
    }
}

/** The names the credits print besides the person's own, each in a field with Remove, then the field that adds one. */
@Composable
fun AndroidOtherNames(
    names: List<BridgeOtherName>,
    onRename: (String, String) -> Unit,
    onRemove: (String) -> Unit,
    adding: String,
    onAddingChange: (String) -> Unit,
    onAdd: () -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        modifier = Modifier.countsLayout("AndroidOtherNames"),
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
                AndroidButton(onClick = { onRemove(name.key) }, kind = ButtonKind.TEXT, tone = ButtonTone.DESTRUCTIVE) {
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
fun LinkedRecords(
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
                            .clickable { uriHandler.openUri(record.url) }
                            .wholeLink()
                            .padding(
                                start = ThemeSpace.fieldInset,
                                end = ThemeSpace.related,
                                top = ThemeSpace.compact,
                                bottom = ThemeSpace.compact,
                            ),
                    horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                ) {
                    Text(
                        text = record.catalog.catalogName(),
                        style = ThemeText.heading.style,
                        modifier = Modifier.alignByBaseline(),
                    )
                    Text(
                        text = record.recordId,
                        style = ThemeText.detail.style,
                        color = BaeTheme.colors.textTertiary,
                        modifier = Modifier.alignByBaseline(),
                    )
                    // The arrow only marks the chip as a link, so a screen reader skips it.
                    Text(
                        text = "↗",
                        style = ThemeText.detail.style,
                        color = BaeTheme.colors.textTertiary,
                        modifier = Modifier.alignByBaseline().clearAndSetSemantics {},
                    )
                }
            }
            unlinked.forEach { catalog ->
                Text(
                    text = stringResource(R.string.person_edit_link_catalog, catalog.catalogName()),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.primary,
                    modifier =
                        Modifier
                            .align(
                                Alignment.CenterVertically,
                            ).clickable(role = Role.Button) { onLink(catalog) },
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
