package id.my.elkhair.pocketpaws.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// Cozy pet-inspired warm palette matching Tuxedo Cat's red bow & cream card
val WarmCream = Color(0xFFFFF8F0)
val SoftApricot = Color(0xFFFFEFE0)
val PeachStageTop = Color(0xFFFFE5CC)
val PeachStageBottom = Color(0xFFFFF5EA)
val CoralBow = Color(0xFFE86343)
val CoralSoft = Color(0xFFFFDDD4)
val HoneyGold = Color(0xFFF4B942)
val MintActive = Color(0xFF28965A)
val MintSoft = Color(0xFFDFF6E9)
val EspressoInk = Color(0xFF2C201C)
val WarmTaupe = Color(0xFF7B6760)
val CardWhite = Color(0xFFFFFFFF)
val SoftBorder = Color(0xFFEDDCD0)

// Cozy Dark Cocoa palette
val DarkCocoaBg = Color(0xFF1A1412)
val DarkCocoaCard = Color(0xFF261E1B)
val DarkStageTop = Color(0xFF382822)
val DarkStageBottom = Color(0xFF241C19)
val DarkCoral = Color(0xFFFF8D6E)
val DarkCoralContainer = Color(0xFF56291D)
val DarkMintSoft = Color(0xFF193D2A)
val DarkInk = Color(0xFFFAF1EB)
val DarkMuted = Color(0xFFB9A69E)
val DarkBorder = Color(0xFF3D302B)

private val LightColors = lightColorScheme(
    primary = CoralBow,
    onPrimary = Color.White,
    primaryContainer = CoralSoft,
    onPrimaryContainer = Color(0xFF52180A),
    secondary = HoneyGold,
    onSecondary = EspressoInk,
    secondaryContainer = SoftApricot,
    onSecondaryContainer = EspressoInk,
    tertiary = MintActive,
    background = WarmCream,
    onBackground = EspressoInk,
    surface = CardWhite,
    onSurface = EspressoInk,
    surfaceVariant = SoftApricot,
    onSurfaceVariant = WarmTaupe,
    outline = SoftBorder,
    outlineVariant = SoftBorder,
    error = Color(0xFFD64545),
    onError = Color.White
)

private val DarkColors = darkColorScheme(
    primary = DarkCoral,
    onPrimary = Color(0xFF3D1207),
    primaryContainer = DarkCoralContainer,
    onPrimaryContainer = Color(0xFFFFDBD0),
    secondary = Color(0xFFFFCF6E),
    onSecondary = DarkCocoaBg,
    secondaryContainer = Color(0xFF3A2D23),
    onSecondaryContainer = DarkInk,
    tertiary = Color(0xFF66D195),
    background = DarkCocoaBg,
    onBackground = DarkInk,
    surface = DarkCocoaCard,
    onSurface = DarkInk,
    surfaceVariant = Color(0xFF332824),
    onSurfaceVariant = DarkMuted,
    outline = DarkBorder,
    outlineVariant = DarkBorder,
    error = Color(0xFFFF7A7A),
    onError = Color(0xFF3F0B0B)
)

@Composable
fun PocketPawsTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    MaterialTheme(
        colorScheme = if (darkTheme) DarkColors else LightColors,
        content = content
    )
}
