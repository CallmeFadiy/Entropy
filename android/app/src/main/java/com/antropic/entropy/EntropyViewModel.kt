package com.antropic.entropy

import android.app.Application
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.antropic.entropy.data.GameRecord
import com.antropic.entropy.data.GameRepository
import com.antropic.entropy.data.SessionRecord
import com.antropic.entropy.data.SortOrder
import com.antropic.entropy.data.StatsSummary
import com.antropic.entropy.data.UsageTracker
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

enum class Screen { ONBOARDING, MAIN, SEARCH, GAME, PERMISSION }
enum class Tab { LIBRARY, STATS, SETTINGS }

data class UiState(
    val screen: Screen = Screen.ONBOARDING,
    val tab: Tab = Tab.LIBRARY,
    val loading: Boolean = true,
    val games: List<GameRecord> = emptyList(),
    val selected: GameRecord? = null,
    val sessions: List<SessionRecord> = emptyList(),
    val stats: StatsSummary = StatsSummary(0, 0, 0, 0, emptyList(), emptyList()),
    val search: String = "",
    val sort: SortOrder = SortOrder.TITLE,
    val hasUsageAccess: Boolean = false,
    val showHidden: Boolean = false,
    val message: String? = null,
)

class EntropyViewModel(application: Application) : AndroidViewModel(application) {
    private val repo = GameRepository(application)
    private val usage = UsageTracker(application)
    private val prefs = application.getSharedPreferences("entropy", Application.MODE_PRIVATE)
    private val _state = MutableStateFlow(
        UiState(
            screen = if (prefs.getBoolean("onboarded", false)) {
                Screen.MAIN
            } else {
                Screen.ONBOARDING
            },
            loading = prefs.getBoolean("onboarded", false),
            showHidden = prefs.getBoolean("show_hidden", false),
        ),
    )
    val state: StateFlow<UiState> = _state
    private var refreshing = false
    private var pendingRefresh = false

    init {
        if (prefs.getBoolean("onboarded", false)) {
            refresh()
        } else {
            _state.update { it.copy(hasUsageAccess = usage.hasAccess(), loading = false) }
        }
    }

    fun refresh() {
        if (refreshing) {
            pendingRefresh = true
            return
        }
        refreshing = true
        val selectedPackage = _state.value.selected?.packageName
        viewModelScope.launch {
            _state.update { it.copy(loading = true) }
            val now = System.currentTimeMillis()
            val snapshot = withContext(Dispatchers.IO) {
                runCatching {
                    val scanned = repo.scanInstalled()
                    repo.upsertScan(scanned, now)
                    val access = usage.hasAccess()
                    if (access) usage.sync(repo, now)
                    Snapshot(
                        games = repo.games(),
                        stats = repo.stats(),
                        access = access,
                        found = scanned.size,
                        sessions = selectedPackage?.let { repo.sessions(it) } ?: emptyList(),
                    )
                }
            }
            refreshing = false
            snapshot.onSuccess { value ->
                _state.update {
                    it.copy(
                        loading = false,
                        games = value.games,
                        stats = value.stats,
                        hasUsageAccess = value.access,
                        sessions = if (it.selected == null) it.sessions else value.sessions,
                        selected = it.selected?.let { selected ->
                            value.games.firstOrNull { game -> game.packageName == selected.packageName }
                        },
                    )
                }
            }.onFailure { error ->
                _state.update {
                    it.copy(
                        loading = false,
                        message = "Не удалось прочитать библиотеку: ${error.message ?: "ошибка"}",
                    )
                }
            }
            if (pendingRefresh) {
                pendingRefresh = false
                refresh()
            }
        }
    }

    fun startScan() {
        prefs.edit().putBoolean("onboarded", true).apply()
        _state.update { it.copy(screen = Screen.MAIN, tab = Tab.LIBRARY) }
        refresh()
    }

    fun rescan() {
        refresh()
        _state.update { it.copy(message = "Поиск игр запущен") }
    }

    fun onAppResumed() {
        if (!prefs.getBoolean("onboarded", false)) return
        refresh()
        _state.update { it.copy(hasUsageAccess = usage.hasAccess()) }
    }

    fun openGame(packageName: String) {
        val game = _state.value.games.firstOrNull { it.packageName == packageName } ?: return
        _state.update { it.copy(screen = Screen.GAME, selected = game, sessions = emptyList()) }
        viewModelScope.launch {
            val sessions = withContext(Dispatchers.IO) { repo.sessions(packageName) }
            _state.update { it.copy(sessions = sessions) }
        }
    }

    fun back() {
        _state.update { it.copy(screen = Screen.MAIN, selected = null) }
    }

    fun openSearch() {
        _state.update { it.copy(screen = Screen.SEARCH, search = "") }
    }

    fun closeSearch() {
        _state.update { it.copy(screen = Screen.MAIN, search = "") }
    }

    fun setSearch(value: String) {
        _state.update { it.copy(search = value) }
    }

    fun setTab(tab: Tab) {
        _state.update {
            it.copy(tab = tab, screen = Screen.MAIN, search = "")
        }
        if (tab == Tab.STATS) {
            viewModelScope.launch {
                val stats = withContext(Dispatchers.IO) { repo.stats() }
                _state.update { it.copy(stats = stats) }
            }
        }
    }

    fun setSort(order: SortOrder) {
        _state.update { it.copy(sort = order) }
    }

    fun setShowHidden(value: Boolean) {
        prefs.edit().putBoolean("show_hidden", value).apply()
        _state.update { it.copy(showHidden = value) }
    }

    fun setGameHidden(packageName: String, hidden: Boolean) {
        viewModelScope.launch {
            withContext(Dispatchers.IO) { repo.setHidden(packageName, hidden) }
            if (hidden) {
                _state.update {
                    it.copy(
                        message = "Игра скрыта. Включите «Показать скрытые игры» в настройках, чтобы вернуть её.",
                    )
                }
                back()
            } else {
                _state.update { it.copy(message = "Игра снова в библиотеке") }
            }
            refresh()
        }
    }

    fun openPermission() {
        _state.update { it.copy(screen = Screen.PERMISSION) }
    }

    fun dismissPermission() {
        _state.update { it.copy(screen = Screen.MAIN) }
    }

    fun openUsageSettings() {
        usage.openSettings()
    }

    fun launch(packageName: String) {
        val game = _state.value.games.firstOrNull { it.packageName == packageName } ?: return
        if (!game.installed) {
            _state.update { it.copy(message = "Игра не установлена на этом устройстве") }
            return
        }
        val context = getApplication<Application>()
        val intent = context.packageManager.getLaunchIntentForPackage(packageName)
        if (intent == null) {
            _state.update { it.copy(message = "У игры нет активности запуска") }
            return
        }
        runCatching {
            val now = System.currentTimeMillis()
            usage.markBoundary(now)
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            context.startActivity(intent)
        }.onFailure { error ->
            _state.update { it.copy(message = "Не удалось запустить игру: ${error.message}") }
        }
    }

    fun openAppSettings(packageName: String) {
        val context = getApplication<Application>()
        val intent = Intent(
            Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
            Uri.parse("package:$packageName"),
        ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        runCatching { context.startActivity(intent) }
    }

    fun consumeMessage() {
        _state.update { it.copy(message = null) }
    }

    private data class Snapshot(
        val games: List<GameRecord>,
        val stats: StatsSummary,
        val access: Boolean,
        val found: Int,
        val sessions: List<SessionRecord>,
    )
}
