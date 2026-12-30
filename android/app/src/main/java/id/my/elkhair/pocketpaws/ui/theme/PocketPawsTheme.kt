package id.my.elkhair.pocketpaws.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

// Shared semantic accents
val HoneyGold = Color(0xFFF4B942)
val MintActive = Color(0xFF28965A)
val MintSoft = Color(0xFFDFF6E9)
val DarkMintSoft = Color(0xFF193D2A)

// Legacy aliases kept for compatibility
val PeachStageTop = Color(0xFFFFE5CC)
val PeachStageBottom = Color(0xFFFFF5EA)
val DarkStageTop = Color(0xFF382822)
val DarkStageBottom = Color(0xFF241C19)

data class StagePalette(
    val stageTop: Color,
    val stageBottom: Color
)

data class StudioThemeOption(
    val id: String,
    val label: String,
    val swatch: Color,
    val swatchAccent: Color,
    val lightColors: ColorScheme,
    val darkColors: ColorScheme,
    val lightStage: StagePalette,
    val darkStage: StagePalette
)

val LocalStagePalette = staticCompositionLocalOf {
    StagePalette(PeachStageTop, PeachStageBottom)
}

val STUDIO_THEMES: List<StudioThemeOption> = listOf(
    StudioThemeOption(
        id = "peach",
        label = "Peach",
        swatch = Color(0xFFFFDFC8),
        swatchAccent = Color(0xFFE86343),
        lightColors = lightColorScheme(
            primary = Color(0xFFE86343),
            onPrimary = Color.White,
            primaryContainer = Color(0xFFFFDDD4),
            onPrimaryContainer = Color(0xFF52180A),
            secondary = HoneyGold,
            onSecondary = Color(0xFF2C201C),
            secondaryContainer = Color(0xFFFFEFE0),
            onSecondaryContainer = Color(0xFF2C201C),
            tertiary = MintActive,
            background = Color(0xFFFFF8F0),
            onBackground = Color(0xFF2C201C),
            surface = Color.White,
            onSurface = Color(0xFF2C201C),
            surfaceVariant = Color(0xFFFFEFE0),
            onSurfaceVariant = Color(0xFF7B6760),
            outline = Color(0xFFEDDCD0),
            outlineVariant = Color(0xFFEDDCD0),
            error = Color(0xFFD64545),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = Color(0xFFFF967B),
            onPrimary = Color(0xFF3D1207),
            primaryContainer = Color(0xFF562B20),
            onPrimaryContainer = Color(0xFFFFDBD0),
            secondary = Color(0xFFFFCF6E),
            onSecondary = Color(0xFF1A1412),
            secondaryContainer = Color(0xFF3A2D23),
            onSecondaryContainer = Color(0xFFFAF1EB),
            tertiary = Color(0xFF66D195),
            background = Color(0xFF1B1513),
            onBackground = Color(0xFFFAF1EB),
            surface = Color(0xFF271F1C),
            onSurface = Color(0xFFFAF1EB),
            surfaceVariant = Color(0xFF342925),
            onSurfaceVariant = Color(0xFFB9A69E),
            outline = Color(0xFF3E312C),
            outlineVariant = Color(0xFF3E312C),
            error = Color(0xFFFF7A7A),
            onError = Color(0xFF3F0B0B)
        ),
        lightStage = StagePalette(Color(0xFFFFE5CC), Color(0xFFFFF5EA)),
        darkStage = StagePalette(Color(0xFF382822), Color(0xFF241C19))
    ),
    StudioThemeOption(
        id = "sakura",
        label = "Sakura",
        swatch = Color(0xFFFCD8E6),
        swatchAccent = Color(0xFFD86C94),
        lightColors = lightColorScheme(
            primary = Color(0xFFD4648E),
            onPrimary = Color.White,
            primaryContainer = Color(0xFFFCE0EB),
            onPrimaryContainer = Color(0xFF52162E),
            secondary = Color(0xFFF2A7C2),
            onSecondary = Color(0xFF321D26),
            secondaryContainer = Color(0xFFFCECF2),
            onSecondaryContainer = Color(0xFF321D26),
            tertiary = MintActive,
            background = Color(0xFFFFF6F9),
            onBackground = Color(0xFF321D26),
            surface = Color.White,
            onSurface = Color(0xFF321D26),
            surfaceVariant = Color(0xFFFBE9F0),
            onSurfaceVariant = Color(0xFF816370),
            outline = Color(0xFFF0D5E0),
            outlineVariant = Color(0xFFF0D5E0),
            error = Color(0xFFD6455A),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = Color(0xFFF49AB9),
            onPrimary = Color(0xFF3F1223),
            primaryContainer = Color(0xFF532738),
            onPrimaryContainer = Color(0xFFFFDAE6),
            secondary = Color(0xFFE6A5C4),
            onSecondary = Color(0xFF1D1418),
            secondaryContainer = Color(0xFF38252E),
            onSecondaryContainer = Color(0xFFFCF0F4),
            tertiary = Color(0xFF72D4A0),
            background = Color(0xFF1C1418),
            onBackground = Color(0xFFFCF0F4),
            surface = Color(0xFF281D22),
            onSurface = Color(0xFFFCF0F4),
            surfaceVariant = Color(0xFF35262D),
            onSurfaceVariant = Color(0xFFC1A4B0),
            outline = Color(0xFF423039),
            outlineVariant = Color(0xFF423039),
            error = Color(0xFFFF7A8A),
            onError = Color(0xFF3F0B14)
        ),
        lightStage = StagePalette(Color(0xFFFCDDE9), Color(0xFFFFF3F7)),
        darkStage = StagePalette(Color(0xFF3A242E), Color(0xFF261B20))
    ),
    StudioThemeOption(
        id = "matcha",
        label = "Matcha",
        swatch = Color(0xFFD6EFE0),
        swatchAccent = Color(0xFF4E9A70),
        lightColors = lightColorScheme(
            primary = Color(0xFF489369),
            onPrimary = Color.White,
            primaryContainer = Color(0xFFD8F2E2),
            onPrimaryContainer = Color(0xFF113823),
            secondary = Color(0xFF88C49E),
            onSecondary = Color(0xFF1B2B22),
            secondaryContainer = Color(0xFFE9F6EE),
            onSecondaryContainer = Color(0xFF1B2B22),
            tertiary = Color(0xFF3B8C6E),
            background = Color(0xFFF5FBF7),
            onBackground = Color(0xFF1C2B22),
            surface = Color.White,
            onSurface = Color(0xFF1C2B22),
            surfaceVariant = Color(0xFFE8F5ED),
            onSurfaceVariant = Color(0xFF5D7567),
            outline = Color(0xFFD2E6DA),
            outlineVariant = Color(0xFFD2E6DA),
            error = Color(0xFFD64545),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = Color(0xFF89D4A8),
            onPrimary = Color(0xFF0E331F),
            primaryContainer = Color(0xFF214632),
            onPrimaryContainer = Color(0xFFD3F4E0),
            secondary = Color(0xFFA7D9B8),
            onSecondary = Color(0xFF131C17),
            secondaryContainer = Color(0xFF24352B),
            onSecondaryContainer = Color(0xFFEEF7F1),
            tertiary = Color(0xFF7AD6B0),
            background = Color(0xFF131B16),
            onBackground = Color(0xFFEEF7F1),
            surface = Color(0xFF1D2721),
            onSurface = Color(0xFFEEF7F1),
            surfaceVariant = Color(0xFF26342C),
            onSurfaceVariant = Color(0xFF9FB8A9),
            outline = Color(0xFF314238),
            outlineVariant = Color(0xFF314238),
            error = Color(0xFFFF7A7A),
            onError = Color(0xFF3F0B0B)
        ),
        lightStage = StagePalette(Color(0xFFD7F0E0), Color(0xFFF1FAF4)),
        darkStage = StagePalette(Color(0xFF21372B), Color(0xFF1A251F))
    ),
    StudioThemeOption(
        id = "lavender",
        label = "Lavender",
        swatch = Color(0xFFE5DBFA),
        swatchAccent = Color(0xFF7E68C8),
        lightColors = lightColorScheme(
            primary = Color(0xFF7A63C4),
            onPrimary = Color.White,
            primaryContainer = Color(0xFFE9E0FB),
            onPrimaryContainer = Color(0xFF261754),
            secondary = Color(0xFFB39EE6),
            onSecondary = Color(0xFF241E33),
            secondaryContainer = Color(0xFFF1ECFC),
            onSecondaryContainer = Color(0xFF241E33),
            tertiary = MintActive,
            background = Color(0xFFF9F7FF),
            onBackground = Color(0xFF241E33),
            surface = Color.White,
            onSurface = Color(0xFF241E33),
            surfaceVariant = Color(0xFFF0EBFA),
            onSurfaceVariant = Color(0xFF6B6282),
            outline = Color(0xFFDFD6F2),
            outlineVariant = Color(0xFFDFD6F2),
            error = Color(0xFFD6455A),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = Color(0xFFB9A6F2),
            onPrimary = Color(0xFF22144A),
            primaryContainer = Color(0xFF382C5C),
            onPrimaryContainer = Color(0xFFE8DFFC),
            secondary = Color(0xFFCBBBF5),
            onSecondary = Color(0xFF171421),
            secondaryContainer = Color(0xFF2C2540),
            onSecondaryContainer = Color(0xFFF3F0FA),
            tertiary = Color(0xFF72D4A0),
            background = Color(0xFF16141F),
            onBackground = Color(0xFFF3F0FA),
            surface = Color(0xFF211E2D),
            onSurface = Color(0xFFF3F0FA),
            surfaceVariant = Color(0xFF2B273A),
            onSurfaceVariant = Color(0xFFACA3C4),
            outline = Color(0xFF39334C),
            outlineVariant = Color(0xFF39334C),
            error = Color(0xFFFF7A8A),
            onError = Color(0xFF3F0B14)
        ),
        lightStage = StagePalette(Color(0xFFE6DCFA), Color(0xFFF6F2FF)),
        darkStage = StagePalette(Color(0xFF2E2744), Color(0xFF201C2C))
    ),
    StudioThemeOption(
        id = "sky",
        label = "Sky",
        swatch = Color(0xFFD4ECFA),
        swatchAccent = Color(0xFF478CC8),
        lightColors = lightColorScheme(
            primary = Color(0xFF4287C4),
            onPrimary = Color.White,
            primaryContainer = Color(0xFFD8EEFC),
            onPrimaryContainer = Color(0xFF0E2F4F),
            secondary = Color(0xFF8CC2E8),
            onSecondary = Color(0xFF1A2836),
            secondaryContainer = Color(0xFFE8F4FC),
            onSecondaryContainer = Color(0xFF1A2836),
            tertiary = MintActive,
            background = Color(0xFFF5FAFF),
            onBackground = Color(0xFF1A2836),
            surface = Color.White,
            onSurface = Color(0xFF1A2836),
            surfaceVariant = Color(0xFFE9F3FB),
            onSurfaceVariant = Color(0xFF5D7285),
            outline = Color(0xFFD1E3F2),
            outlineVariant = Color(0xFFD1E3F2),
            error = Color(0xFFD64545),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = Color(0xFF8CC4F0),
            onPrimary = Color(0xFF0D2A45),
            primaryContainer = Color(0xFF203D57),
            onPrimaryContainer = Color(0xFFD7ECFC),
            secondary = Color(0xFFAAD2F0),
            onSecondary = Color(0xFF121921),
            secondaryContainer = Color(0xFF223140),
            onSecondaryContainer = Color(0xFFEEF5FA),
            tertiary = Color(0xFF72D4A0),
            background = Color(0xFF121921),
            onBackground = Color(0xFFEEF5FA),
            surface = Color(0xFF1C2530),
            onSurface = Color(0xFFEEF5FA),
            surfaceVariant = Color(0xFF253240),
            onSurfaceVariant = Color(0xFF9EB4C7),
            outline = Color(0xFF304052),
            outlineVariant = Color(0xFF304052),
            error = Color(0xFFFF7A7A),
            onError = Color(0xFF3F0B0B)
        ),
        lightStage = StagePalette(Color(0xFFD5ECFC), Color(0xFFF0F8FF)),
        darkStage = StagePalette(Color(0xFF1F3347), Color(0xFF19232E))
    ),
    StudioThemeOption(
        id = "butter",
        label = "Butter",
        swatch = Color(0xFFFDF0C8),
        swatchAccent = Color(0xFFC99132),
        lightColors = lightColorScheme(
            primary = Color(0xFFC48B2C),
            onPrimary = Color.White,
            primaryContainer = Color(0xFFFCEFC9),
            onPrimaryContainer = Color(0xFF452D05),
            secondary = Color(0xFFE6BE67),
            onSecondary = Color(0xFF2E2618),
            secondaryContainer = Color(0xFFFDF5DD),
            onSecondaryContainer = Color(0xFF2E2618),
            tertiary = MintActive,
            background = Color(0xFFFFFCF2),
            onBackground = Color(0xFF2E2618),
            surface = Color.White,
            onSurface = Color(0xFF2E2618),
            surfaceVariant = Color(0xFFFAF3DC),
            onSurfaceVariant = Color(0xFF7B6E56),
            outline = Color(0xFFEDE2C4),
            outlineVariant = Color(0xFFEDE2C4),
            error = Color(0xFFD64545),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = Color(0xFFF2C872),
            onPrimary = Color(0xFF3A2705),
            primaryContainer = Color(0xFF4E3B18),
            onPrimaryContainer = Color(0xFFFCEEC9),
            secondary = Color(0xFFE8CA84),
            onSecondary = Color(0xFF1C1811),
            secondaryContainer = Color(0xFF362E1F),
            onSecondaryContainer = Color(0xFFFAF5E8),
            tertiary = Color(0xFF72D4A0),
            background = Color(0xFF1B1812),
            onBackground = Color(0xFFFAF5E8),
            surface = Color(0xFF262119),
            onSurface = Color(0xFFFAF5E8),
            surfaceVariant = Color(0xFF332C21),
            onSurfaceVariant = Color(0xFFBBAE96),
            outline = Color(0xFF403729),
            outlineVariant = Color(0xFF403729),
            error = Color(0xFFFF7A7A),
            onError = Color(0xFF3F0B0B)
        ),
        lightStage = StagePalette(Color(0xFFFCEEC4), Color(0xFFFFFAEB)),
        darkStage = StagePalette(Color(0xFF3A311E), Color(0xFF242018))
    )
)

