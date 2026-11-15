package com.antropic.entropy.data

import android.app.AppOpsManager
import android.app.usage.UsageEvents
import android.app.usage.UsageStatsManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Process
import android.provider.Settings

class UsageTracker(private val context: Context) {
    private val prefs = context.getSharedPreferences("entropy", Context.MODE_PRIVATE)

    fun hasAccess(): Boolean {
        val appOps = context.getSystemService(Context.APP_OPS_SERVICE) as AppOpsManager
        val mode = appOps.checkOpNoThrow(
            AppOpsManager.OPSTR_GET_USAGE_STATS,
            Process.myUid(),
            context.packageName,
        )
        return mode == AppOpsManager.MODE_ALLOWED
    }

    fun openSettings() {
        val intent = Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS).apply {
            data = Uri.parse("package:${context.packageName}")
        }
        runCatching { context.startActivity(intent) }
            .onFailure {
                runCatching {
                    context.startActivity(Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS))
                }
            }
    }

    fun markBoundary(now: Long) {
        prefs.edit().putLong(LAST_SYNC, now).apply()
    }

    fun sync(repo: GameRepository, now: Long): Int {
        if (!hasAccess()) return 0
        val last = prefs.getLong(LAST_SYNC, now - WINDOW_MS)
        val from = maxOf(last - MINUTE_MS, now - WINDOW_MS)
        if (from >= now) return 0
        val known = repo.knownPackages()
        if (known.isEmpty()) return 0
        val manager = context.getSystemService(Context.USAGE_STATS_SERVICE) as UsageStatsManager
        val events = mutableListOf<UsageEvent>()
        runCatching {
            val cursor = manager.queryEvents(from, now)
            val event = UsageEvents.Event()
            while (cursor.hasNextEvent()) {
                cursor.getNextEvent(event)
                events += UsageEvent(event.packageName, event.eventType, event.timeStamp)
            }
        }
        val inserted = repo.insertSessions(
            UsageSessionBuilder.build(events, known, now),
        )
        prefs.edit().putLong(LAST_SYNC, now).apply()
        return inserted
    }

    private companion object {
        const val LAST_SYNC = "last_usage_sync"
        const val MINUTE_MS = 60_000L
        const val DAY_MS = 24 * 60 * 60 * 1000L
        const val WINDOW_MS = 7 * DAY_MS
    }
}
