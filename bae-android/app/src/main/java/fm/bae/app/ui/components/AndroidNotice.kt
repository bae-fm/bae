package fm.bae.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * A notice's primary button: what to do about the failure. At the right of the
 * title's line, Details first when the notice has both.
 */
class ErrorAction(
    val label: String,
    val enabled: Boolean = true,
    val onClick: () -> Unit,
)

/**
 * Retry for [this] failure, running [onClick]: null when core says making the
 * same call again can't get past it, so the notice offers none. A failure with
 * nothing to show, a cancellation, rules nothing out.
 */
@Composable
fun DisplayError?.retryAction(
    enabled: Boolean = true,
    onClick: () -> Unit,
): ErrorAction? =
    if (this?.offersRetry == false) {
        null
    } else {
        ErrorAction(stringResource(R.string.retry), enabled, onClick)
    }

/** Where a notice's buttons sit in the framed layout. */
enum class NoticeButtons {
    /** On the title's line at the right, centred on it, the words wrapping beside them. */
    INLINE,

    /** On a line of their own under the words, in line with them: for a long button in a narrow place. */
    BELOW,
}

/**
 * A failure as Android's notice draws it: a [tone] notice (danger unless told otherwise) with the
 * tone's glyph and the [error]'s own localized line as its title. A notice never shows the error
 * itself: a Details button opens the causes in a dialog, led by the category's line. Details and
 * [action] sit at the right of the title's line, Details first, or under the words when [buttons]
 * says so. Given [onOpenDetails], the notice has no Details button: tapping it hands the details
 * to the caller, who shows them; the notice is then its title alone, and what to do is the
 * message of what the caller shows. Mirrors the Apple apps' `Notice(error:)`.
 */
@Composable
fun AndroidNotice(
    error: DisplayError,
    modifier: Modifier = Modifier,
    action: ErrorAction? = null,
    tone: StatusTone = StatusTone.DANGER,
    look: NoticeLook = NoticeLook.FILLED,
    onDismiss: (() -> Unit)? = null,
    onOpenDetails: ((ErrorDetails) -> Unit)? = null,
    buttons: NoticeButtons = NoticeButtons.INLINE,
) {
    ErrorNoticeContent(
        title = error.line,
        advice = null,
        details = ErrorDetails.of(error),
        modifier = modifier.countsLayout("AndroidNotice"),
        action = action,
        tone = tone,
        look = look,
        onDismiss = onDismiss,
        onOpenDetails = onOpenDetails,
        buttons = buttons,
    )
}

/**
 * A failure as Android's notice draws it, under the words the app chose: a [tone] notice with the
 * tone's glyph, a [title] for what failed and [advice], what to do about it. [error] is null when
 * core says the failure has nothing to show; otherwise a Details button opens the causes in a
 * dialog, led by the title. The buttons and [onOpenDetails] are as in the overload that takes the
 * error's own line. Mirrors the Apple apps' `Notice(title:advice:error:)`.
 */
@Composable
fun AndroidNotice(
    title: String,
    advice: String?,
    error: DisplayError?,
    modifier: Modifier = Modifier,
    action: ErrorAction? = null,
    tone: StatusTone = StatusTone.DANGER,
    look: NoticeLook = NoticeLook.FILLED,
    onDismiss: (() -> Unit)? = null,
    onOpenDetails: ((ErrorDetails) -> Unit)? = null,
    buttons: NoticeButtons = NoticeButtons.INLINE,
) {
    ErrorNoticeContent(
        title = title,
        advice = advice,
        details = error?.let { ErrorDetails.titled(title, advice, it) },
        modifier = modifier.countsLayout("AndroidNotice"),
        action = action,
        tone = tone,
        look = look,
        onDismiss = onDismiss,
        onOpenDetails = onOpenDetails,
        buttons = buttons,
    )
}

private const val ON_NOTICE_SECONDARY_ALPHA = 0.72f

