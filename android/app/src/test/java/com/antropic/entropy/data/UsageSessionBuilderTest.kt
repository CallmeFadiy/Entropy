package com.antropic.entropy.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class UsageSessionBuilderTest {
    private val known = setOf("com.example.game", "com.example.other")

    @Test
    fun buildsACompletedSession() {
        val events = listOf(
            UsageEvent("com.example.game", UsageSessionBuilder.FOREGROUND, 1_000),
            UsageEvent("com.example.game", UsageSessionBuilder.BACKGROUND, 61_000),
        )
        val sessions = UsageSessionBuilder.build(events, known, 62_000)
        assertEquals(1, sessions.size)
        assertEquals(60, sessions[0].durationSec)
        assertEquals(1_000, sessions[0].startedAt)
        assertEquals(61_000, sessions[0].endedAt)
    }

    @Test
    fun ignoresVeryShortSessions() {
        val events = listOf(
            UsageEvent("com.example.game", UsageSessionBuilder.FOREGROUND, 1_000),
            UsageEvent("com.example.game", UsageSessionBuilder.BACKGROUND, 3_000),
        )
        assertTrue(UsageSessionBuilder.build(events, known, 3_100).isEmpty())
    }

    @Test
    fun ignoresUnknownPackages() {
        val events = listOf(
            UsageEvent("com.example.launcher", UsageSessionBuilder.FOREGROUND, 1_000),
            UsageEvent("com.example.launcher", UsageSessionBuilder.BACKGROUND, 61_000),
        )
        assertTrue(UsageSessionBuilder.build(events, known, 62_000).isEmpty())
    }

    @Test
    fun keepsInterleavedGamesSeparate() {
        val events = listOf(
            UsageEvent("com.example.game", UsageSessionBuilder.FOREGROUND, 1_000),
            UsageEvent("com.example.other", UsageSessionBuilder.FOREGROUND, 5_000),
            UsageEvent("com.example.game", UsageSessionBuilder.BACKGROUND, 31_000),
            UsageEvent("com.example.other", UsageSessionBuilder.BACKGROUND, 39_000),
        )
        val sessions = UsageSessionBuilder.build(events, known, 40_000)
        assertEquals(2, sessions.size)
        assertEquals(30, sessions.first { it.packageName == "com.example.game" }.durationSec)
        assertEquals(34, sessions.first { it.packageName == "com.example.other" }.durationSec)
    }

    @Test
    fun repeatedForegroundDoesNotResetStart() {
        val events = listOf(
            UsageEvent("com.example.game", UsageSessionBuilder.FOREGROUND, 1_000),
            UsageEvent("com.example.game", UsageSessionBuilder.FOREGROUND, 10_000),
            UsageEvent("com.example.game", UsageSessionBuilder.BACKGROUND, 61_000),
        )
        val session = UsageSessionBuilder.build(events, known, 62_000).single()
        assertEquals(1_000, session.startedAt)
        assertEquals(60, session.durationSec)
    }
}
