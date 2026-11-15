package com.antropic.entropy.data

data class UsageEvent(
    val packageName: String,
    val type: Int,
    val timestamp: Long,
)

object UsageSessionBuilder {
    const val FOREGROUND = 1
    const val BACKGROUND = 2
    const val MIN_DURATION_MS = 5_000L

    fun build(
        events: List<UsageEvent>,
        knownPackages: Set<String>,
        now: Long,
    ): List<SessionDraft> {
        val open = mutableMapOf<String, Long>()
        val result = mutableListOf<SessionDraft>()
        for (event in events.sortedBy { it.timestamp }) {
            if (event.packageName !in knownPackages) continue
            if (event.timestamp > now) continue
            when (event.type) {
                FOREGROUND -> open.putIfAbsent(event.packageName, event.timestamp)
                BACKGROUND -> {
                    val started = open.remove(event.packageName) ?: continue
                    val durationMs = event.timestamp - started
                    if (durationMs < MIN_DURATION_MS) continue
                    result += SessionDraft(
                        packageName = event.packageName,
                        startedAt = started,
                        endedAt = event.timestamp,
                        durationSec = durationMs / 1000,
                    )
                }
            }
        }
        return result
    }
}
