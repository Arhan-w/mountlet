package io.github.arhanw.mountlet

import android.app.AlertDialog
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.CheckBox
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import java.util.concurrent.Executors

/**
 * mountlet v2.0.0 for Android — Apple-HIG inspired zero-bloat cloud drive manager
 * with all 47 free providers, live WebDAV browser, and Android SAF Files app mounting.
 */
class MainActivity : AppCompatActivity() {

    private val io = Executors.newSingleThreadExecutor()
    private var activeTab = "overview"
    private var selectedCat = "all"
    private var searchQuery = ""

    private lateinit var bodyContainer: LinearLayout
    private lateinit var navButtons: Map<String, TextView>

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(c(R.color.ml_bg_grouped))
        }

        val scroll = ScrollView(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f
            )
            bodyContainer = LinearLayout(this@MainActivity).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(18), dp(22), dp(18), dp(24))
            }
            addView(bodyContainer)
        }
        root.addView(scroll)

        // Sleek floating bottom navigation bar
        val navBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            background = GradientDrawable().apply {
                setColor(c(R.color.ml_bg_cell))
                setStroke(dp(1), c(R.color.ml_separator))
            }
            setPadding(dp(8), dp(10), dp(8), dp(12))
        }

        val tabs = listOf(
            "overview" to "Overview",
            "drives" to "Drives",
            "providers" to "Providers",
            "settings" to "Settings",
        )
        val map = mutableMapOf<String, TextView>()
        for ((key, title) in tabs) {
            val tv = TextView(this).apply {
                text = title
                gravity = Gravity.CENTER
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
                typeface = Typeface.DEFAULT_BOLD
                setPadding(dp(8), dp(10), dp(8), dp(10))
                layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
                setOnClickListener { switchTab(key) }
            }
            map[key] = tv
            navBar.addView(tv)
        }
        navButtons = map
        root.addView(navBar)

        setContentView(root)
        switchTab("overview")
    }

    private fun switchTab(tab: String) {
        activeTab = tab
        for ((k, tv) in navButtons) {
            if (k == tab) {
                tv.setTextColor(Color.WHITE)
                tv.background = GradientDrawable().apply {
                    cornerRadius = dp(12).toFloat()
                    setColor(c(R.color.ml_accent))
                }
            } else {
                tv.setTextColor(c(R.color.ml_label_2))
                tv.background = null
            }
        }
        when (tab) {
            "overview" -> renderOverview()
            "drives" -> renderDrives()
            "providers" -> renderProviders()
            "settings" -> renderSettings()
        }
    }

    private fun renderOverview() {
        val drives = DriveStore.load(this)
        bodyContainer.removeAllViews()

        // Header
        bodyContainer.addView(titleRow("mountlet", "Add Drive") { openDriveSheet(ProviderRegistry.ALL.first(), null) })
        bodyContainer.addView(subtitle("Free cloud storage & SAF drive mounting · v2.0.0"))

        // Hero card with crisp mountlet logo
        val hero = card().apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        hero.addView(ImageView(this).apply {
            setImageResource(R.drawable.ic_mountlet_logo)
            layoutParams = LinearLayout.LayoutParams(dp(56), dp(56))
        })
        hero.addView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), 0, 0, 0)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            addView(boldText("All 47 providers · Free Forever", 16f))
            addView(mutedText("Exposed directly to Android's Files app via Storage Access Framework.", 13f))
        })
        bodyContainer.addView(hero)

        // Stats row
        val statsRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            val lp = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT)
            lp.bottomMargin = dp(12)
            layoutParams = lp
        }
        statsRow.addView(statCard("DRIVES", drives.size.toString(), "Unlimited", 0, dp(6)))
        statsRow.addView(statCard("PROVIDERS", "47", "All free", dp(6), 0))
        bodyContainer.addView(statsRow)

        val quickCard = card()
        quickCard.addView(boldText("System Files Integration", 15f))
        quickCard.addView(mutedText("Every drive you add appears in Android's Files picker with the mountlet logo.", 13f))
        val btnRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, dp(12), 0, 0)
        }
        btnRow.addView(primaryButton("Open Files App") { openSystemFiles() })
        btnRow.addView(View(this).apply { layoutParams = LinearLayout.LayoutParams(dp(8), 1) })
        btnRow.addView(secondaryButton("Browse Providers") { switchTab("providers") })
        quickCard.addView(btnRow)
        bodyContainer.addView(quickCard)
    }

    private fun renderDrives() {
        val drives = DriveStore.load(this)
        bodyContainer.removeAllViews()
        bodyContainer.addView(titleRow("Drives", "Add Drive") { openDriveSheet(ProviderRegistry.ALL.first(), null) })
        bodyContainer.addView(subtitle("${drives.size} configured · Unlimited writable mounts free"))

        if (drives.isEmpty()) {
            val empty = card().apply {
                gravity = Gravity.CENTER
                setPadding(dp(24), dp(36), dp(24), dp(36))
            }
            empty.addView(ImageView(this).apply {
                setImageResource(R.drawable.ic_mountlet_logo)
                layoutParams = LinearLayout.LayoutParams(dp(56), dp(56))
            })
            empty.addView(boldText("No drives added yet", 17f).apply { setPadding(0, dp(12), 0, dp(4)) })
            empty.addView(mutedText("Pick any of the 47 cloud providers to mount it in Android.", 13f))
            empty.addView(View(this).apply { layoutParams = LinearLayout.LayoutParams(1, dp(14)) })
            empty.addView(primaryButton("Browse 47 Providers") { switchTab("providers") })
            bodyContainer.addView(empty)
            return
        }

        for (d in drives) {
            val prov = ProviderRegistry.find(d.providerId)
            val isDav = prov?.protocol == "webdav" || prov?.protocol == "lsaf-webdav"
            val cView = card()
            val top = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
            }
            if (d.logoOnDrive) {
                top.addView(ImageView(this).apply {
                    setImageResource(R.drawable.ic_mountlet_logo)
                    layoutParams = LinearLayout.LayoutParams(dp(44), dp(44))
                })
            }
            top.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(if (d.logoOnDrive) dp(12) else 0, 0, 0, 0)
                layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
                addView(boldText(d.label.ifBlank { d.id }, 16f))
                addView(mutedText("${prov?.name ?: d.providerId} · ${if (d.readOnly) "Read-Only" else "RW Free"}", 12f))
                addView(mutedText(d.endpoint, 11f))
            })
            cView.addView(top)

            val actions = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, dp(12), 0, 0)
            }
            if (isDav) {
                actions.addView(primaryButton("Browse") {
                    startActivity(Intent(this, FileBrowserActivity::class.java).putExtra("drive_id", d.id))
                })
                actions.addView(View(this).apply { layoutParams = LinearLayout.LayoutParams(dp(6), 1) })
            }
            actions.addView(secondaryButton("Test") { testDrive(d) })
            actions.addView(View(this).apply { layoutParams = LinearLayout.LayoutParams(dp(6), 1) })
            actions.addView(secondaryButton("Edit") {
                openDriveSheet(prov ?: ProviderRegistry.ALL.first(), d)
            })
            actions.addView(View(this).apply { layoutParams = LinearLayout.LayoutParams(dp(6), 1) })
            actions.addView(dangerButton("Remove") {
                DriveStore.remove(this, d.id)
                Toast.makeText(this, "Removed ${d.id}", Toast.LENGTH_SHORT).show()
                renderDrives()
            })
            cView.addView(HorizontalScrollView(this).apply {
                isHorizontalScrollBarEnabled = false
                addView(actions)
            })
            bodyContainer.addView(cView)
        }
    }

    private fun renderProviders() {
        bodyContainer.removeAllViews()
        bodyContainer.addView(titleRow("Providers (47)", null, null))
        bodyContainer.addView(subtitle("All cloud, enterprise, S3 & NAS providers unlocked free."))

        val searchBox = EditText(this).apply {
            hint = "Search 47 providers (e.g. Google Drive, R2, LSAF)..."
            setText(searchQuery)
            setTextColor(c(R.color.ml_label))
            setHintTextColor(c(R.color.ml_label_2))
            setSingleLine(true)
            setPadding(dp(14), dp(10), dp(14), dp(10))
            background = GradientDrawable().apply {
                cornerRadius = dp(12).toFloat()
                setColor(c(R.color.ml_bg_cell))
                setStroke(dp(1), c(R.color.ml_separator))
            }
            val lp = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT)
            lp.bottomMargin = dp(10)
            layoutParams = lp
        }
        val listHost = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

        fun fillList() {
            listHost.removeAllViews()
            val items = ProviderRegistry.filter(selectedCat, searchQuery)
            for (p in items) {
                val pCard = card()
                pCard.addView(boldText(p.name, 15f))
                pCard.addView(mutedText("${p.categoryLabel} · ${p.protocol} · Free", 12f))
                pCard.addView(mutedText(p.notes, 13f).apply { setPadding(0, dp(4), 0, dp(10)) })
                pCard.addView(secondaryButton("Add ${p.name}") { openDriveSheet(p, null) })
                listHost.addView(pCard)
            }
        }

        searchBox.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
            override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
            override fun afterTextChanged(s: Editable?) {
                searchQuery = s?.toString() ?: ""
                fillList()
            }
        })
        bodyContainer.addView(searchBox)

        val cats = listOf(
            "all" to "All",
            "personal" to "Personal",
            "enterprise" to "Enterprise",
            "s3-object" to "S3 / Object",
            "protocol" to "Protocols",
        )
        val chipRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 0, 0, dp(12))
        }
        for ((key, lbl) in cats) {
            val active = selectedCat == key
            val b = Button(this).apply {
                text = lbl
                isAllCaps = false
                setTextColor(if (active) Color.WHITE else c(R.color.ml_label))
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
                background = GradientDrawable().apply {
                    cornerRadius = dp(10).toFloat()
                    setColor(if (active) c(R.color.ml_accent) else c(R.color.ml_fill_2))
                }
                val lp = LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(36))
                lp.marginEnd = dp(6)
                layoutParams = lp
                setOnClickListener {
                    selectedCat = key
                    renderProviders()
                }
            }
            chipRow.addView(b)
        }
        bodyContainer.addView(HorizontalScrollView(this).apply {
            isHorizontalScrollBarEnabled = false
            addView(chipRow)
        })
        bodyContainer.addView(listHost)
        fillList()
    }

    private fun renderSettings() {
        bodyContainer.removeAllViews()
        bodyContainer.addView(titleRow("Settings", null, null))
        bodyContainer.addView(subtitle("Drive logo, SAF integration & appearance"))

        val logoCard = card().apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        logoCard.addView(ImageView(this).apply {
            setImageResource(R.drawable.ic_mountlet_logo)
            layoutParams = LinearLayout.LayoutParams(dp(56), dp(56))
        })
        logoCard.addView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), 0, 0, 0)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            addView(boldText("mountlet Logo on Drives", 16f))
            addView(mutedText("Applied to Android Files app roots via SAF and adaptive app icon.", 13f))
        })
        bodyContainer.addView(logoCard)

        val info = card()
        info.addView(boldText("How Android Mounting Works", 15f))
        info.addView(mutedText("WebDAV drives (Nextcloud, pCloud, Box, Yandex, Mail.ru, Koofr, OpenDrive, DirectCloud, SAS LSAF) browse and stream directly via native HTTP/HTTPS PROPFIND and appear inside Android's Files app via DocumentsProvider.", 13f))
        info.addView(mutedText("Light / Dark appearance automatically follows your Android system setting.", 13f).apply { setPadding(0, dp(8), 0, 0) })
        bodyContainer.addView(info)

        val ver = card()
        ver.addView(boldText("mountlet v2.0.0", 15f))
        ver.addView(mutedText("Open Source · MIT License · Zero subscriptions · github.com/Arhan-w/mountlet", 13f))
        bodyContainer.addView(ver)
    }

    private fun openDriveSheet(provider: ProviderSpec, existing: DriveRecord?) {
        val form = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(14), dp(20), dp(8))
        }
        val idField = input("Drive ID", existing?.id ?: DriveStore.uniqueId(this, provider.id)).apply {
            isEnabled = existing == null
        }
        val labelField = input("Label", existing?.label ?: provider.name)
        val endpointField = input("Endpoint URL", existing?.endpoint ?: provider.defaultEndpoint)
        val userField = input("Username / Account (optional)", existing?.username ?: "")
        val passField = input("Password / App Password (optional)", existing?.password ?: "").apply {
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
        }
        val bucketField = input("Bucket (S3 / Object)", existing?.bucket ?: "")
        val roCheck = CheckBox(this).apply {
            text = "Read-only (off = Read/Write free)"
            isChecked = existing?.readOnly ?: false
        }
        val logoCheck = CheckBox(this).apply {
            text = "Show mountlet logo on drive"
            isChecked = existing?.logoOnDrive ?: true
        }
        listOf(idField, labelField, endpointField, userField, passField, bucketField, roCheck, logoCheck)
            .forEach { form.addView(it) }

        AlertDialog.Builder(this)
            .setTitle(if (existing == null) "Add ${provider.name}" else "Edit ${existing.id}")
            .setView(ScrollView(this).apply { addView(form) })
            .setPositiveButton(if (existing == null) "Save Drive" else "Update Drive") { _, _ ->
                val id = idField.text.toString().trim().ifBlank { DriveStore.uniqueId(this, provider.id) }
                val rec = DriveRecord(
                    id = id,
                    label = labelField.text.toString().trim().ifBlank { provider.name },
                    providerId = existing?.providerId ?: provider.id,
                    endpoint = endpointField.text.toString().trim().ifBlank { provider.defaultEndpoint },
                    bucket = bucketField.text.toString().trim(),
                    username = userField.text.toString().trim(),
                    password = passField.text.toString(),
                    readOnly = roCheck.isChecked,
                    logoOnDrive = logoCheck.isChecked,
                )
                DriveStore.upsert(this, rec)
                Toast.makeText(this, "Saved ${rec.label}", Toast.LENGTH_SHORT).show()
                switchTab("drives")
            }
            .setNegativeButton("Cancel", null)
            .show()
    }

    private fun testDrive(d: DriveRecord) {
        val prov = ProviderRegistry.find(d.providerId)
        val isDav = prov?.protocol == "webdav" || prov?.protocol == "lsaf-webdav"
        if (!isDav) {
            Toast.makeText(this, "${prov?.name ?: d.providerId} saved — ready for sync/mount configuration.", Toast.LENGTH_SHORT).show()
            return
        }
        io.execute {
            val (ok, msg) = WebDavClient.probe(d)
            runOnUiThread {
                Toast.makeText(this, (if (ok) "OK: " else "Error: ") + msg, Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun openSystemFiles() {
        runCatching {
            val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "*/*"
            }
            startActivity(intent)
        }.onFailure {
            Toast.makeText(this, "No system Files app found", Toast.LENGTH_SHORT).show()
        }
    }

    // --- UI helper builders ---
    private fun titleRow(title: String, actionText: String?, onAction: (() -> Unit)?): View {
        return LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(TextView(this@MainActivity).apply {
                text = title
                setTextColor(c(R.color.ml_label))
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 28f)
                typeface = Typeface.DEFAULT_BOLD
                layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            })
            if (actionText != null && onAction != null) {
                addView(primaryButton(actionText, onAction))
            }
        }
    }

    private fun subtitle(text: String) = mutedText(text, 14f).apply {
        setPadding(0, dp(2), 0, dp(16))
    }

    private fun card() = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(16), dp(16), dp(16), dp(16))
        background = GradientDrawable().apply {
            cornerRadius = dp(20).toFloat()
            setColor(c(R.color.ml_bg_cell))
        }
        val lp = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT
        )
        lp.bottomMargin = dp(12)
        layoutParams = lp
    }

    private fun statCard(label: String, value: String, note: String, startM: Int, endM: Int): View {
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), dp(14), dp(14), dp(14))
            background = GradientDrawable().apply {
                cornerRadius = dp(18).toFloat()
                setColor(c(R.color.ml_bg_cell))
            }
            val lp = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            lp.marginStart = startM
            lp.marginEnd = endM
            layoutParams = lp
            addView(mutedText(label, 11f).apply { typeface = Typeface.DEFAULT_BOLD })
            addView(boldText(value, 24f).apply { setPadding(0, dp(2), 0, dp(2)) })
            addView(mutedText(note, 12f))
        }
    }

    private fun input(hintText: String, value: String) = EditText(this).apply {
        hint = hintText
        setText(value)
        setSingleLine(true)
        val lp = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT
        )
        lp.bottomMargin = dp(8)
        layoutParams = lp
    }

    private fun boldText(s: String, sp: Float) = TextView(this).apply {
        text = s
        setTextColor(c(R.color.ml_label))
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        typeface = Typeface.DEFAULT_BOLD
    }

    private fun mutedText(s: String, sp: Float) = TextView(this).apply {
        text = s
        setTextColor(c(R.color.ml_label_2))
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
    }

    private fun primaryButton(label: String, onClick: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        setTextColor(Color.WHITE)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
        background = GradientDrawable().apply {
            cornerRadius = dp(12).toFloat()
            setColor(c(R.color.ml_accent))
        }
        setPadding(dp(14), dp(4), dp(14), dp(4))
        setOnClickListener { onClick() }
    }

    private fun secondaryButton(label: String, onClick: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        setTextColor(c(R.color.ml_label))
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
        background = GradientDrawable().apply {
            cornerRadius = dp(12).toFloat()
            setColor(c(R.color.ml_fill_2))
        }
        setPadding(dp(14), dp(4), dp(14), dp(4))
        setOnClickListener { onClick() }
    }

    private fun dangerButton(label: String, onClick: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        setTextColor(Color.WHITE)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
        background = GradientDrawable().apply {
            cornerRadius = dp(12).toFloat()
            setColor(c(R.color.ml_red_fill))
        }
        setPadding(dp(14), dp(4), dp(14), dp(4))
        setOnClickListener { onClick() }
    }

    private fun c(res: Int) = ContextCompat.getColor(this, res)
    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
}
