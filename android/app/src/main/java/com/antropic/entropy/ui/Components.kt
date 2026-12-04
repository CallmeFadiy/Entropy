package com.antropic.entropy.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.ColorMatrix
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.antropic.entropy.data.GameRecord
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.abs

fun formatDuration(sec: Long): String {
    if (sec <= 0) return "0 сек"
    val hours = sec / 3600
    val minutes = (sec % 3600) / 60
    return when {
        hours > 0 && minutes > 0 -> "$hours ч $minutes мин"
        hours > 0 -> "$hours ч"
        minutes > 0 -> "$minutes мин"
        else -> "$sec сек"
    }
}

fun formatDate(timestamp: Long?): String {
    if (timestamp == null) return "никогда"
    val now = System.currentTimeMillis()
    val days = ((now - timestamp) / 86_400_000L).toInt()
    return when {
        days <= 0 -> "сегодня"
        days == 1 -> "вчера"
        days < 30 -> "$days дн. назад"
        else -> SimpleDateFormat("d MMM", Locale("ru")).format(Date(timestamp))
    }
}

fun formatShortDate(timestamp: Long?): String {
    if (timestamp == null) return "—"
    return SimpleDateFormat("d MMM", Locale("ru")).format(Date(timestamp))
}

private val coverPalettes = listOf(
    Color(0xFFA72C3C) to Color(0xFF24070C),
    Color(0xFF2C6B5A) to Color(0xFF071410),
    Color(0xFF613D9E) to Color(0xFF130B22),
    Color(0xFF35638F) to Color(0xFF08111C),
    Color(0xFF5D7A35) to Color(0xFF101506),
    Color(0xFF8A3D68) to Color(0xFF1B0913),
)

fun coverBrush(packageName: String): Brush {
    val pair = coverPalettes[abs(packageName.hashCode()) % coverPalettes.size]
    return Brush.linearGradient(listOf(pair.first, pair.second))
}

@Composable
fun PixelMark(size: Int = 32) {
    Canvas(modifier = Modifier.size(size.dp)) {
        val stroke = this.size.width * 0.095f
        val inset = this.size.width * 0.09f
        val segment = this.size.width * 0.23f
        val left = inset
        val top = inset
        val right = this.size.width - inset
        val bottom = this.size.height - inset
        val brush = Brush.linearGradient(
            colors = listOf(IrisAccent, IrisPink, IrisBlue),
            start = Offset.Zero,
            end = Offset(this.size.width, this.size.height),
        )
        fun corner(start: Offset, corner: Offset, end: Offset) {
            val path = Path().apply {
                moveTo(start.x, start.y)
                lineTo(corner.x, corner.y)
                lineTo(end.x, end.y)
            }
            drawPath(
                path = path,
                brush = brush,
                style = Stroke(
                    width = stroke,
                    cap = StrokeCap.Round,
                    join = StrokeJoin.Round,
                ),
            )
        }
        corner(Offset(left, top + segment), Offset(left, top), Offset(left + segment, top))
        corner(Offset(right - segment, top), Offset(right, top), Offset(right, top + segment))
        corner(
            Offset(right, bottom - segment),
            Offset(right, bottom),
            Offset(right - segment, bottom),
        )
        corner(Offset(left + segment, bottom), Offset(left, bottom), Offset(left, bottom - segment))

        val center = this.size.width * 0.15f
        drawRoundRect(
            brush = brush,
            topLeft = Offset((this.size.width - center) / 2f, (this.size.height - center) / 2f),
            size = Size(center, center),
            cornerRadius = CornerRadius(center * 0.2f),
        )
    }
}

@Composable
fun BrandRow(modifier: Modifier = Modifier) {
    Row(
        modifier = modifier,
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(9.dp),
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(7.dp))
                .background(Color(0xFF0D0A18))
                .border(1.dp, IrisLine2, RoundedCornerShape(7.dp))
                .padding(5.dp),
            contentAlignment = Alignment.Center,
        ) {
            PixelMark(24)
        }
        Column {
            Text(
                "ENTROPY",
                color = IrisText,
                fontFamily = FontFamily.Monospace,
                fontSize = 13.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 1.4.sp,
            )
            Text(
                "ANDROID LIBRARY",
                color = IrisDim,
                fontFamily = FontFamily.Monospace,
                fontSize = 7.sp,
                letterSpacing = 1.1.sp,
            )
        }
    }
}

@Composable
fun ScreenIconButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier
            .size(36.dp)
            .clip(RoundedCornerShape(8.dp))
            .background(IrisPanel.copy(alpha = 0.85f))
            .border(1.dp, IrisLine, RoundedCornerShape(8.dp))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, color = IrisMuted, fontFamily = FontFamily.Monospace, fontSize = 16.sp)
    }
}

