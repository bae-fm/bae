package fm.bae.app

import java.io.InputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.net.SocketException
import java.net.URLDecoder
import java.util.concurrent.CountDownLatch
import kotlin.concurrent.thread

/**
 * The catalogs as an interaction test answers them: a server on this machine, which the host build sends every outbound
 * request to (bae-app-base's `outbound_http`), whatever host it names. [answers] pairs a part of a request's decoded
 * path and query with what a request holding it is answered; the first pair that fits answers, and a request none fits
 * is answered 404, as a catalog answers for a record it does not have.
 */
class TestCatalogs(
    private val answers: List<Pair<String, CatalogAnswer>>,
) : AutoCloseable {
    private val server = ServerSocket(0, BACKLOG, InetAddress.getByName(HOST))

    @Volatile
    private var gate = CountDownLatch(0)

    /** The server's `http://host:port`. */
    val origin: String get() = "http://$HOST:${server.localPort}"

    init {
        thread(isDaemon = true, name = "test-catalogs") {
            while (true) {
                val request =
                    try {
                        server.accept()
                    } catch (failed: SocketException) {
                        // Closing the server ends the accept, and with it the thread.
                        if (!server.isClosed) throw failed
                        break
                    }
                thread(isDaemon = true, name = "test-catalogs-request") { request.use(::answer) }
            }
        }
    }

    /** Keeps each request that arrives from now on unanswered until [release]. */
    fun hold() {
        gate = CountDownLatch(1)
    }

    /** Answers the requests [hold] kept, and each later one as it arrives. */
    fun release() = gate.countDown()

    override fun close() {
        release()
        server.close()
    }

    private fun answer(socket: Socket) {
        val target = URLDecoder.decode(requestTarget(socket.getInputStream()), "UTF-8")
        gate.await()
        val found = answers.firstOrNull { (part, _) -> part in target }?.second
        val body = found?.body ?: ByteArray(0)
        val head =
            "HTTP/1.1 ${if (found == null) "404 Not Found" else "200 OK"}\r\n" +
                "Content-Type: ${found?.contentType ?: "text/plain"}\r\n" +
                "Content-Length: ${body.size}\r\n" +
                "Connection: close\r\n\r\n"
        socket.getOutputStream().apply {
            write(head.toByteArray())
            write(body)
            flush()
        }
    }

    /** The path and query of the request [input] carries, which is read whole before it is answered. */
    private fun requestTarget(input: InputStream): String {
        val reader = input.bufferedReader(Charsets.ISO_8859_1)
        val requestLine = checkNotNull(reader.readLine()) { "a request with no request line" }
        var length = 0
        while (true) {
            val header = reader.readLine()
            if (header.isNullOrEmpty()) break
            if (header.startsWith("content-length:", ignoreCase = true)) length = header.substringAfter(':').trim().toInt()
        }
        // A body left unread would reset the connection as it closes, losing the answer. Each byte is one char.
        repeat(length) { reader.read() }
        return requestLine.split(" ")[1]
    }

    private companion object {
        const val HOST = "127.0.0.1"
        const val BACKLOG = 50
    }
}

/** What [TestCatalogs] answers one request with. */
class CatalogAnswer(
    val body: ByteArray,
    val contentType: String,
) {
    companion object {
        fun json(body: String) = CatalogAnswer(body.toByteArray(), "application/json")
    }
}
