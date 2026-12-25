package io.github.arhanw.mountlet

import android.database.Cursor
import android.database.MatrixCursor
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import android.provider.DocumentsProvider
import android.webkit.MimeTypeMap
import java.io.File
import java.io.FileOutputStream

/**
 * Exposes every configured mountlet cloud drive inside Android's system Files app
 * and document pickers via Storage Access Framework (SAF) — zero root required.
 */
class MountletDocumentsProvider : DocumentsProvider() {

    companion object {
        const val AUTHORITY = "io.github.arhanw.mountlet.documents"
        private val DEFAULT_ROOT_PROJECTION = arrayOf(
            Root.COLUMN_ROOT_ID,
            Root.COLUMN_FLAGS,
            Root.COLUMN_TITLE,
            Root.COLUMN_SUMMARY,
            Root.COLUMN_DOCUMENT_ID,
            Root.COLUMN_MIME_TYPES,
            Root.COLUMN_ICON,
        )
        private val DEFAULT_DOC_PROJECTION = arrayOf(
            Document.COLUMN_DOCUMENT_ID,
            Document.COLUMN_DISPLAY_NAME,
            Document.COLUMN_MIME_TYPE,
            Document.COLUMN_FLAGS,
            Document.COLUMN_SIZE,
            Document.COLUMN_LAST_MODIFIED,
        )
    }

    override fun onCreate(): Boolean = true

    override fun queryRoots(projection: Array<out String>?): Cursor {
        val ctx = context ?: return MatrixCursor(projection ?: DEFAULT_ROOT_PROJECTION)
        val cursor = MatrixCursor(projection ?: DEFAULT_ROOT_PROJECTION)
        for (drive in DriveStore.load(ctx)) {
            val prov = ProviderRegistry.find(drive.providerId)
            cursor.newRow().apply {
                add(Root.COLUMN_ROOT_ID, drive.id)
                add(Root.COLUMN_TITLE, drive.label.ifBlank { drive.id })
                add(Root.COLUMN_SUMMARY, prov?.name ?: drive.providerId)
                add(Root.COLUMN_DOCUMENT_ID, "${drive.id}|${drive.endpoint}")
                add(Root.COLUMN_MIME_TYPES, "*/*")
                add(Root.COLUMN_FLAGS, Root.FLAG_SUPPORTS_IS_CHILD)
                add(Root.COLUMN_ICON, R.drawable.ic_mountlet_logo)
            }
        }
        return cursor
    }

    override fun queryDocument(documentId: String, projection: Array<out String>?): Cursor {
        val cursor = MatrixCursor(projection ?: DEFAULT_DOC_PROJECTION)
        val parts = documentId.split("|", limit = 2)
        val url = parts.getOrElse(1) { "" }
        val name = url.trimEnd('/').substringAfterLast('/').ifBlank { parts.firstOrNull() ?: "Drive" }
        cursor.newRow().apply {
            add(Document.COLUMN_DOCUMENT_ID, documentId)
            add(Document.COLUMN_DISPLAY_NAME, name)
            add(Document.COLUMN_MIME_TYPE, Document.MIME_TYPE_DIR)
            add(Document.COLUMN_FLAGS, 0)
            add(Document.COLUMN_SIZE, 0L)
            add(Document.COLUMN_LAST_MODIFIED, System.currentTimeMillis())
        }
        return cursor
    }

    override fun queryChildDocuments(
        parentDocumentId: String,
        projection: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val cursor = MatrixCursor(projection ?: DEFAULT_DOC_PROJECTION)
        val ctx = context ?: return cursor
        val parts = parentDocumentId.split("|", limit = 2)
        if (parts.size < 2) return cursor
        val drive = DriveStore.find(ctx, parts[0]) ?: return cursor
        val prov = ProviderRegistry.find(drive.providerId)
        val isDav = prov?.protocol == "webdav" || prov?.protocol == "lsaf-webdav"
        if (!isDav) return cursor

        runCatching {
            val items = WebDavClient.list(drive, parts[1])
            for (item in items) {
                val childUrl = WebDavClient.resolveChildUrl(parts[1], item.href)
                val mime = if (item.isDir) {
                    Document.MIME_TYPE_DIR
                } else {
                    val ext = item.name.substringAfterLast('.', "").lowercase()
                    MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
                }
                cursor.newRow().apply {
                    add(Document.COLUMN_DOCUMENT_ID, "${drive.id}|$childUrl")
                    add(Document.COLUMN_DISPLAY_NAME, item.name)
                    add(Document.COLUMN_MIME_TYPE, mime)
                    add(Document.COLUMN_FLAGS, 0)
                    add(Document.COLUMN_SIZE, item.sizeBytes)
                    add(Document.COLUMN_LAST_MODIFIED, System.currentTimeMillis())
                }
            }
        }
        return cursor
    }

    override fun openDocument(
        documentId: String,
        mode: String,
        signal: CancellationSignal?,
    ): ParcelFileDescriptor {
        val ctx = context ?: throw IllegalStateException("No context")
        val parts = documentId.split("|", limit = 2)
        val drive = DriveStore.find(ctx, parts[0]) ?: throw IllegalArgumentException("Drive missing")
        val tmp = File.createTempFile("ml_saf_", ".bin", ctx.cacheDir)
        WebDavClient.openStream(drive, parts[1]).use { input ->
            FileOutputStream(tmp).use { output -> input.copyTo(output) }
        }
        return ParcelFileDescriptor.open(tmp, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun isChildDocument(parentDocumentId: String, documentId: String): Boolean {
        val pDrive = parentDocumentId.substringBefore("|")
        val cDrive = documentId.substringBefore("|")
        return pDrive == cDrive
    }
}
