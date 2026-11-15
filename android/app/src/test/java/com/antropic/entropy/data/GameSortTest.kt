package com.antropic.entropy.data

import org.junit.Assert.assertEquals
import org.junit.Test

class GameSortTest {
    private fun game(
        name: String,
        installed: Boolean = true,
        total: Long = 0,
        last: Long? = null,
        added: Long = 1,
    ) = GameRecord(
        packageName = "pkg.$name",
        title = name,
        version = null,
        installed = installed,
        iconPath = null,
        totalSec = total,
        sessionCount = 0,
        lastPlayed = last,
        addedAt = added,
    )

    @Test
    fun sortsTitlesCaseInsensitively() {
        val games = listOf(game("beta"), game("Alpha"), game("gamma"))
        assertEquals(
            listOf("Alpha", "beta", "gamma"),
            sortGames(games, SortOrder.TITLE).map { it.title },
        )
    }

    @Test
    fun sortsByTotalTime() {
        val games = listOf(game("a", total = 100), game("b", total = 500))
        assertEquals("b", sortGames(games, SortOrder.TOTAL).first().title)
    }

    @Test
    fun sortsNeverPlayedLast() {
        val games = listOf(game("a", last = null), game("b", last = 1_000))
        assertEquals("b", sortGames(games, SortOrder.LAST_PLAYED).first().title)
    }
}
