// The sheep and the word as vector drawables, converted at build from the design's own
// files (icon-source.svg and design/system/assets/Logos/bae-word.svg), so each has one
// copy to edit. A drawing the converter can't carry whole fails the build.
//
// Each also gets a floating copy, logo_sheep_float and logo_word_float: an animated vector
// that Android's render thread plays, with the float of the design system's Logo
// (design/system/components/src/shared/35-logo.css). The piece rises by a share of its
// height and back every 6 seconds and tilts 2 degrees each way every 7.3, both eased as a
// cosine, the word 2 seconds behind the sheep and tilted back until its time comes. Its
// drawing has room on every side, a share of its size, so the piece floats inside its own
// bounds; Logo draws it that much larger than the still piece.
//
// Bazel runs main (bazel/android/BUILD.bazel's logo_drawables), and the Gradle build calls
// writeLogoDrawables from its buildSrc, which compiles this file.

package fm.bae.build.logo

import com.android.ide.common.vectordrawable.Svg2Vector
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import javax.xml.transform.TransformerFactory
import javax.xml.transform.dom.DOMSource
import javax.xml.transform.stream.StreamResult
import kotlin.system.exitProcess

/** The room on each side of a floating piece's drawing, as a share of its width or height. */
private const val ROOM = 0.3
private const val RISE_MILLIS = 6000L
private const val TILT_MILLIS = 7300L
private const val TILT_DEGREES = 2.0
private const val ANDROID = "http://schemas.android.com/apk/res/android"

/** Usage: logo_drawables <sheep.svg> <word.svg> <res folder> */
fun main(args: Array<String>) {
    if (args.size != 3) {
        System.err.println("usage: logo_drawables <sheep.svg> <word.svg> <res folder>")
        exitProcess(2)
    }
    writeLogoDrawables(File(args[0]), File(args[1]), File(args[2]))
}

/** Writes [res]/drawable/logo_*.xml from the sheep's and the word's SVG files. */
fun writeLogoDrawables(
    sheep: File,
    word: File,
    res: File,
) {
    val drawable = res.resolve("drawable")
    drawable.deleteRecursively()
    drawable.mkdirs()
    convert(sheep, drawable.resolve("logo_sheep.xml"))
    convert(word, drawable.resolve("logo_word.xml"))
    float(drawable, "logo_sheep", rise = 0.04, delayMillis = 0)
    float(drawable, "logo_word", rise = 0.15, delayMillis = 2000)
}

private fun convert(
    svg: File,
    xml: File,
) {
    val problems = xml.outputStream().use { Svg2Vector.parseSvgToXml(svg.toPath(), it) }
    check(problems.isEmpty()) { "${svg.name} did not convert whole: $problems" }
}

/**
 * Writes [name]_float_drawing, the drawing [name] with room around it and its parts in a group
 * named "float" that turns about the drawing's middle, and [name]_float, the animated vector
 * that floats that group: up by [rise] of the drawing's height, [delayMillis] behind.
 */
private fun float(
    drawable: File,
    name: String,
    rise: Double,
    delayMillis: Long,
) {
    val document =
        DocumentBuilderFactory
            .newInstance()
            .apply { isNamespaceAware = true }
            .newDocumentBuilder()
            .parse(drawable.resolve("$name.xml"))
    val vector = document.documentElement

    fun number(attribute: String) = vector.getAttributeNS(ANDROID, attribute).removeSuffix("dp").toDouble()

    fun set(
        element: Element,
        attribute: String,
        value: Any,
    ) = element.setAttributeNS(ANDROID, "android:$attribute", value.toString())
    val width = number("viewportWidth")
    val height = number("viewportHeight")
    val roomX = width * ROOM
    val roomY = height * ROOM
    val float = document.createElementNS(null, "group")
    set(float, "name", "float")
    set(float, "pivotX", roomX + width / 2)
    set(float, "pivotY", roomY + height / 2)
    val placed = document.createElementNS(null, "group")
    set(placed, "translateX", roomX)
    set(placed, "translateY", roomY)
    while (vector.hasChildNodes()) placed.appendChild(vector.firstChild)
    float.appendChild(placed)
    vector.appendChild(float)
    set(vector, "viewportWidth", width + 2 * roomX)
    set(vector, "viewportHeight", height + 2 * roomY)
    set(vector, "width", "${number("width") * (1 + 2 * ROOM)}dp")
    set(vector, "height", "${number("height") * (1 + 2 * ROOM)}dp")
    TransformerFactory
        .newInstance()
        .newTransformer()
        .transform(DOMSource(document), StreamResult(drawable.resolve("${name}_float_drawing.xml")))

    fun swing(
        property: String,
        from: Double,
        to: Double,
        millis: Long,
    ) = """
            <objectAnimator
                android:propertyName="$property"
                android:valueFrom="$from"
                android:valueTo="$to"
                android:valueType="floatType"
                android:duration="$millis"
                android:startOffset="$delayMillis"
                android:repeatCount="infinite"
                android:repeatMode="reverse"
                android:interpolator="@android:anim/accelerate_decelerate_interpolator" />"""
    // Until its time comes, a piece behind is tilted back, where its swing starts.
    val waiting =
        if (delayMillis == 0L) {
            ""
        } else {
            """
            <objectAnimator
                android:propertyName="rotation"
                android:valueFrom="${-TILT_DEGREES}"
                android:valueTo="${-TILT_DEGREES}"
                android:valueType="floatType"
                android:duration="$delayMillis" />"""
        }
    drawable.resolve("${name}_float.xml").writeText(
        """<?xml version="1.0" encoding="utf-8"?>
<animated-vector xmlns:android="$ANDROID"
    xmlns:aapt="http://schemas.android.com/aapt"
    android:drawable="@drawable/${name}_float_drawing">
    <target android:name="float">
        <aapt:attr name="android:animation">
            <set android:ordering="together">""" +
            swing("translateY", 0.0, -rise * height, RISE_MILLIS / 2) +
            waiting +
            swing("rotation", -TILT_DEGREES, TILT_DEGREES, TILT_MILLIS / 2) +
            """
            </set>
        </aapt:attr>
    </target>
</animated-vector>
""",
    )
}
