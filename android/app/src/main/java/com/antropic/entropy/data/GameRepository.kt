package com.antropic.entropy.data

import android.content.ContentValues
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import java.io.File
import java.io.FileOutputStream

class GameRepository(private val context: Context) {
    private val database = EntropyDatabase(context)
    private val packageManager = context.packageManager

    @Synchronized
    fun scanInstalled(): List<ScannedPackage> {
        val covers = File(context.filesDir, "covers").apply { mkdirs() }
        val result = mutableListOf<ScannedPackage>()
        val apps = packageManager.getInstalledApplications(PackageManager.GET_META_DATA)
        for (info in apps) {
            if (info.packageName == context.packageName) continue
            val isGame = info.category == ApplicationInfo.CATEGORY_GAME ||
                (info.flags and ApplicationInfo.FLAG_IS_GAME) != 0
            if (!isGame) continue
            if (packageManager.getLaunchIntentForPackage(info.packageName) == null) continue

            val label = packageManager.getApplicationLabel(info).toString()
            val version = runCatching {
                packageManager.getPackageInfo(info.packageName, 0).versionName
            }.getOrNull()
            val iconPath = runCatching {
                val icon = info.loadIcon(packageManager)
                val bitmap = Bitmap.createBitmap(256, 256, Bitmap.Config.ARGB_8888)
                val canvas = Canvas(bitmap)
                icon.setBounds(0, 0, 256, 256)
                icon.draw(canvas)
                val file = File(covers, "${info.packageName}.png")
                FileOutputStream(file).use { stream ->
                    bitmap.compress(Bitmap.CompressFormat.PNG, 100, stream)
                }
                file.absolutePath
            }.getOrNull()

            result += ScannedPackage(
                packageName = info.packageName,
                title = label,
                version = version,
                iconPath = iconPath,
            )
        }
        return result.sortedBy { it.title.lowercase() }
    }

    @Synchronized
    fun upsertScan(packages: List<ScannedPackage>, now: Long) {
        val db = database.writableDatabase
        db.beginTransaction()
        try {
            db.execSQL("UPDATE games SET installed = 0")
            for (item in packages) {
                val metadata = ContentValues().apply {
                    put("title", item.title)
                    put("version", item.version)
                    put("installed", 1)
                    put("icon_path", item.iconPath)
                    put("last_seen", now)
                }
                val updated = db.update(
                    "games",
                    metadata,
                    "package_name = ?",
                    arrayOf(item.packageName),
                )
                if (updated == 0) {
                    val created = ContentValues(metadata).apply {
                        put("package_name", item.packageName)
                        put("total_sec", 0)
                        put("session_count", 0)
                        put("added_at", now)
                    }
                    db.insertOrThrow("games", null, created)
                }
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
    }

    @Synchronized
    fun games(): List<GameRecord> {
        val result = mutableListOf<GameRecord>()
        database.readableDatabase.query(
            "games",
            arrayOf(
                "package_name", "title", "version", "installed", "icon_path",
                "total_sec", "session_count", "last_played", "added_at", "hidden",
            ),
            null,
            null,
            null,
            null,
            "installed DESC, title COLLATE NOCASE ASC",
        ).use { cursor ->
            while (cursor.moveToNext()) {
                result += GameRecord(
                    packageName = cursor.getString(0),
                    title = cursor.getString(1),
                    version = cursor.getString(2),
                    installed = cursor.getInt(3) == 1,
                    iconPath = cursor.getString(4),
                    totalSec = cursor.getLong(5),
                    sessionCount = cursor.getInt(6),
                    lastPlayed = if (cursor.isNull(7)) null else cursor.getLong(7),
                    addedAt = cursor.getLong(8),
                    hidden = cursor.getInt(9) == 1,
                )
            }
        }
        return result
    }

    @Synchronized
    fun game(packageName: String): GameRecord? =
        games().firstOrNull { it.packageName == packageName }

    @Synchronized
    fun setHidden(packageName: String, hidden: Boolean) {
        val values = ContentValues().apply {
            put("hidden", if (hidden) 1 else 0)
        }
        database.writableDatabase.update(
            "games",
            values,
            "package_name = ?",
            arrayOf(packageName),
        )
    }

    @Synchronized
    fun sessions(packageName: String, limit: Int = 10): List<SessionRecord> {
        val result = mutableListOf<SessionRecord>()
        database.readableDatabase.query(
            "sessions",
            arrayOf("id", "package_name", "started_at", "ended_at", "duration_sec"),
            "package_name = ?",
            arrayOf(packageName),
            null,
            null,
            "started_at DESC",
            limit.toString(),
        ).use { cursor ->
            while (cursor.moveToNext()) {
                result += SessionRecord(
                    id = cursor.getLong(0),
                    packageName = cursor.getString(1),
                    startedAt = cursor.getLong(2),
                    endedAt = cursor.getLong(3),
                    durationSec = cursor.getLong(4),
                )
            }
        }
        return result
    }

    @Synchronized
    fun insertSessions(sessions: List<SessionDraft>): Int {
        if (sessions.isEmpty()) return 0
        val db = database.writableDatabase
        var inserted = 0
        db.beginTransaction()
        try {
            for (session in sessions) {
                val values = ContentValues().apply {
                    put("package_name", session.packageName)
                    put("started_at", session.startedAt)
                    put("ended_at", session.endedAt)
                    put("duration_sec", session.durationSec)
                }
                val id = db.insertWithOnConflict(
                    "sessions",
                    null,
                    values,
                    android.database.sqlite.SQLiteDatabase.CONFLICT_IGNORE,
                )
                if (id != -1L) {
                    db.execSQL(
                        """
                        UPDATE games
                        SET total_sec = total_sec + ?,
                            session_count = session_count + 1,
                            last_played = MAX(COALESCE(last_played, 0), ?)
                        WHERE package_name = ?
                        """.trimIndent(),
                        arrayOf(session.durationSec, session.endedAt, session.packageName),
                    )
                    inserted += 1
                }
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return inserted
    }

    @Synchronized
    fun knownPackages(): Set<String> {
        val result = mutableSetOf<String>()
        database.readableDatabase.rawQuery("SELECT package_name FROM games", null).use { cursor ->
            while (cursor.moveToNext()) result += cursor.getString(0)
        }
        return result
    }

    @Synchronized
    fun stats(): StatsSummary {
        val games = games()
        val installed = games.count { it.installed }
        val total = games.sumOf { it.totalSec }
        val sessions = games.sumOf { it.sessionCount }
        val top = games.sortedByDescending { it.totalSec }
            .take(5)
            .map { TopGame(it.packageName, it.title, it.totalSec) }
        val recent = mutableListOf<RecentSession>()
        database.readableDatabase.rawQuery(
            """
            SELECT s.package_name, g.title, s.started_at, s.duration_sec
            FROM sessions s JOIN games g ON g.package_name = s.package_name
            ORDER BY s.started_at DESC LIMIT 8
            """.trimIndent(),
            null,
        ).use { cursor ->
            while (cursor.moveToNext()) {
                recent += RecentSession(
                    packageName = cursor.getString(0),
                    title = cursor.getString(1),
                    startedAt = cursor.getLong(2),
                    durationSec = cursor.getLong(3),
                )
            }
        }
        return StatsSummary(
            totalSec = total,
            gamesInstalled = installed,
            sessionCount = sessions,
            averageSec = if (sessions > 0) total / sessions else 0,
            top = top,
            recent = recent,
        )
    }
}
