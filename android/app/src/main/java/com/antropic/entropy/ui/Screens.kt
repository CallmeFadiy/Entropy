package com.antropic.entropy.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.antropic.entropy.EntropyViewModel
import com.antropic.entropy.Screen
import com.antropic.entropy.Tab
import com.antropic.entropy.UiState
import com.antropic.entropy.data.GameRecord
import com.antropic.entropy.data.SessionRecord
import com.antropic.entropy.data.SortOrder
import com.antropic.entropy.data.StatsSummary
import com.antropic.entropy.data.groupLibrary

@Composable
fun EntropyApp(vm: EntropyViewModel) {
    val state by vm.state.collectAsState()
    val snackbar = remember { SnackbarHostState() }

    BackHandler(enabled = state.screen == Screen.SEARCH) { vm.closeSearch() }
    BackHandler(enabled = state.screen == Screen.GAME) { vm.back() }
    BackHandler(enabled = state.screen == Screen.PERMISSION) { vm.dismissPermission() }
    BackHandler(
        enabled = state.screen == Screen.MAIN && state.tab != Tab.LIBRARY,
    ) { vm.setTab(Tab.LIBRARY) }

    LaunchedEffect(state.message) {
        state.message?.let {
            snackbar.showSnackbar(it)
            vm.consumeMessage()
        }
    }

    EntropyTheme {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(
                    Brush.verticalGradient(
                        listOf(Color(0xFF0B0817), IrisBg, Color(0xFF080612)),
                    ),
                ),
        ) {
            Scaffold(
                containerColor = Color.Transparent,
                contentWindowInsets = WindowInsets.safeDrawing,
                snackbarHost = { SnackbarHost(snackbar) },
                bottomBar = {
                    if (state.screen == Screen.MAIN || state.screen == Screen.SEARCH) {
                        EntropyBottomBar(state.tab, vm::setTab)
                    }
                },
            ) { inner ->
                Box(Modifier.fillMaxSize().padding(inner)) {
                    when (state.screen) {
                        Screen.ONBOARDING -> OnboardingScreen(state, vm)
                        Screen.MAIN -> when (state.tab) {
                            Tab.LIBRARY -> LibraryScreen(state, vm)
                            Tab.STATS -> StatsScreen(state, vm)
                            Tab.SETTINGS -> SettingsScreen(state, vm)
                        }
                        Screen.SEARCH -> SearchScreen(state, vm)
                        Screen.GAME -> GameDetailScreen(state, vm)
                        Screen.PERMISSION -> PermissionScreen(state, vm)
                    }
                }
            }
        }
    }
}

@Composable
private fun EntropyBottomBar(active: Tab, onSelect: (Tab) -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .background(Color(0xF2080711))
            .border(0.5.dp, IrisLine)
            .navigationBarsPadding()
            .height(62.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        BottomItem("▤", "Библиотека", active == Tab.LIBRARY) { onSelect(Tab.LIBRARY) }
        BottomItem("▥", "Статистика", active == Tab.STATS) { onSelect(Tab.STATS) }
        BottomItem("⚙", "Настройки", active == Tab.SETTINGS) { onSelect(Tab.SETTINGS) }
    }
}

@Composable
private fun androidx.compose.foundation.layout.RowScope.BottomItem(
    glyph: String,
    label: String,
    active: Boolean,
    onClick: () -> Unit,
) {
    Column(
        modifier = Modifier
            .weight(1f)
            .fillMaxHeight()
            .clickable(onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(
            modifier = Modifier
                .size(25.dp)
                .clip(RoundedCornerShape(5.dp))
                .background(if (active) Color(0x1AA78BFA) else Color.Transparent)
                .border(1.dp, if (active) IrisLine2 else IrisLine, RoundedCornerShape(5.dp)),
            contentAlignment = Alignment.Center,
        ) {
            Text(glyph, color = if (active) IrisAccent else IrisMuted, fontSize = 13.sp)
        }
        Text(
            label,
            color = if (active) IrisAccent else IrisDim,
            fontFamily = FontFamily.Monospace,
            fontSize = 9.sp,
            letterSpacing = 0.4.sp,
            modifier = Modifier.padding(top = 3.dp),
        )
    }
}

@Composable
private fun MainHeader(
    title: String,
    subtitle: String? = null,
    onSearch: (() -> Unit)? = null,
    onSort: (() -> Unit)? = null,
) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 18.dp)) {
        BrandRow(Modifier.padding(top = 6.dp))
        Row(
            modifier = Modifier.fillMaxWidth().padding(top = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(title, style = MaterialTheme.typography.displaySmall, color = IrisText)
                if (subtitle != null) {
                    Text(subtitle, color = IrisMuted, fontSize = 11.sp)
                }
            }
            if (onSearch != null) ScreenIconButton("⌕", onSearch)
            if (onSort != null) {
                Spacer(Modifier.width(7.dp))
                ScreenIconButton("≡", onSort)
            }
        }
    }
}

