package io.github.arhanw.mountlet

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

data class DriveRecord(
    val id: String,
    val label: String,
    val providerId: String,
    val endpoint: String,
    val bucket: String = "",
    val region: String = "us-east-1",
    val username: String = "",
    val password: String = "",
    val readOnly: Boolean = false,
    val logoOnDrive: Boolean = true,
) {
    fun toJson(): JSONObject = JSONObject().apply {
        put("id", id)
        put("label", label)
        put("providerId", providerId)
        put("endpoint", endpoint)
        put("bucket", bucket)
        put("region", region)
        put("username", username)
        put("password", password)
        put("readOnly", readOnly)
        put("logoOnDrive", logoOnDrive)
    }

    companion object {
        fun fromJson(o: JSONObject): DriveRecord = DriveRecord(
            id = o.optString("id"),
            label = o.optString("label"),
            providerId = o.optString("providerId", "webdav"),
            endpoint = o.optString("endpoint"),
            bucket = o.optString("bucket"),
            region = o.optString("region", "us-east-1"),
            username = o.optString("username"),
            password = o.optString("password"),
            readOnly = o.optBoolean("readOnly", false),
            logoOnDrive = o.optBoolean("logoOnDrive", true),
        )
    }
}

/** Unlimited persistent local drive store (zero subscriptions). */
object DriveStore {
    private const val PREFS = "mountlet_drives"
    private const val KEY = "items"

    fun load(context: Context): MutableList<DriveRecord> {
        val raw = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(KEY, "[]") ?: "[]"
        val out = mutableListOf<DriveRecord>()
        try {
            val arr = JSONArray(raw)
            for (i in 0 until arr.length()) {
                out.add(DriveRecord.fromJson(arr.getJSONObject(i)))
            }
        } catch (_: Exception) {
        }
        return out
    }

    fun save(context: Context, list: List<DriveRecord>) {
        val arr = JSONArray()
        list.forEach { arr.put(it.toJson()) }
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY, arr.toString())
            .apply()
    }

    fun upsert(context: Context, record: DriveRecord) {
        val list = load(context)
        val idx = list.indexOfFirst { it.id == record.id }
        if (idx >= 0) list[idx] = record else list.add(record)
        save(context, list)
    }

    fun remove(context: Context, id: String) {
        val list = load(context)
        list.removeAll { it.id == id }
        save(context, list)
    }

    fun find(context: Context, id: String): DriveRecord? = load(context).firstOrNull { it.id == id }

    fun uniqueId(context: Context, base: String): String {
        val used = load(context).map { it.id }.toSet()
        if (base !in used) return base
        var n = 2
        while ("$base-$n" in used) n++
        return "$base-$n"
    }
}
