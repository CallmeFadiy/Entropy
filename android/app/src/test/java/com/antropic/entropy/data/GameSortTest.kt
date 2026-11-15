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
        hidden: Boolean = false,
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
        hidden = hidden,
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

    @Test
    fun hidesHiddenGamesFromTheMainGroups() {
        val games = listOf(game("visible"), game("secret", hidden = true))
        val groups = groupLibrary(games, showHidden = false, order = SortOrder.TITLE)
        assertEquals(listOf("visible"), groups.installed.map { it.title })
        assertEquals(emptyList<String>(), groups.hidden.map { it.title })
    }

    @Test
    fun putsHiddenGamesInTheirOwnGroupWhenEnabled() {
        val games = listOf(
            game("visible"),
            game("secret", hidden = true),
            game("lost", installed = false, hidden = true),
        )
        val groups = groupLibrary(games, showHidden = true, order = SortOrder.TITLE)
        assertEquals(listOf("visible"), groups.installed.map { it.title })
        assertEquals(emptyList<String>(), groups.missing.map { it.title })
        assertEquals(listOf("lost", "secret"), groups.hidden.map { it.title })
    }
}