const val CUSTOM_THEME_PREFIX = "custom:"

fun extractCustomThemeHex(themeId: String): String? {
    if (!themeId.startsWith(CUSTOM_THEME_PREFIX, ignoreCase = true)) return null
    val hex = themeId.substring(CUSTOM_THEME_PREFIX.length).trim().removePrefix("#").uppercase()
    return if (hex.length == 6 && hex.all { it in '0'..'9' || it in 'A'..'F' }) hex else null
}

private fun hsvColor(h: Float, s: Float, v: Float): Color {
    val argb = android.graphics.Color.HSVToColor(
        floatArrayOf(((h % 360f) + 360f) % 360f, s.coerceIn(0f, 1f), v.coerceIn(0f, 1f))
    )
    return Color(argb)
}

private fun luminanceOf(c: Color): Float = 0.299f * c.red + 0.587f * c.green + 0.114f * c.blue

fun buildCustomStudioTheme(rawHex: String): StudioThemeOption {
    val clean = rawHex.trim().removePrefix("#").uppercase().padStart(6, '0').take(6)
    val argb = runCatching { android.graphics.Color.parseColor("#$clean") }
        .getOrDefault(android.graphics.Color.parseColor("#E86343"))
    val hsv = FloatArray(3)
    android.graphics.Color.colorToHSV(argb, hsv)
    val h = hsv[0]
    val s = hsv[1]
    val v = hsv[2]
    val isNeutral = s < 0.08f

    // Light palette: soft airy pastel background + crisp high-contrast primary accent
    val lightPrimary = if (isNeutral) {
        hsvColor(220f, 0.12f, v.coerceIn(0.28f, 0.48f))
    } else {
        hsvColor(h, s.coerceIn(0.45f, 0.78f), v.coerceIn(0.48f, 0.74f))
    }
    val lightOnPrimary = if (luminanceOf(lightPrimary) > 0.68f) Color(0xFF1F1B18) else Color.White
    val lightStageTop = if (isNeutral) {
        hsvColor(220f, 0.04f, (0.86f + v * 0.10f).coerceIn(0.86f, 0.96f))
    } else {
        hsvColor(h, (s * 0.26f).coerceIn(0.09f, 0.24f), 0.96f)
    }
    val lightStageBottom = if (isNeutral) {
        hsvColor(220f, 0.02f, 0.98f)
    } else {
        hsvColor(h + 14f, (s * 0.12f).coerceIn(0.04f, 0.12f), 0.99f)
    }
    val lightContainer = if (isNeutral) Color(0xFFE7E9EE) else hsvColor(h, (s * 0.25f).coerceIn(0.10f, 0.24f), 0.96f)
    val lightSurfVar = if (isNeutral) Color(0xFFF0F2F5) else hsvColor(h, (s * 0.14f).coerceIn(0.06f, 0.15f), 0.97f)
    val lightOutline = if (isNeutral) Color(0xFFD6DBE2) else hsvColor(h, (s * 0.18f).coerceIn(0.08f, 0.20f), 0.90f)
    val lightInk = if (isNeutral) Color(0xFF1F2329) else hsvColor(h, 0.26f, 0.20f)
    val lightSubInk = if (isNeutral) Color(0xFF5D6570) else hsvColor(h, 0.18f, 0.48f)

    // Dark palette: cozy deep tinted backdrop + luminous soft pastel accent
    val darkPrimary = if (isNeutral) {
        hsvColor(220f, 0.10f, 0.80f)
    } else {
        hsvColor(h, (s * 0.55f).coerceIn(0.32f, 0.58f), 0.86f)
    }
    val darkOnPrimary = if (isNeutral) Color(0xFF15181C) else hsvColor(h, 0.55f, 0.22f)
    val darkStageTop = if (isNeutral) Color(0xFF282B30) else hsvColor(h, (s * 0.34f).coerceIn(0.12f, 0.32f), 0.23f)
    val darkStageBottom = if (isNeutral) Color(0xFF1B1D21) else hsvColor(h, (s * 0.26f).coerceIn(0.10f, 0.24f), 0.15f)
    val darkBg = if (isNeutral) Color(0xFF15171A) else hsvColor(h, 0.24f, 0.12f)
    val darkSurface = if (isNeutral) Color(0xFF202328) else hsvColor(h, 0.24f, 0.17f)
    val darkSurfVar = if (isNeutral) Color(0xFF2B2F36) else hsvColor(h, 0.25f, 0.23f)
    val darkOutline = if (isNeutral) Color(0xFF393E47) else hsvColor(h, 0.24f, 0.29f)
    val darkContainer = if (isNeutral) Color(0xFF343942) else hsvColor(h, 0.38f, 0.32f)

    return StudioThemeOption(
        id = "$CUSTOM_THEME_PREFIX$clean",
        label = "#$clean",
        swatch = lightStageTop,
        swatchAccent = lightPrimary,
        lightColors = lightColorScheme(
            primary = lightPrimary,
            onPrimary = lightOnPrimary,
            primaryContainer = lightContainer,
            onPrimaryContainer = lightInk,
            secondary = if (isNeutral) Color(0xFF8C95A6) else hsvColor(h + 24f, 0.45f, 0.82f),
            onSecondary = lightInk,
            secondaryContainer = lightSurfVar,
            onSecondaryContainer = lightInk,
            tertiary = MintActive,
            background = lightStageBottom,
            onBackground = lightInk,
            surface = Color.White,
            onSurface = lightInk,
            surfaceVariant = lightSurfVar,
            onSurfaceVariant = lightSubInk,
            outline = lightOutline,
            outlineVariant = lightOutline,
            error = Color(0xFFD64545),
            onError = Color.White
        ),
        darkColors = darkColorScheme(
            primary = darkPrimary,
            onPrimary = darkOnPrimary,
            primaryContainer = darkContainer,
            onPrimaryContainer = Color(0xFFF6F5FA),
            secondary = if (isNeutral) Color(0xFFACB4C2) else hsvColor(h + 24f, 0.42f, 0.84f),
            onSecondary = darkBg,
            secondaryContainer = darkSurfVar,
            onSecondaryContainer = Color(0xFFF6F5FA),
            tertiary = Color(0xFF72D4A0),
            background = darkBg,
            onBackground = Color(0xFFF6F5FA),
            surface = darkSurface,
            onSurface = Color(0xFFF6F5FA),
            surfaceVariant = darkSurfVar,
            onSurfaceVariant = Color(0xFFB5B5C2),
            outline = darkOutline,
            outlineVariant = darkOutline,
            error = Color(0xFFFF7A7A),
            onError = Color(0xFF3F0B0B)
        ),
        lightStage = StagePalette(lightStageTop, lightStageBottom),
        darkStage = StagePalette(darkStageTop, darkStageBottom)
    )
}

fun findStudioTheme(themeId: String): StudioThemeOption {
    extractCustomThemeHex(themeId)?.let { return buildCustomStudioTheme(it) }
    return STUDIO_THEMES.firstOrNull { it.id == themeId } ?: STUDIO_THEMES.first()
}

@Composable
fun PocketPawsTheme(
    themeId: String = "peach",
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    val option = findStudioTheme(themeId)
    val colors = if (darkTheme) option.darkColors else option.lightColors
    val stage = if (darkTheme) option.darkStage else option.lightStage

    CompositionLocalProvider(LocalStagePalette provides stage) {
        MaterialTheme(
            colorScheme = colors,
            content = content
        )
    }
}
