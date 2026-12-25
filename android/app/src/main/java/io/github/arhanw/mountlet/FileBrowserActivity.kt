package io.github.arhanw.mountlet

import android.graphics.Typeface
import android.os.Bundle
import android.util.TypedValue
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import java.util.concurrent.Executors

/** Built-in cloud file browser for WebDAV / Nextcloud / pCloud / Yandex / Koofr / LSAF. */
class FileBrowserActivity : AppCompatActivity() {

    private val io = Executors.newSingleThreadExecutor()
    private lateinit var drive: DriveRecord
    private lateinit var pathLabel: TextView
    private lateinit var listContainer: LinearLayout
    private val stack = ArrayDeque<String>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val driveId = intent.getStringExtra("drive_id") ?: run { finish(); return }
        drive = DriveStore.find(this, driveId) ?: run { finish(); return }
        stack.addLast(drive.endpoint)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(c(R.color.ml_bg_grouped))
            setPadding(dp(16), dp(20), dp(16), dp(16))
        }

        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val backBtn = pillButton("Back") {
            if (stack.size > 1) {
                stack.removeLast()
                loadCurrent()
            } else {
                finish()
            }
        }
        val title = TextView(this).apply {
            text = drive.label.ifBlank { drive.id }
            setTextColor(c(R.color.ml_label))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 20f)
            typeface = Typeface.DEFAULT_BOLD
            setPadding(dp(12), 0, 0, 0)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        }
        val refreshBtn = pillButton("Refresh") { loadCurrent() }
        header.addView(backBtn)
        header.addView(title)
        header.addView(refreshBtn)
        root.addView(header)

        pathLabel = TextView(this).apply {
            setTextColor(c(R.color.ml_label_2))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
            setPadding(dp(4), dp(8), dp(4), dp(12))
        }
        root.addView(pathLabel)

        listContainer = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        val scroll = ScrollView(this).apply {
            addView(listContainer)
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f
            )
        }
        root.addView(scroll)
        setContentView(root)
        loadCurrent()
    }

    private fun loadCurrent() {
        val currentUrl = stack.last()
        pathLabel.text = currentUrl
        listContainer.removeAllViews()
        listContainer.addView(statusText("Loading remote folder..."))

        io.execute {
            val result = runCatching { WebDavClient.list(drive, currentUrl) }
            runOnUiThread {
                listContainer.removeAllViews()
                result.onSuccess { items ->
                    if (items.isEmpty()) {
                        listContainer.addView(statusText("This folder is empty."))
                        return@onSuccess
                    }
                    for (item in items) {
                        val row = LinearLayout(this).apply {
                            orientation = LinearLayout.VERTICAL
                            setPadding(dp(16), dp(14), dp(16), dp(14))
                            background = roundedCard()
                            val lp = LinearLayout.LayoutParams(
                                LinearLayout.LayoutParams.MATCH_PARENT,
                                LinearLayout.LayoutParams.WRAP_CONTENT
                            )
                            lp.bottomMargin = dp(8)
                            layoutParams = lp
                        }
                        val name = TextView(this).apply {
                            text = (if (item.isDir) "📁  " else "📄  ") + item.name
                            setTextColor(c(R.color.ml_label))
                            setTextSize(TypedValue.COMPLEX_UNIT_SP, 15f)
                            typeface = Typeface.DEFAULT_BOLD
                        }
                        val meta = TextView(this).apply {
                            text = if (item.isDir) "Folder" else formatSize(item.sizeBytes)
                            setTextColor(c(R.color.ml_label_2))
                            setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
                        }
                        row.addView(name)
                        row.addView(meta)
                        row.setOnClickListener {
                            if (item.isDir) {
                                stack.addLast(WebDavClient.resolveChildUrl(currentUrl, item.href))
                                loadCurrent()
                            } else {
                                Toast.makeText(this, "Selected ${item.name} (${formatSize(item.sizeBytes)})", Toast.LENGTH_SHORT).show()
                            }
                        }
                        listContainer.addView(row)
                    }
                }.onFailure { err ->
                    listContainer.addView(statusText("Could not list folder:\n${err.message}"))
                }
            }
        }
    }

    private fun statusText(msg: String) = TextView(this).apply {
        text = msg
        setTextColor(c(R.color.ml_label_2))
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        setPadding(dp(12), dp(24), dp(12), dp(24))
    }

    private fun pillButton(label: String, onClick: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        setTextColor(c(R.color.ml_label))
        background = android.graphics.drawable.GradientDrawable().apply {
            cornerRadius = dp(10).toFloat()
            setColor(c(R.color.ml_fill_2))
        }
        setPadding(dp(14), dp(6), dp(14), dp(6))
        setOnClickListener { onClick() }
    }

    private fun roundedCard() = android.graphics.drawable.GradientDrawable().apply {
        cornerRadius = dp(18).toFloat()
        setColor(c(R.color.ml_bg_cell))
    }

    private fun formatSize(bytes: Long): String = when {
        bytes >= 1024L * 1024 * 1024 -> "%.2f GB".format(bytes / (1024.0 * 1024 * 1024))
        bytes >= 1024L * 1024 -> "%.1f MB".format(bytes / (1024.0 * 1024))
        bytes >= 1024L -> "%.1f KB".format(bytes / 1024.0)
        else -> "$bytes B"
    }

    private fun c(res: Int) = ContextCompat.getColor(this, res)
    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
}
