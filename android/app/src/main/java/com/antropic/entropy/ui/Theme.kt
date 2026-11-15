package com.antropic.entropy.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

val IrisBg = Color(0xFF080711)
val IrisPanel = Color(0xFF0E0B1A)
val IrisPanel2 = Color(0xFF141026)
val IrisText = Color(0xFFF3EDFF)
val IrisMuted = Color(0xFFB0A3CC)
val IrisDim = Color(0xFF8A7BA8)
val IrisMissing = Color(0xFF9B8FAE)
val IrisAccent = Color(0xFFA78BFA)
val IrisPink = Color(0xFFF472B6)
val IrisBlue = Color(0xFF60A5FA)
val IrisLine = Color(0x26B496FF)
val IrisLine2 = Color(0x4DB496FF)
val IrisOk = Color(0xFF79E6B6)

private val colors = darkColorScheme(
    primary = IrisAccent,
    onPrimary = Color(0xFF120A20),
    secondary = IrisPink,
    tertiary = IrisBlue,
    background = IrisBg,
    onBackground = IrisText,
    surface = IrisPanel,
    onSurface = IrisText,
    surfaceVariant = IrisPanel2,
    onSurfaceVariant = IrisMuted,
    outline = IrisLine2,
    error = Color(0xFFFCA5A5),
)

private val typography = Typography(
    displaySmall = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontWeight = FontWeight.Medium,
        fontSize = 28.sp,
        lineHeight = 32.sp,
        letterSpacing = (-0.5).sp,
    ),
    headlineSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 24.sp,
        lineHeight = 28.sp,
    ),
    titleLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 22.sp,
        lineHeight = 26.sp,
    ),
    titleMedium = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontWeight = FontWeight.Medium,
        fontSize = 15.sp,
        lineHeight = 19.sp,
    ),
    bodyLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 15.sp,
        lineHeight = 22.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 13.sp,
        lineHeight = 19.sp,
    ),
    bodySmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 11.sp,
        lineHeight = 16.sp,
    ),
    labelLarge = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 11.sp,
        letterSpacing = 0.4.sp,
    ),
    labelMedium = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 10.sp,
        letterSpacing = 0.6.sp,
    ),
    labelSmall = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 9.sp,
        letterSpacing = 0.8.sp,
    ),
)

@Composable
fun EntropyTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = colors,
        typography = typography,
        shapes = androidx.compose.material3.Shapes(
            extraSmall = RoundedCornerShape(2.dp),
            small = RoundedCornerShape(5.dp),
            medium = RoundedCornerShape(8.dp),
            large = RoundedCornerShape(14.dp),
        ),
        content = content,
    )
}
