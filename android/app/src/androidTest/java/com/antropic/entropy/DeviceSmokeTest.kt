package com.antropic.entropy

import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.antropic.entropy.data.GameRepository
import com.antropic.entropy.data.UsageTracker
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Device-side data check that does not need an Activity. MIUI blocks
 * background activity starts from instrumentation, so UI tests cannot run
 * on this phone without changing developer settings.
 */
@RunWith(AndroidJUnit4::class)
class DeviceSmokeTest {
    @Test
    fun scansGamesAndChecksUsageAccess() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val repo = GameRepository(context)
        val games = repo.scanInstalled()
        Log.i("EntropySmoke", "games=${games.size}")
        games.forEach { game ->
            val launch = context.packageManager.getLaunchIntentForPackage(game.packageName)
            Log.i(
                "EntropySmoke",
                "game=${game.packageName}|${game.title}|launch=${launch != null}",
            )
        }
        val usage = UsageTracker(context)
        Log.i("EntropySmoke", "usageAccess=${usage.hasAccess()}")
        assertTrue("Usage Access must be enabled", usage.hasAccess())
    }

    @Test
    fun seedLibraryForUiCheck() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val repo = GameRepository(context)
        val now = System.currentTimeMillis()
        val scanned = repo.scanInstalled()
        repo.upsertScan(scanned, now)
        context.getSharedPreferences("entropy", android.content.Context.MODE_PRIVATE)
            .edit()
            .putBoolean("onboarded", true)
            .commit()
        Log.i("EntropySmoke", "seeded=${scanned.size}")
    }

    @Test
    fun printsLibraryAndStats() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val repo = GameRepository(context)
        val games = repo.games()
        val stats = repo.stats()
        Log.i(
            "EntropySmoke",
            "library=${games.size} installed=${games.count { it.installed }} " +
                "totalSec=${stats.totalSec} sessions=${stats.sessionCount}",
        )
        games.forEach { game ->
            Log.i(
                "EntropySmoke",
                "row=${game.packageName}|installed=${game.installed}|" +
                    "total=${game.totalSec}|sessions=${game.sessionCount}",
            )
        }
    }
}