@Composable
private fun ErrorNoticeContent(
    title: String,
    advice: String?,
    details: ErrorDetails?,
    modifier: Modifier,
    action: ErrorAction?,
    tone: StatusTone,
    look: NoticeLook,
    onDismiss: (() -> Unit)?,
    onOpenDetails: ((ErrorDetails) -> Unit)?,
    buttons: NoticeButtons,
) {
    var detailsShown by rememberSaveable(details) { mutableStateOf(false) }
    val opensDetails = details != null && onOpenDetails != null
    if (look == NoticeLook.CENTERED || look == NoticeLook.STAGE) {
        CenteredNotice(
            title = title,
            advice = advice,
            tone = tone,
            modifier = modifier.countsLayout("ErrorNoticeContent"),
            hasDetails = details != null,
            onDetails = { detailsShown = true },
            action = action,
            stage = look == NoticeLook.STAGE,
        )
    } else {
        FramedNotice(
            title = title,
            advice = if (opensDetails) null else advice,
            hasDetails = details != null && onOpenDetails == null,
            onDetails = { detailsShown = true },
            modifier =
                (
                    if (details != null && onOpenDetails != null) {
                        modifier.clickable { onOpenDetails(details) }
                    } else {
                        modifier
                    }
                ).countsLayout("ErrorNoticeContent"),
            action = action,
            tone = tone,
            look = look,
            onDismiss = onDismiss,
            buttons = buttons,
        )
    }
    if (detailsShown && details != null) {
        ErrorDetailsDialog(details, onDismiss = { detailsShown = false })
    }
}

/**
 * A view that failed whole: in the middle of the space it's given, the title in secondary text,
 * then Details and the action in one row. Under [advice] the title is primary text and the advice
 * sits under it in secondary text.
 */
@Composable
private fun CenteredNotice(
    title: String,
    advice: String?,
    tone: StatusTone,
    modifier: Modifier,
    hasDetails: Boolean,
    onDetails: () -> Unit,
    action: ErrorAction?,
    stage: Boolean,
) {
    Column(
        modifier = modifier.centeredFill(stage).countsLayout("CenteredNotice"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group, Alignment.CenterVertically),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NoticeRing(tone, ThemeText.androidBodyLarge.style.fontSize, muted = true, stage = stage)
            Text(
                text = title,
                style =
                    if (advice == null) {
                        ThemeText.androidBodyLarge.style
                    } else {
                        ThemeText.androidBodyLarge.style.copy(fontWeight = ThemeText.strong.style.fontWeight)
                    },
                color = centeredTitleColor(stage, hasAdvice = advice != null),
                textAlign = TextAlign.Center,
            )
        }
        advice?.let {
            Text(
                text = it,
                style = ThemeText.body.style,
                color = if (stage) BaeTheme.colors.onFillSecondary else MaterialTheme.colorScheme.onSurfaceVariant,
                textAlign = TextAlign.Center,
            )
        }
        // With no button there is no row: an empty one would still take the group gap and lift the words.
        if (hasDetails || action != null) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (hasDetails) {
                    AndroidButton(
                        kind = ButtonKind.TEXT,
                        tone = ButtonTone.NEUTRAL,
                        onClick = onDetails,
                        stage = stage,
                    ) {
                        Text(stringResource(R.string.details))
                    }
                }
                action?.let {
                    AndroidButton(
                        kind = ButtonKind.TONAL,
                        onClick = it.onClick,
                        enabled = it.enabled,
                        stage = stage,
                    ) { Text(it.label) }
                }
            }
        }
    }
}

@Composable
private fun FramedNotice(
    title: String,
    advice: String?,
    hasDetails: Boolean,
    onDetails: () -> Unit,
    modifier: Modifier,
    action: ErrorAction?,
    tone: StatusTone,
    look: NoticeLook,
    onDismiss: (() -> Unit)?,
    buttons: NoticeButtons,
) {
    val hasButtons = hasDetails || action != null
    NoticeFrame(tone = tone, modifier = modifier.countsLayout("FramedNotice"), look = look) {
        val secondary =
            if (look == NoticeLook.QUIET) {
                MaterialTheme.colorScheme.onSurfaceVariant
            } else {
                LocalContentColor.current.copy(alpha = ON_NOTICE_SECONDARY_ALPHA)
            }
        // The top row holds the words, the × and the buttons that fit on that line; the column puts any buttons
        // below the words after the ×.
        Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.line)) {
            Row(
                verticalAlignment = Alignment.Top,
                horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            ) {
                AndroidItem(
                    modifier = Modifier.weight(1f),
                    // The buttons' own 12dp padding overhangs: a label's right edge is the notice's.
                    trail =
                        if (hasButtons && buttons == NoticeButtons.INLINE) {
                            {
                                val overhang = Modifier.overhangingEnd(TEXT_BUTTON_PADDING)
                                NoticeButtonRow(hasDetails, onDetails, action, overhang)
                            }
                        } else {
                            null
                        },
                ) {
                    Text(
                        text = title,
                        style = (if (advice != null) ThemeText.strong else ThemeText.body).style,
                        color = LocalContentColor.current,
                    )
                    advice?.let {
                        Text(
                            text = it,
                            style = ThemeText.body.style,
                            color = secondary,
                        )
                    }
                }
                onDismiss?.let { DismissButton(it, tint = secondary) }
            }
            if (hasButtons && buttons == NoticeButtons.BELOW) {
                // The buttons' own 12dp padding overhangs: a label starts on the words' edge.
                NoticeButtonRow(
                    hasDetails,
                    onDetails,
                    action,
                    Modifier
                        .offset(x = -TEXT_BUTTON_PADDING)
                        .pulledUpBy(top = BELOW_BUTTONS_PULL_TOP, bottom = BELOW_BUTTONS_PULL_BOTTOM),
                )
            }
        }
    }
}

