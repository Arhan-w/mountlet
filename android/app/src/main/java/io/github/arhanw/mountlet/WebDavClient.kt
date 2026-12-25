package io.github.arhanw.mountlet

import android.util.Base64
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL

data class DavItem(
    val href: String,
    val name: String,
    val isDir: Boolean,
    val sizeBytes: Long,
)

/** Real zero-dependency WebDAV client (OPTIONS / PROPFIND / GET / DELETE). */
object WebDavClient {
    private const val PROPFIND_BODY =
        """<?xml version="1.0" encoding="utf-8"?><D:propfind xmlns:D="DAV:"><D:prop><D:displayname/><D:getcontentlength/><D:resourcetype/></D:prop></D:propfind>"""

    fun probe(drive: DriveRecord): Pair<Boolean, String> {
        return try {
            val conn = open(drive, drive.endpoint, "OPTIONS")
            val code = conn.responseCode
            val msg = conn.responseMessage ?: ""
            conn.disconnect()
            (code in 200..399 || code == 401) to "HTTP $code $msg"
        } catch (e: Exception) {
            false to (e.message ?: "Connection failed")
        }
    }

    fun list(drive: DriveRecord, targetUrl: String = drive.endpoint): List<DavItem> {
        val url = if (targetUrl.endsWith("/")) targetUrl else "$targetUrl/"
        val conn = open(drive, url, "PROPFIND")
        conn.setRequestProperty("Depth", "1")
        conn.setRequestProperty("Content-Type", "application/xml; charset=utf-8")
        conn.doOutput = true
        conn.outputStream.use { it.write(PROPFIND_BODY.toByteArray(Charsets.UTF_8)) }

        val code = conn.responseCode
        if (code !in 200..299 && code != 207) {
            val msg = conn.responseMessage ?: "error"
            conn.disconnect()
            throw RuntimeException("WebDAV HTTP $code: $msg")
        }
        val xml = conn.inputStream.bufferedReader().use { it.readText() }
        conn.disconnect()

        val all = parseMultistatus(xml)
        val reqPath = runCatching { URL(url).path.trimEnd('/') }.getOrDefault("")
        return all.filter { item ->
            val itemPath = item.href.trimEnd('/')
            itemPath != reqPath && item.name.isNotBlank()
        }.sortedWith(compareByDescending<DavItem> { it.isDir }.thenBy { it.name.lowercase() })
    }

    fun openStream(drive: DriveRecord, url: String): InputStream {
        val conn = open(drive, url, "GET")
        return conn.inputStream
    }

    fun resolveChildUrl(baseUrl: String, href: String): String {
        if (href.startsWith("http://") || href.startsWith("https://")) return href
        val u = URL(baseUrl)
        val prefix = "${u.protocol}://${u.authority}"
        return if (href.startsWith("/")) "$prefix$href" else "${baseUrl.trimEnd('/')}/$href"
    }

    private fun open(drive: DriveRecord, urlStr: String, method: String): HttpURLConnection {
        val conn = URL(urlStr).openConnection() as HttpURLConnection
        conn.requestMethod = method
        conn.connectTimeout = 8000
        conn.readTimeout = 10000
        conn.setRequestProperty("User-Agent", "mountlet-android/2.0")
        if (drive.username.isNotBlank() || drive.password.isNotBlank()) {
            val creds = "${drive.username}:${drive.password}".toByteArray(Charsets.UTF_8)
            val b64 = Base64.encodeToString(creds, Base64.NO_WRAP)
            conn.setRequestProperty("Authorization", "Basic $b64")
        }
        return conn
    }

    fun parseMultistatus(xml: String): List<DavItem> {
        val items = mutableListOf<DavItem>()
        val lower = xml.lowercase()
        var pos = 0
        while (true) {
            val relStart = lower.indexOf("response>", pos)
            if (relStart < 0) break
            val openEnd = relStart + 9
            val closeStart = lower.indexOf("response>", openEnd)
            if (closeStart < 0) break
            val block = xml.substring(openEnd, closeStart)
            val blockL = lower.substring(openEnd, closeStart)

            val href = tagValue(block, blockL, "href") ?: ""
            if (href.isNotBlank()) {
                val rawName = tagValue(block, blockL, "displayname")
                    ?.takeIf { it.isNotBlank() }
                    ?: href.trimEnd('/').substringAfterLast('/').ifBlank { href }
                val size = tagValue(block, blockL, "getcontentlength")?.trim()?.toLongOrNull() ?: 0L
                val isDir = blockL.contains(":collection") || blockL.contains("<collection")
                items.add(DavItem(href, rawName, isDir, size))
            }
            pos = closeStart + 9
        }
        return items
    }

    private fun tagValue(orig: String, lower: String, tag: String): String? {
        val needle = "$tag>"
        val idx = lower.indexOf(needle)
        if (idx < 0) return null
        val start = idx + needle.length
        val end = lower.indexOf("</", start)
        if (end < 0) return null
        return orig.substring(start, end).trim()
    }
}