@Composable
private fun SearchBar(placeholder: String = "Поиск по библиотеке", onClick: (() -> Unit)? = null) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 18.dp, vertical = 10.dp)
            .clip(RoundedCornerShape(9.dp))
            .background(Color(0xFF090613))
            .border(1.dp, IrisLine, RoundedCornerShape(9.dp))
            .clickable(enabled = onClick != null) { onClick?.invoke() }
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text("○", color = IrisDim, fontSize = 11.sp)
        Spacer(Modifier.width(8.dp))
        Text(placeholder, color = IrisDim, fontFamily = FontFamily.Monospace, fontSize = 10.5.sp)
    }
}

@Composable
private fun LibraryScreen(state: UiState, vm: EntropyViewModel) {
    var sortOpen by remember { mutableStateOf(false) }
    val groups = groupLibrary(state.games, state.showHidden, state.sort)
    val installed = groups.installed
    val missing = groups.missing
    val hidden = groups.hidden
    val hiddenCount = state.games.count { it.hidden }
    val allHidden = hiddenCount > 0 && hiddenCount == state.games.size

    Column(Modifier.fillMaxSize()) {
        MainHeader(
            title = "Библиотека",
            subtitle = buildString {
                append("${installed.size} установлено · ${missing.size} не найдено")
                if (state.showHidden && hidden.isNotEmpty()) {
                    append(" · ${hidden.size} скрыто")
                }
            },
            onSearch = vm::openSearch,
            onSort = { sortOpen = true },
        )
        SearchBar(onClick = vm::openSearch)
        if (state.loading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = IrisAccent, strokeWidth = 2.dp)
            }
        } else if (installed.isEmpty() && missing.isEmpty() && hidden.isEmpty()) {
            EmptyState(
                glyph = if (allHidden) "◌" else "＋",
                title = if (allHidden) "Все игры скрыты" else "Игр не найдено",
                text = if (allHidden) {
                    "Скрытые игры не показываются. Включите «Показать скрытые игры» в настройках, чтобы увидеть их."
                } else {
                    "Entropy не нашла установленных игр. Проверьте, что игры установлены, и запустите поиск ещё раз."
                },
                action = {
                    if (allHidden) {
                        GradientButton(
                            "Открыть настройки",
                            onClick = { vm.setTab(Tab.SETTINGS) },
                        )
                    } else {
                        GradientButton("Найти игры", onClick = vm::rescan)
                    }
                },
            )
        } else {
            LazyVerticalGrid(
                columns = GridCells.Fixed(2),
                modifier = Modifier.fillMaxSize(),
                contentPadding = androidx.compose.foundation.layout.PaddingValues(
                    start = 18.dp,
                    end = 18.dp,
                    top = 2.dp,
                    bottom = 18.dp,
                ),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalArrangement = Arrangement.spacedBy(13.dp),
            ) {
                if (installed.isNotEmpty()) {
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        GroupHeader("Установлены", installed.size)
                    }
                    items(installed, key = { it.packageName }) { game ->
                        GameCard(game, onClick = { vm.openGame(game.packageName) })
                    }
                }
                if (missing.isNotEmpty()) {
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        GroupHeader("Не найдены", missing.size)
                    }
                    items(missing, key = { it.packageName }) { game ->
                        GameCard(game, onClick = { vm.openGame(game.packageName) })
                    }
                }
                if (hidden.isNotEmpty()) {
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        GroupHeader("Скрытые", hidden.size)
                    }
                    items(hidden, key = { it.packageName }) { game ->
                        GameCard(game, onClick = { vm.openGame(game.packageName) })
                    }
                }
            }
        }
    }

    if (sortOpen) {
        SortSheet(
            selected = state.sort,
            onSelect = {
                vm.setSort(it)
                sortOpen = false
            },
            onDismiss = { sortOpen = false },
        )
    }
}

