package fm.bae.app.data

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

private const val CONNECT_TIMEOUT_MS = 10_000
private const val READ_TIMEOUT_MS = 20_000
private const val CHUNK = 8 * 1024

/** The most bytes of one source picture the app reads, so a source that sends more cannot fill the phone's memory. */
private const val LARGEST_PICTURE = 16 * 1024 * 1024

/**
 * The bytes of the picture a source shows at [address], which the pictures screen draws and never stores: a Keep
 * hands the address to core, which fetches and keeps its own copy. Fails with an [IOException] when the source cannot
 * be reached, answers with an error, or sends more than the app reads.
 */
internal suspend fun downloadSourcePicture(address: String): ByteArray =
    withContext(Dispatchers.IO) {
        val connection = URL(address).openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = CONNECT_TIMEOUT_MS
            connection.readTimeout = READ_TIMEOUT_MS
            if (connection.responseCode != HttpURLConnection.HTTP_OK) {
                throw IOException("the source answered ${connection.responseCode} for its picture")
            }
            connection.inputStream.use { input ->
                val bytes = ByteArrayOutputStream()
                val chunk = ByteArray(CHUNK)
                while (true) {
                    val read = input.read(chunk)
                    if (read < 0) break
                    if (bytes.size() + read > LARGEST_PICTURE) {
                        throw IOException("a source picture is larger than the app reads")
                    }
                    bytes.write(chunk, 0, read)
                }
                bytes.toByteArray()
            }
        } finally {
            connection.disconnect()
        }
    }