@Composable
fun Tag(text: String, missing: Boolean = false) {
    Text(
        text = text,
        color = if (missing) IrisMissing else Color(0xFFD8CCF4),
        fontFamily = FontFamily.Monospace,
        fontSize = 8.sp,
        letterSpacing = 0.5.sp,
        modifier = Modifier
            .clip(RoundedCornerShape(2.dp))
            .background(Color(0xCC080711))
            .border(1.dp, if (missing) IrisLine else Color(0x33FFFFFF))
            .padding(horizontal = 5.dp, vertical = 2.dp),
    )
}

@Composable
fun GameCover(
    game: GameRecord,
    modifier: Modifier = Modifier,
    showTag: Boolean = true,
) {
    val bitmap = remember(game.iconPath) {
        game.iconPath?.let { path ->
            BitmapFactory.decodeFile(path)?.asImageBitmap()
        }
    }
    Box(
        modifier = modifier
            .aspectRatio(0.75f)
            .clip(RoundedCornerShape(7.dp))
            .background(
                if (game.installed) {
                    coverBrush(game.packageName)
                } else {
                    Brush.linearGradient(listOf(Color(0xFF2A2633), Color(0xFF121018)))
                },
            )
            .border(
                1.dp,
                if (game.installed) IrisLine2 else IrisLine,
                RoundedCornerShape(7.dp),
            ),
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                colorFilter = if (game.installed) {
                    null
                } else {
                    ColorFilter.colorMatrix(ColorMatrix().apply { setToSaturation(0f) })
                },
                modifier = Modifier
                    .fillMaxSize()
                    .scale(1.08f),
            )
        } else {
            Text(
                text = game.title.take(2).uppercase(),
                color = if (game.installed) Color(0x55FFFFFF) else Color(0x44FFFFFF),
                fontFamily = FontFamily.SansSerif,
                fontWeight = FontWeight.Bold,
                fontSize = 34.sp,
            )
        }
        if (!game.installed) {
            Box(
                Modifier
                    .matchParentSize()
                    .background(Color(0x4D080711)),
            )
        }
        Box(modifier = Modifier.align(Alignment.TopStart).padding(7.dp)) {
            if (showTag) {
                Tag(
                    when {
                        game.hidden -> "СКРЫТА"
                        game.installed -> "НА ТЕЛЕФОНЕ"
                        else -> "НЕ НАЙДЕНА"
                    },
                    missing = !game.installed && !game.hidden,
                )
            }
        }
    }
}

@Composable
fun GameCard(
    game: GameRecord,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(bottom = 2.dp),
    ) {
        GameCover(game)
        Text(
            text = game.title,
            color = if (game.installed) IrisText else IrisMissing,
            fontFamily = FontFamily.Monospace,
            fontSize = 14.sp,
            fontWeight = if (game.installed) FontWeight.Medium else FontWeight.Normal,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(top = 7.dp),
        )
        Text(
            text = "${formatDuration(game.totalSec)} · ${formatDate(game.lastPlayed)}",
            color = if (game.installed) IrisMuted else IrisDim,
            fontFamily = FontFamily.Monospace,
            fontSize = 9.5.sp,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(top = 1.dp),
        )
    }
}

@Composable
fun SectionTitle(text: String, modifier: Modifier = Modifier) {
    Text(
        text = text.uppercase(),
        color = IrisDim,
        fontFamily = FontFamily.Monospace,
        fontSize = 9.sp,
        letterSpacing = 1.2.sp,
        modifier = modifier,
    )
}

@Composable
fun EmptyState(
    glyph: String,
    title: String,
    text: String,
    action: @Composable (() -> Unit)? = null,
) {
    Column(
        modifier = Modifier.fillMaxSize().padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(
            modifier = Modifier
                .size(64.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(Color(0x12F472B6))
                .border(1.dp, Color(0x59F472B6), RoundedCornerShape(12.dp)),
            contentAlignment = Alignment.Center,
        ) {
            Text(glyph, color = IrisPink, fontFamily = FontFamily.Monospace, fontSize = 22.sp)
        }
        Text(
            title,
            color = IrisText,
            style = MaterialTheme.typography.headlineSmall,
            modifier = Modifier.padding(top = 16.dp),
        )
        Text(
            text,
            color = IrisMuted,
            style = MaterialTheme.typography.bodyMedium,
            textAlign = androidx.compose.ui.text.style.TextAlign.Center,
            modifier = Modifier.padding(top = 7.dp),
        )
        if (action != null) {
            Spacer(Modifier.height(16.dp))
            action()
        }
    }
}

@Composable
fun Panel(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    Surface(
        color = IrisPanel.copy(alpha = 0.82f),
        shape = RoundedCornerShape(8.dp),
        border = androidx.compose.foundation.BorderStroke(1.dp, IrisLine),
        modifier = modifier,
    ) {
        content()
    }
}
