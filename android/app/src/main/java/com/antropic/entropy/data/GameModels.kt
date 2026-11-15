package com.antropic.entropy.data

data class GameRecord(
    val packageName: String,
    val title: String,
    val version: String?,
    val installed: Boolean,
    val iconPath: String?,
    val totalSec: Long,
    val sessionCount: Int,
    val lastPlayed: Long?,
    val addedAt: Long,
    val hidden: Boolean = false,
)

data class ScannedPackage(
    val packageName: String,
    val title: String,
    val version: String?,
    val iconPath: String?,
)

data class SessionRecord(
    val id: Long,
    val packageName: String,
    val startedAt: Long,
    val endedAt: Long,
    val durationSec: Long,
)

data class SessionDraft(
    val packageName: String,
    val startedAt: Long,
    val endedAt: Long,
    val durationSec: Long,
)

data class TopGame(
    val packageName: String,
    val title: String,
    val totalSec: Long,
)

data class RecentSession(
    val packageName: String,
    val title: String,
    val startedAt: Long,
    val durationSec: Long,
)

data class StatsSummary(
    val totalSec: Long,
    val gamesInstalled: Int,
    val sessionCount: Int,
    val averageSec: Long,
    val top: List<TopGame>,
    val recent: List<RecentSession>,
)

enum class SortOrder(val label: String) {
    TITLE("По названию"),
    LAST_PLAYED("По последнему запуску"),
    TOTAL("По времени в игре"),
    ADDED("По дате добавления"),
}

fun sortGames(games: List<GameRecord>, order: SortOrder): List<GameRecord> = when (order) {
    SortOrder.TITLE -> games.sortedBy { it.title.lowercase() }
    SortOrder.LAST_PLAYED -> games.sortedByDescending { it.lastPlayed ?: Long.MIN_VALUE }
    SortOrder.TOTAL -> games.sortedByDescending { it.totalSec }
    SortOrder.ADDED -> games.sortedByDescending { it.addedAt }
}

data class LibraryGroups(
    val installed: List<GameRecord>,
    val missing: List<GameRecord>,
    val hidden: List<GameRecord>,
)

fun groupLibrary(
    games: List<GameRecord>,
    showHidden: Boolean,
    order: SortOrder,
): LibraryGroups {
    val visible = games.filter { showHidden || !it.hidden }
    val regular = visible.filterNot { it.hidden }
    return LibraryGroups(
        installed = sortGames(regular.filter { it.installed }, order),
        missing = sortGames(regular.filterNot { it.installed }, order),
        hidden = sortGames(visible.filter { it.hidden }, order),
    )
}