@Composable
private fun GroupHeader(label: String, count: Int) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 1.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            label.uppercase(),
            color = IrisMuted,
            fontFamily = FontFamily.Monospace,
            fontSize = 9.5.sp,
            letterSpacing = 1.2.sp,
        )
        Text(
            "  ${count.toString().padStart(2, '0')}",
            color = IrisDim,
            fontFamily = FontFamily.Monospace,
            fontSize = 9.sp,
        )
        Spacer(Modifier.width(10.dp))
        HorizontalDivider(Modifier.weight(1f), color = IrisLine)
    }
}

@Composable
private fun SearchScreen(state: UiState, vm: EntropyViewModel) {
    val query = state.search.trim()
    val results = state.games.filter {
        (state.showHidden || !it.hidden) &&
            (query.isEmpty() || it.title.contains(query, ignoreCase = true))
    }
    val focusRequester = remember { FocusRequester() }
    LaunchedEffect(Unit) { focusRequester.requestFocus() }
    Column(Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 12.dp, end = 18.dp, top = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ScreenIconButton("←", vm::closeSearch)
            Text(
                "Поиск",
                style = MaterialTheme.typography.titleLarge,
                color = IrisText,
                modifier = Modifier.padding(start = 12.dp),
            )
        }
        TextField(
            value = state.search,
            onValueChange = vm::setSearch,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 18.dp, vertical = 10.dp)
                .focusRequester(focusRequester)
                .clip(RoundedCornerShape(9.dp))
                .border(1.dp, IrisLine2, RoundedCornerShape(9.dp)),
            placeholder = { Text("Название игры", color = IrisDim, fontSize = 12.sp) },
            singleLine = true,
            colors = TextFieldDefaults.colors(
                focusedContainerColor = Color(0xFF090613),
                unfocusedContainerColor = Color(0xFF090613),
                focusedTextColor = IrisText,
                unfocusedTextColor = IrisText,
                focusedIndicatorColor = Color.Transparent,
                unfocusedIndicatorColor = Color.Transparent,
                cursorColor = IrisAccent,
            ),
        )
        LazyColumn(Modifier.fillMaxSize()) {
            items(results, key = { it.packageName }) { game ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { vm.openGame(game.packageName) }
                        .padding(horizontal = 18.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    GameCover(game, Modifier.width(42.dp), showTag = false)
                    Column(Modifier.weight(1f).padding(start = 11.dp)) {
                        Text(
                            game.title,
                            color = if (game.installed && !game.hidden) IrisText else IrisMissing,
                            fontFamily = FontFamily.Monospace,
                            fontSize = 13.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            when {
                                game.hidden ->
                                    "СКРЫТА · ${formatDuration(game.totalSec)}"
                                game.installed ->
                                    "УСТАНОВЛЕНА · ${formatDuration(game.totalSec)}"
                                else ->
                                    "НЕ НАЙДЕНА · ${formatDuration(game.totalSec)}"
                            },
                            color = IrisDim,
                            fontFamily = FontFamily.Monospace,
                            fontSize = 8.5.sp,
                            modifier = Modifier.padding(top = 2.dp),
                        )
                    }
                    Text("›", color = IrisDim, fontSize = 18.sp)
                }
                HorizontalDivider(Modifier.padding(horizontal = 18.dp), color = IrisLine)
            }
            if (results.isEmpty()) {
                item {
                    EmptyState(
                        glyph = "×",
                        title = "Ничего не найдено",
                        text = "Попробуйте другое название игры.",
                    )
                }
            }
        }
    }
}

