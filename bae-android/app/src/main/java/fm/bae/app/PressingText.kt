package fm.bae.app

import android.content.Context
import uniffi.bae_bridge_albums.BridgeFactLine
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_shared.BridgeFactTerm
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeTermLabel
import java.util.Locale

// What a pressing is, worded for the current locale. Core decides which parts
// a line has and in what order, and the record carries them as terms; this
// words each part and joins them, so every catalog's row reads the same shape:
// "Japan · 2×CD" over "Promo · Reissue". Nothing here calls into the bridge,
// so a shot draws it too.

/** The parts, worded and joined with the catalog's list separator. */
fun factLine(
    context: Context,
    terms: List<BridgeFactTerm>,
): String = terms.joinToString(context.coreString("core.audio.list_separator")) { it.text(context) }

/** A line's terms, worded and joined with the separator core gives the line. */
fun BridgeFactLine.text(context: Context): String = terms.joinToString(separator.text(context)) { it.text(context) }

/** A country's name in the current locale, from its ISO 3166-1 code. */
fun countryName(
    context: Context,
    code: String,
): String =
    Locale
        .Builder()
        .setRegion(code)
        .build()
        .getDisplayCountry(context.currentLocale())
        .ifEmpty { code }

fun BridgeTermLabel.text(context: Context): String =
    when (this) {
        is BridgeTermLabel.Localized -> context.coreString(key)
        is BridgeTermLabel.Verbatim -> text
    }

fun BridgeFactTerm.text(context: Context): String =
    when (this) {
        is BridgeFactTerm.Country -> {
            countryName(context, code)
        }

        is BridgeFactTerm.Worded -> {
            label.text(context)
        }

        is BridgeFactTerm.Year -> {
            context.yearText(year)
        }

        is BridgeFactTerm.Labels -> {
            val within = context.coreString("core.label.list_separator")
            labels.joinToString(within) { label ->
                listOfNotNull(label.name, label.catalogNumbers.joinToString(within).ifEmpty { null })
                    .joinToString(" ")
            }
        }

        is BridgeFactTerm.Counted -> {
            context.coreString(
                "core.pressing.media_count",
                mapOf("count" to count.toLong(), "medium" to label.text(context)),
            )
        }
    }

/** What a list of an album's releases calls this one. */
fun BridgeReleaseName.text(context: Context): String =
    when (this) {
        is BridgeReleaseName.Named -> {
            name
        }

        is BridgeReleaseName.Described -> {
            listOfNotNull(year?.let(context::yearText), factLine(context, media).ifEmpty { null })
                .joinToString(" ")
        }

        is BridgeReleaseName.Numbered -> {
            context.coreString("core.release.numbered", mapOf("number" to number))
        }
    }

/**
 * The release's name, and its media where the name does not already say them:
 * a release named by its year and media is not followed by them a second time.
 */
fun BridgeWorkReleaseSummary.metadataText(context: Context): String =
    when (name) {
        is BridgeReleaseName.Described -> {
            name.text(context)
        }

        else -> {
            listOfNotNull(name.text(context), factLine(context, media).ifEmpty { null })
                .joinToString(context.coreString("core.audio.list_separator"))
        }
    }