/** How far buttons below a notice's words overhang them: 5.5dp above, 13.5dp under. */
private val BELOW_BUTTONS_PULL_TOP = 5.5.dp
private val BELOW_BUTTONS_PULL_BOTTOM = 13.5.dp

/** A notice's buttons in a row: Details first, plain, then the primary [action], the one in the accent. */
@Composable
private fun NoticeButtonRow(
    hasDetails: Boolean,
    onDetails: () -> Unit,
    action: ErrorAction?,
    modifier: Modifier,
) {
    Row(modifier = modifier.countsLayout("NoticeButtonRow")) {
        if (hasDetails) {
            AndroidButton(onClick = onDetails, kind = ButtonKind.TEXT, tone = ButtonTone.NEUTRAL) {
                Text(stringResource(R.string.details))
            }
        }
        action?.let { ErrorActionButton(it) }
    }
}

/**
 * The × at a notice's right, [ThemeSpace.compact] further from the words than the row's gap.
 */
@Composable
private fun DismissButton(
    onDismiss: () -> Unit,
    tint: Color,
) {
    Box(modifier = Modifier.padding(start = ThemeSpace.compact).countsLayout("DismissButton")) {
        AndroidInlineIconButton(
            SymbolIcons.Close,
            stringResource(R.string.dismiss),
            onDismiss,
            tint = tint,
        )
    }
}

@Composable
private fun ErrorActionButton(action: ErrorAction) {
    AndroidButton(
        onClick = action.onClick,
        kind = ButtonKind.TEXT,
        enabled = action.enabled,
        modifier = Modifier.countsLayout("ErrorActionButton"),
    ) {
        Text(action.label)
    }
}

/** The causes, one a line, in an inset panel with a copy button at its corner. */
@Composable
fun AndroidErrorDetails(
    text: String,
    copyText: String,
    modifier: Modifier = Modifier,
) {
    val copy = rememberCopyText()
    // One traversal group, whose copy button comes after the causes it copies.
    Box(
        modifier =
            modifier
                .fillMaxWidth()
                .semantics { isTraversalGroup = true }
                .background(BaeTheme.colors.insetPanel, RoundedCornerShape(ThemeRadius.field))
                .countsLayout("AndroidErrorDetails"),
    ) {
        SelectionContainer(
            modifier =
                Modifier.padding(
                    start = ThemeSpace.related + ThemeSpace.line,
                    top = ThemeSpace.related,
                    bottom = ThemeSpace.related,
                    end = CAUSES_COPY_INSET,
                ),
        ) {
            Text(text = text, style = ThemeText.mono.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        AndroidIconButton(
            icon = SymbolIcons.ContentCopy,
            contentDescription = stringResource(R.string.copy_details),
            onClick = { copy(copyText) },
            modifier =
                Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = ThemeSpace.related, end = ThemeSpace.related)
                    .size(COPY_BOX)
                    .semantics { traversalIndex = 1f },
            tone = IconTone.MUTED,
            glyph = ThemeIcon.small,
        )
    }
}

/** The copy button's touch box, which its glyph is centred in. */
private val COPY_BOX = 40.dp

/** Room at the panel's right for the copy button. */
private val CAUSES_COPY_INSET = ThemeSpace.page + ThemeSpace.group