@Composable
private fun StatsScreen(state: UiState, vm: EntropyViewModel) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
    ) {
        MainHeader(
            title = "Статистика",
            subtitle = "на этом устройстве",
        )
        if (!state.hasUsageAccess) {
            Panel(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp, vertical = 8.dp)
                    .clickable { vm.openPermission() },
            ) {
                Row(Modifier.padding(13.dp), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            "Разрешите статистику",
                            color = IrisText,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium,
                        )
                        Text(
                            "Автоматические сессии и время в играх",
                            color = IrisDim,
                            fontSize = 10.sp,
                            modifier = Modifier.padding(top = 2.dp),
                        )
                    }
                    Text("→", color = IrisAccent, fontSize = 18.sp)
                }
            }
        }
        StatsSummaryGrid(state.stats)
        StatsTop(state.stats)
        RecentSessions(state.stats)
        Spacer(Modifier.height(20.dp))
    }
}

@Composable
private fun StatsSummaryGrid(stats: StatsSummary) {
    Column(Modifier.padding(horizontal = 18.dp, vertical = 8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            StatPanel(formatDuration(stats.totalSec), "В ИГРАХ", Modifier.weight(1f))
            StatPanel("${stats.gamesInstalled}", "ИГР", Modifier.weight(1f))
        }
        Spacer(Modifier.height(8.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            StatPanel("${stats.sessionCount}", "СЕССИЙ", Modifier.weight(1f))
            StatPanel(formatDuration(stats.averageSec), "СРЕДНЕЕ", Modifier.weight(1f))
        }
    }
}

@Composable
private fun StatPanel(value: String, label: String, modifier: Modifier = Modifier) {
    Panel(modifier) {
        Column(Modifier.padding(horizontal = 12.dp, vertical = 11.dp)) {
            Text(value, color = IrisText, fontFamily = FontFamily.Monospace, fontSize = 20.sp)
            Text(
                label,
                color = IrisDim,
                fontFamily = FontFamily.Monospace,
                fontSize = 8.sp,
                letterSpacing = 0.8.sp,
                modifier = Modifier.padding(top = 3.dp),
            )
        }
    }
}

@Composable
private fun StatsTop(stats: StatsSummary) {
    Column(Modifier.padding(horizontal = 18.dp, vertical = 8.dp)) {
        SectionTitle("Топ по времени")
        val max = stats.top.maxOfOrNull { it.totalSec }?.coerceAtLeast(1) ?: 1
        stats.top.forEach { game ->
            Column(Modifier.padding(top = 9.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        game.title,
                        color = IrisText,
                        fontSize = 10.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    Text(
                        formatDuration(game.totalSec),
                        color = IrisDim,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 8.5.sp,
                    )
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 5.dp)
                        .height(4.dp)
                        .clip(RoundedCornerShape(99.dp))
                        .background(Color(0x1AA78BFA)),
                ) {
                    if (game.totalSec > 0) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth(game.totalSec.toFloat() / max.toFloat())
                                .fillMaxHeight()
                                .background(
                                    Brush.horizontalGradient(
                                        listOf(IrisAccent, IrisPink, IrisBlue),
                                    ),
                                    RoundedCornerShape(99.dp),
                                ),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun RecentSessions(stats: StatsSummary) {
    Column(Modifier.padding(horizontal = 18.dp, vertical = 8.dp)) {
        SectionTitle("Последние сессии")
        if (stats.recent.isEmpty()) {
            Text(
                "Пока нет записанных сессий. Запустите игру и вернитесь в Entropy.",
                color = IrisDim,
                fontSize = 11.sp,
                modifier = Modifier.padding(top = 9.dp),
            )
        }
        stats.recent.forEach { session ->
            Row(
                Modifier.fillMaxWidth().padding(top = 9.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    session.title,
                    color = IrisText,
                    fontSize = 11.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                Text(
                    "${formatShortDate(session.startedAt)} · ${formatDuration(session.durationSec)}",
                    color = IrisDim,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 8.5.sp,
                )
            }
        }
    }
}

@Composable
private fun SettingsScreen(state: UiState, vm: EntropyViewModel) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
        MainHeader(title = "Настройки", subtitle = "всё локально, без аккаунта")
        Column(Modifier.padding(horizontal = 18.dp, vertical = 8.dp)) {
            SectionTitle("Библиотека")
            SettingRow("↻", "Найти игры", "обновить список установленных игр") { vm.rescan() }
            SettingRow(
                "▤",
                "Установлено игр",
                "${state.games.count { it.installed }} из ${state.games.size}",
            ) {}
            SettingToggleRow(
                glyph = "◌",
                title = "Показать скрытые игры",
                subtitle = if (state.showHidden) {
                    "категория «Скрытые» в библиотеке"
                } else {
                    "скрытые игры не показываются"
                },
                checked = state.showHidden,
                onCheckedChange = vm::setShowHidden,
            )
            SectionTitle("Статистика", Modifier.padding(top = 16.dp))
            SettingRow(
                "◷",
                "Доступ к статистике",
                if (state.hasUsageAccess) "Usage Access включён" else "нужно разрешение Android",
                trailing = if (state.hasUsageAccess) "● вкл" else "→",
            ) {
                if (!state.hasUsageAccess) vm.openPermission() else vm.openUsageSettings()
            }
            SectionTitle("Приложение", Modifier.padding(top = 16.dp))
            SettingRow("Aa", "Размер текста", "Terminal+ · крупный", trailing = "14.5 px") {}
            SettingRow("◐", "Тема", "Iris · тёмная", trailing = "●") {}
            SettingRow("ⓘ", "О программе", "Entropy Android 0.1") {}
            Spacer(Modifier.height(20.dp))
        }
    }
}

@Composable
private fun SettingRow(
    glyph: String,
    title: String,
    subtitle: String,
    trailing: String? = null,
    onClick: () -> Unit,
) {
    Panel(
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = 8.dp)
            .clickable(onClick = onClick),
    ) {
        Row(
            modifier = Modifier.padding(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(33.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .border(1.dp, IrisLine, RoundedCornerShape(6.dp)),
                contentAlignment = Alignment.Center,
            ) {
                Text(glyph, color = IrisAccent, fontFamily = FontFamily.Monospace, fontSize = 13.sp)
            }
            Column(Modifier.weight(1f).padding(start = 10.dp)) {
                Text(title, color = IrisText, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                Text(subtitle, color = IrisDim, fontSize = 9.5.sp, modifier = Modifier.padding(top = 2.dp))
            }
            if (trailing != null) {
                Text(trailing, color = IrisDim, fontFamily = FontFamily.Monospace, fontSize = 9.sp)
            }
        }
    }
}

@Composable
private fun SettingToggleRow(
    glyph: String,
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Panel(
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = 8.dp)
            .clickable { onCheckedChange(!checked) },
    ) {
        Row(
            modifier = Modifier.padding(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(33.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .border(1.dp, IrisLine, RoundedCornerShape(6.dp)),
                contentAlignment = Alignment.Center,
            ) {
                Text(glyph, color = IrisAccent, fontFamily = FontFamily.Monospace, fontSize = 13.sp)
            }
            Column(Modifier.weight(1f).padding(start = 10.dp)) {
                Text(title, color = IrisText, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                Text(
                    subtitle,
                    color = IrisDim,
                    fontSize = 9.5.sp,
                    modifier = Modifier.padding(top = 2.dp),
                )
            }
            Switch(
                checked = checked,
                onCheckedChange = onCheckedChange,
                colors = SwitchDefaults.colors(
                    checkedThumbColor = IrisBg,
                    checkedTrackColor = IrisAccent,
                    uncheckedThumbColor = IrisMuted,
                    uncheckedTrackColor = IrisPanel2,
                    uncheckedBorderColor = IrisLine2,
                ),
            )
        }
    }
}

@Composable
private fun GameDetailScreen(state: UiState, vm: EntropyViewModel) {
    val game = state.selected ?: return
    var confirmHide by remember { mutableStateOf(false) }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 12.dp, end = 18.dp, top = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ScreenIconButton("←", vm::back)
            Text(
                "Игра",
                color = IrisDim,
                fontFamily = FontFamily.Monospace,
                fontSize = 9.sp,
                modifier = Modifier.padding(start = 10.dp),
            )
        }
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 10.dp),
            verticalAlignment = Alignment.Bottom,
        ) {
            GameCover(game, Modifier.width(116.dp))
            Column(Modifier.weight(1f).padding(start = 13.dp)) {
                Text(
                    "ANDROID · ${game.version ?: "—"}",
                    color = IrisDim,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 8.sp,
                    letterSpacing = 0.7.sp,
                )
                Text(
                    game.title,
                    color = IrisText,
                    fontFamily = FontFamily.SansSerif,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 25.sp,
                    lineHeight = 27.sp,
                    modifier = Modifier.padding(top = 4.dp),
                )
                Text(
                    when {
                        game.hidden -> "● СКРЫТА"
                        game.installed -> "● НА ТЕЛЕФОНЕ"
                        else -> "● НЕ НАЙДЕНА"
                    },
                    color = when {
                        game.hidden -> IrisAccent
                        game.installed -> IrisOk
                        else -> IrisMissing
                    },
                    fontFamily = FontFamily.Monospace,
                    fontSize = 8.sp,
                    modifier = Modifier.padding(top = 7.dp),
                )
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(7.dp),
        ) {
            StatPanel(formatDuration(game.totalSec), "ВСЕГО", Modifier.weight(1f))
            StatPanel("${game.sessionCount}", "СЕССИИ", Modifier.weight(1f))
            StatPanel(formatShortDate(game.lastPlayed), "ЗАПУСК", Modifier.weight(1f))
        }
        Column(Modifier.padding(horizontal = 18.dp, vertical = 4.dp)) {
            SectionTitle("Об игре")
            Text(
                if (game.installed) {
                    "Игра установлена на этом устройстве. Entropy запускает её через Android Intent и сохраняет статистику локально."
                } else {
                    "Игра больше не установлена на этом устройстве. Накопленная статистика сохранена; установите игру снова, чтобы вернуть её в библиотеку."
                },
                color = IrisMuted,
                fontSize = 12.5.sp,
                lineHeight = 18.sp,
                modifier = Modifier.padding(top = 7.dp),
            )
            Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                if (game.hidden) Tag("СКРЫТА")
                Tag("ANDROID")
                Tag("ЛОКАЛЬНО")
            }
        }
        Column(Modifier.padding(horizontal = 18.dp, vertical = 10.dp)) {
            SectionTitle("Последние сессии")
            if (state.sessions.isEmpty()) {
                Text(
                    "Пока нет сессий. Запустите игру — время появится после возврата в Entropy.",
                    color = IrisDim,
                    fontSize = 11.sp,
                    modifier = Modifier.padding(top = 8.dp),
                )
            } else {
                state.sessions.take(5).forEach { session ->
                    SessionRow(session)
                }
            }
        }
        Column(Modifier.padding(horizontal = 18.dp, vertical = 14.dp)) {
            GradientButton(
                if (game.installed) "Играть →" else "Игра не установлена",
                enabled = game.installed,
                onClick = { vm.launch(game.packageName) },
            )
            Spacer(Modifier.height(7.dp))
            GhostButton(
                "Настройки приложения",
                enabled = game.installed,
                onClick = { vm.openAppSettings(game.packageName) },
            )
            Spacer(Modifier.height(7.dp))
            GhostButton(
                if (game.hidden) "Показать в библиотеке" else "Скрыть из библиотеки",
                onClick = {
                    if (game.hidden) {
                        vm.setGameHidden(game.packageName, false)
                    } else {
                        confirmHide = true
                    }
                },
            )
        }
    }

    if (confirmHide) {
        AlertDialog(
            onDismissRequest = { confirmHide = false },
            title = { Text("Скрыть игру из библиотеки?") },
            text = {
                Text(
                    "Игра исчезнет из основной библиотеки, но останется в базе со статистикой. Вернуть её можно в настройках: «Показать скрытые игры».",
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        confirmHide = false
                        vm.setGameHidden(game.packageName, true)
                    },
                ) {
                    Text("Скрыть", color = IrisPink)
                }
            },
            dismissButton = {
                TextButton(onClick = { confirmHide = false }) {
                    Text("Отмена", color = IrisMuted)
                }
            },
            containerColor = IrisPanel,
            titleContentColor = IrisText,
            textContentColor = IrisMuted,
        )
    }
}

@Composable
private fun SessionRow(session: SessionRecord) {
    Row(
        Modifier.fillMaxWidth().padding(top = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            "${formatShortDate(session.startedAt)} · ${formatDuration(session.durationSec)}",
            color = IrisMuted,
            fontSize = 11.sp,
            modifier = Modifier.weight(1f),
        )
        Text("ЗАВЕРШЕНА", color = IrisOk, fontFamily = FontFamily.Monospace, fontSize = 8.sp)
    }
}

@Composable
private fun OnboardingScreen(state: UiState, vm: EntropyViewModel) {
    Column(
        Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 24.dp, vertical = 18.dp),
    ) {
        BrandRow(Modifier.padding(top = 4.dp))
        Text(
            "Игры\nна телефоне",
            style = MaterialTheme.typography.displaySmall,
            fontSize = 34.sp,
            lineHeight = 36.sp,
            color = IrisText,
            modifier = Modifier.padding(top = 36.dp),
        )
        Text(
            "Entropy найдёт установленные игры, покажет их в одном списке и запустит без магазина и аккаунта.",
            color = IrisMuted,
            fontSize = 15.sp,
            lineHeight = 23.sp,
            modifier = Modifier.padding(top = 12.dp),
        )
        Panel(
            modifier = Modifier.fillMaxWidth().padding(top = 22.dp),
        ) {
            Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(RoundedCornerShape(7.dp))
                        .border(1.dp, IrisLine2, RoundedCornerShape(7.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    Text("◈", color = IrisAccent, fontSize = 17.sp)
                }
                Column(Modifier.weight(1f).padding(start = 10.dp)) {
                    Text("Локальная библиотека", color = IrisText, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                    Text(
                        if (state.games.isEmpty()) "игры ещё не найдены" else "${state.games.size} игр найдено на устройстве",
                        color = IrisDim,
                        fontSize = 10.sp,
                        modifier = Modifier.padding(top = 2.dp),
                    )
                }
                if (state.games.isNotEmpty()) Text("●", color = IrisOk, fontSize = 11.sp)
            }
        }
        GradientButton(
            if (state.loading) "Ищу игры…" else "Найти игры",
            enabled = !state.loading,
            onClick = vm::startScan,
            modifier = Modifier.padding(top = 14.dp),
        )
        Text(
            "Доступ к статистике попросим отдельно. Без него библиотека и запуск тоже работают.",
            color = IrisDim,
            fontSize = 10.5.sp,
            lineHeight = 16.sp,
            modifier = Modifier.padding(top = 13.dp),
        )
        Spacer(Modifier.height(18.dp))
        Text(
            "Продолжить без статистики",
            color = IrisDim,
            fontFamily = FontFamily.Monospace,
            fontSize = 9.sp,
            modifier = Modifier
                .align(Alignment.CenterHorizontally)
                .clickable(enabled = !state.loading) { vm.startScan() }
                .padding(8.dp),
        )
    }
}

@Composable
private fun PermissionScreen(state: UiState, vm: EntropyViewModel) {
    Column(
        Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 18.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(top = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ScreenIconButton("←", vm::dismissPermission)
            Text("Статистика", style = MaterialTheme.typography.titleLarge, modifier = Modifier.padding(start = 10.dp))
        }
        Panel(Modifier.fillMaxWidth().padding(top = 14.dp)) {
            Column(Modifier.padding(16.dp)) {
                Text(
                    "НУЖЕН ДОСТУП",
                    color = IrisAccent,
                    fontFamily = FontFamily.Monospace,
                    fontSize = 9.sp,
                    letterSpacing = 1.1.sp,
                )
                Text(
                    "Разрешите статистику",
                    color = IrisText,
                    fontSize = 23.sp,
                    fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.padding(top = 7.dp),
                )
                Text(
                    "Android может сообщать Entropy, какая игра была на экране. Это нужно для автоматических сессий и времени в игре.",
                    color = IrisMuted,
                    fontSize = 12.5.sp,
                    lineHeight = 18.sp,
                    modifier = Modifier.padding(top = 7.dp),
                )
            }
        }
        SectionTitle("Как включить", Modifier.padding(top = 20.dp))
        PermissionStep("1", "Откройте настройки Android")
        PermissionStep("2", "Найдите «Доступ к данным об использовании»")
        PermissionStep("3", "Разрешите для Entropy")
        GradientButton("Открыть настройки Android", onClick = vm::openUsageSettings, modifier = Modifier.padding(top = 18.dp))
        GhostButton(
            "Продолжить без статистики",
            onClick = vm::dismissPermission,
            modifier = Modifier.padding(top = 7.dp),
        )
        Text(
            "Без разрешения библиотека и запуск работают, но время сессий не записывается.",
            color = IrisDim,
            fontSize = 10.5.sp,
            lineHeight = 16.sp,
            modifier = Modifier.padding(top = 14.dp, bottom = 20.dp),
        )
    }
}

@Composable
private fun PermissionStep(number: String, text: String) {
    Row(Modifier.fillMaxWidth().padding(top = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(
            number,
            color = IrisAccent,
            fontFamily = FontFamily.Monospace,
            fontSize = 10.sp,
            modifier = Modifier.width(22.dp),
        )
        Text(text, color = IrisMuted, fontSize = 12.sp)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SortSheet(
    selected: SortOrder,
    onSelect: (SortOrder) -> Unit,
    onDismiss: () -> Unit,
) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = IrisPanel,
        dragHandle = {
            Box(
                Modifier
                    .padding(top = 10.dp)
                    .width(38.dp)
                    .height(4.dp)
                    .background(Color(0x44FFFFFF), RoundedCornerShape(99.dp)),
            )
        },
    ) {
        Column(Modifier.padding(horizontal = 20.dp, vertical = 8.dp)) {
            Text("Сортировка", style = MaterialTheme.typography.headlineSmall, color = IrisText)
            Text(
                "Внутри групп «Установлены» и «Не найдены»",
                color = IrisDim,
                fontSize = 11.sp,
                modifier = Modifier.padding(top = 3.dp, bottom = 8.dp),
            )
            SortOrder.entries.forEach { order ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { onSelect(order) }
                        .padding(vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        order.label,
                        color = if (order == selected) IrisText else IrisMuted,
                        fontSize = 13.sp,
                        modifier = Modifier.weight(1f),
                    )
                    Box(
                        Modifier
                            .size(17.dp)
                            .border(1.dp, if (order == selected) IrisAccent else IrisLine2, RoundedCornerShape(99.dp))
                            .background(
                                if (order == selected) IrisAccent else Color.Transparent,
                                RoundedCornerShape(99.dp),
                            ),
                    )
                }
                HorizontalDivider(color = IrisLine)
            }
            GradientButton("Применить", onClick = onDismiss, modifier = Modifier.padding(top = 14.dp, bottom = 18.dp))
        }
    }
}

@Composable
private fun GradientButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val alpha = if (enabled) 1f else 0.35f
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(45.dp)
            .clip(RoundedCornerShape(7.dp))
            .background(
                if (enabled) {
                    Brush.horizontalGradient(listOf(IrisAccent, IrisPink, IrisBlue))
                } else {
                    Brush.horizontalGradient(listOf(IrisPanel2, IrisPanel2))
                },
            )
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            label,
            color = if (enabled) Color(0xFF120A20) else IrisDim,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
            fontSize = 10.5.sp,
            letterSpacing = 0.4.sp,
        )
    }
}

@Composable
private fun GhostButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(43.dp)
            .clip(RoundedCornerShape(7.dp))
            .background(Color(0x0DA78BFA))
            .border(1.dp, IrisLine, RoundedCornerShape(7.dp))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            label,
            color = if (enabled) IrisMuted else IrisDim,
            fontFamily = FontFamily.Monospace,
            fontSize = 10.5.sp,
        )
    }
}
