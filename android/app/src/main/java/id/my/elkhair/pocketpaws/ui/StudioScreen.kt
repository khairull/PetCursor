package id.my.elkhair.pocketpaws.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.Fullscreen
import androidx.compose.material.icons.rounded.GpsFixed
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material.icons.rounded.Pets
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.material.icons.rounded.Vibration
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import id.my.elkhair.pocketpaws.R
import id.my.elkhair.pocketpaws.data.PetSettings
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import id.my.elkhair.pocketpaws.ui.theme.DarkMintSoft
import id.my.elkhair.pocketpaws.ui.theme.HoneyGold
import id.my.elkhair.pocketpaws.ui.theme.LocalStagePalette
import id.my.elkhair.pocketpaws.ui.theme.MintActive
import id.my.elkhair.pocketpaws.ui.theme.MintSoft
import id.my.elkhair.pocketpaws.ui.theme.STUDIO_THEMES
import id.my.elkhair.pocketpaws.ui.theme.findStudioTheme
import kotlinx.coroutines.delay
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.roundToInt

data class BuiltinStyleItem(
    val id: String,
    val name: String,
    val animal: String,
    val furHex: String,
    val fur2Hex: String,
    val rawJson: String
)

private val ANIMALS = listOf(
    "cat" to "🐱 Cat",
    "dog" to "🐶 Dog",
    "fox" to "🦊 Fox",
    "bear" to "🐻 Bear",
    "bunny" to "🐰 Bunny"
)

private val PATTERNS = listOf(
    "solid" to "Solid",
    "tabby" to "Tabby",
    "tuxedo" to "Tuxedo",
    "patches" to "Patches",
    "points" to "Points",
    "spots" to "Spots",
    "suit" to "Suit",
    "hood" to "Hood"
)

private val ACCESSORIES = listOf(
    "none" to "✨ None",
    "collar" to "⭕ Collar",
    "bow" to "🎀 Bow",
    "kopiah" to "🧢 Kopiah",
    "cape" to "🦸 Cape",
    "glasses" to "👓 Glasses"
)

private val TOYS = listOf(
    "yarn" to "🧶 Yarn",
    "mouse" to "🐭 Mouse",
    "feather" to "🪶 Feather",
    "fish" to "🐟 Fish",
    "any" to "🎲 Random",
    "none" to "🚫 None"
)

private val POWERS = listOf(
    "none" to "✨ None",
    "stars" to "🌟 Stars",
    "lightning" to "⚡ Lightning",
    "fire" to "🔥 Fire",
    "ice" to "❄️ Ice",
    "quake" to "🌊 Quake",
    "shadow" to "🌑 Shadow"
)

private val FUR_PALETTE = listOf(
    "17181C", "050505", "FBF5EA", "FFFFFF", "F08C2E", "E58A3A",
    "8E97A3", "B9531A", "7C553A", "EFE2CC", "D7B48B", "F3A6B8", "7DA9D8"
)

private val EYE_PALETTE = listOf(
    "8CCB5E", "E5B437", "6FB6E8", "5B9E6B", "F2D24B",
    "FFFFFF", "E86A7A", "A37CF0", "3B2D26"
)

private val ACC_PALETTE = listOf(
    "D8392F", "2E7DD8", "3EA85E", "F2B824", "9B5DE5",
    "F15BB5", "1E2229", "FAF8F5"
)

private fun animalEmoji(animal: String): String = when (animal) {
    "dog" -> "🐶"
    "fox" -> "🦊"
    "bear" -> "🐻"
    "bunny" -> "🐰"
    else -> "🐱"
}

private fun loadBuiltinStyles(): List<BuiltinStyleItem> {
    if (!NativePetBridge.ensureLoaded()) return emptyList()
    return runCatching {
        val arr = JSONArray(NativePetBridge.nativeGetBuiltinsJson())
        buildList {
            for (i in 0 until arr.length()) {
                val obj = arr.getJSONObject(i)
                val animal = obj.optString("animal", "cat")
                if (animal == "picture") continue
                add(
                    BuiltinStyleItem(
                        id = obj.getString("id"),
                        name = obj.getString("name"),
                        animal = animal,
                        furHex = obj.optString("fur", "333333"),
                        fur2Hex = obj.optString("fur2", "FFFFFF"),
                        rawJson = obj.toString()
                    )
                )
            }
        }
    }.getOrDefault(emptyList())
}

private fun parseHexColor(hex: String): Color {
    val clean = hex.trim().removePrefix("#")
    return runCatching {
        Color(("FF" + clean.padStart(6, '0')).toLong(16))
    }.getOrDefault(Color(0xFF444444))
}

private fun resolveActiveStyleJson(settings: PetSettings, builtins: List<BuiltinStyleItem>): JSONObject {
    if (settings.customStyleJson.isNotBlank()) {
        runCatching { return JSONObject(settings.customStyleJson) }
    }
    val preset = builtins.firstOrNull { it.id == settings.styleId } ?: builtins.firstOrNull()
    if (preset != null) {
        runCatching { return JSONObject(preset.rawJson) }
    }
    return JSONObject()
}

private fun updateStyleField(base: JSONObject, key: String, value: Any): String {
    val copy = JSONObject(base.toString())
    copy.put(key, value)
    return copy.toString()
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun StudioScreen(
    settings: PetSettings,
    hasOverlayPermission: Boolean,
    hasNotifAccess: Boolean,
    isServiceRunning: Boolean,
    onRequestOverlayPermission: () -> Unit,
    onOpenNotifAccessSettings: () -> Unit,
    onStartService: () -> Unit,
    onStopService: () -> Unit,
    onToggleHide: () -> Unit,
    onLaunchLaserPlay: () -> Unit,
    onSelectPreset: (String) -> Unit,
    onUpdateCustomStyle: (String) -> Unit,
    onSelectToy: (String) -> Unit,
    onSelectPower: (String) -> Unit,
    onChangeKeyboardMode: (Int) -> Unit,
    onToggleAutoRoaming: (Boolean) -> Unit,
    onChangePetSize: (Float) -> Unit,
    onToggleSmartSounds: (Boolean) -> Unit,
    onChangeSoundVolume: (Float) -> Unit,
    onPreviewSoundVolume: (String, Float) -> Unit,
    onPreviewSoundCue: (Int, String) -> Unit,
    onToggleBatteryReactions: (Boolean) -> Unit,
    onToggleShakeReaction: (Boolean) -> Unit,
    onToggleFullscreenAutoHide: (Boolean) -> Unit,
    onToggleNotifReaction: (Boolean) -> Unit,
    onSelectStudioTheme: (String) -> Unit,
    onOpenPrivacyPolicy: () -> Unit
) {
    val isDark = isSystemInDarkTheme()
    val styles = remember { loadBuiltinStyles() }
    val activeStyle = remember(settings.styleId, settings.customStyleJson, styles) {
        resolveActiveStyleJson(settings, styles)
    }

    // Collapsible sections state (single vertical screen, zero horizontal swiping!)
    var expandPresets by remember { mutableStateOf(true) }
    var expandCustomize by remember { mutableStateOf(false) }
    var expandToysPowers by remember { mutableStateOf(false) }
    var expandMotionKb by remember { mutableStateOf(false) }
    var expandComfort by remember { mutableStateOf(false) }

    var tapCount by remember { mutableIntStateOf(0) }
    var speechKind by remember { mutableIntStateOf(0) } // 1=tap, 2=pet, 3=dizzy
    var speechText by remember { mutableStateOf("") }
    val defaultHint = stringResource(R.string.preview_hint)

    LaunchedEffect(tapCount, speechKind) {
        if (tapCount > 0) {
            speechText = when (speechKind) {
                2 -> when (tapCount % 3) {
                    1 -> "Purrrr~ ♥"
                    2 -> "Manja~ 🐾"
                    else -> "Nyaa~ ♥"
                }
                3 -> if (tapCount % 2 == 0) "Wuuuh~ 💫" else "Pusing~ @_@"
                else -> when (tapCount % 3) {
                    1 -> "Purr~ ♥"
                    2 -> "Meow! ✨"
                    else -> "Nyaa~ 🐾"
                }
            }
            delay(if (speechKind == 3) 2600L else 1800L)
            speechText = ""
        }
    }

    val curAnimal = activeStyle.optString("animal", "cat")
    val curPattern = activeStyle.optString("pattern", "tuxedo")
    val curAccessory = activeStyle.optString("accessory", "none")
    val curFur = activeStyle.optString("fur", "17181C").uppercase()
    val curFur2 = activeStyle.optString("fur2", "FBFAF6").uppercase()
    val curEye = activeStyle.optString("eye", "8CCB5E").uppercase()
    val curAccColor = activeStyle.optString("accessoryColor", "D8392F").uppercase()

    val activePresetName = styles.firstOrNull { it.id == settings.styleId }?.name ?: "Tuxedo"

    val toyLabel = TOYS.firstOrNull { it.first == settings.toy }?.second ?: "🧶 Yarn"
    val powerLabel = POWERS.firstOrNull { it.first == settings.power }?.second ?: "✨ None"
    val motionSummary = if (settings.autoRoaming) {
        stringResource(R.string.mode_roam_title)
    } else {
        stringResource(R.string.mode_tap_title)
    }
    val kbSummary = if (settings.keyboardMode == NativePetBridge.KEYBOARD_MODE_SIT) {
        stringResource(R.string.kb_sit_title)
    } else {
        stringResource(R.string.kb_hide_title)
    }

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(bottom = innerPadding.calculateBottomPadding())
                .statusBarsPadding()
        ) {
            // Cozy Mascot Top Bar
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Surface(
                    shape = RoundedCornerShape(13.dp),
                    color = Color(0xFF191A1F),
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
                    modifier = Modifier.size(44.dp)
                ) {
                    Image(
                        painter = painterResource(id = R.drawable.ic_app_logo),
                        contentDescription = null,
                        modifier = Modifier.fillMaxSize()
                    )
                }
                Spacer(Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = stringResource(R.string.app_name),
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.ExtraBold
                    )
                    Text(
                        text = stringResource(R.string.studio_subtitle),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                val badgeBg by animateColorAsState(
                    if (isServiceRunning) (if (isDark) DarkMintSoft else MintSoft)
                    else MaterialTheme.colorScheme.surfaceVariant,
                    label = "statusBg"
                )
                val badgeDot = if (isServiceRunning) MintActive else MaterialTheme.colorScheme.onSurfaceVariant
                Row(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(badgeBg)
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .clip(CircleShape)
                            .background(badgeDot)
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        text = stringResource(if (isServiceRunning) R.string.status_active else R.string.status_resting),
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.Bold,
                        color = if (isServiceRunning) MintActive else MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }

            // Pinned Interactive Pet Stage
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
            ) {
                val stageColors = LocalStagePalette.current
                val stageBrush = Brush.verticalGradient(
                    colors = listOf(stageColors.stageTop, stageColors.stageBottom)
                )

                Surface(
                    shape = RoundedCornerShape(26.dp),
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
                    shadowElevation = 2.dp
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(stageBrush)
                            .padding(horizontal = 14.dp, vertical = 12.dp)
                    ) {
                        val pawTint = MaterialTheme.colorScheme.primary.copy(alpha = if (isDark) 0.10f else 0.08f)
                        Canvas(modifier = Modifier.matchParentSize()) {
                            drawPawPrint(Offset(size.width * 0.11f, size.height * 0.24f), 10f, pawTint)
                            drawPawPrint(Offset(size.width * 0.89f, size.height * 0.26f), 12f, pawTint)
                            drawPawPrint(Offset(size.width * 0.82f, size.height * 0.62f), 8f, pawTint)
                        }

                        Column(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalAlignment = Alignment.CenterHorizontally
                        ) {
                            Surface(
                                shape = CircleShape,
                                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.92f),
                                shadowElevation = 1.dp
                            ) {
                                Text(
                                    text = speechText.ifBlank { defaultHint },
                                    style = MaterialTheme.typography.labelMedium,
                                    fontWeight = FontWeight.SemiBold,
                                    color = if (speechText.isNotBlank()) MaterialTheme.colorScheme.primary
                                    else MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp)
                                )
                            }

                            Box(
                                modifier = Modifier.size(148.dp),
                                contentAlignment = Alignment.Center
                            ) {
                                Canvas(
                                    modifier = Modifier
                                        .align(Alignment.BottomCenter)
                                        .padding(bottom = 12.dp)
                                        .size(width = 104.dp, height = 20.dp)
                                ) {
                                    drawOval(color = Color.Black.copy(alpha = if (isDark) 0.25f else 0.09f))
                                }
                                PetPreviewView(
                                    styleId = settings.styleId,
                                    customStyleJson = settings.customStyleJson,
                                    toy = settings.toy,
                                    power = settings.power,
                                    petSize = 1.12f,
                                    modifier = Modifier.fillMaxSize(),
                                    onPetTapped = {
                                        speechKind = 1
                                        tapCount += 1
                                    },
                                    onPetStroked = {
                                        speechKind = 2
                                        tapCount += 1
                                    },
                                    onPetDoubleTapped = {
                                        speechKind = 3
                                        tapCount += 1
                                    },
                                    onSoundCue = { cue ->
                                        onPreviewSoundCue(cue, curAnimal)
                                    }
                                )
                            }

                            Spacer(Modifier.height(4.dp))

                            if (!hasOverlayPermission) {
                                Button(
                                    onClick = onRequestOverlayPermission,
                                    shape = CircleShape,
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(44.dp)
                                ) {
                                    Icon(Icons.Rounded.Pets, contentDescription = null)
                                    Spacer(Modifier.width(8.dp))
                                    Text(
                                        text = stringResource(R.string.permission_grant_btn),
                                        fontWeight = FontWeight.Bold
                                    )
                                }
                            } else if (!isServiceRunning) {
                                Button(
                                    onClick = onStartService,
                                    shape = CircleShape,
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(44.dp)
                                ) {
                                    Icon(Icons.Rounded.PlayArrow, contentDescription = null)
                                    Spacer(Modifier.width(8.dp))
                                    Text(
                                        text = stringResource(R.string.start_pet),
                                        fontWeight = FontWeight.Bold
                                    )
                                }
                            } else {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Button(
                                        onClick = onLaunchLaserPlay,
                                        shape = CircleShape,
                                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                                        modifier = Modifier.weight(1f)
                                    ) {
                                        Icon(Icons.Rounded.GpsFixed, contentDescription = null, modifier = Modifier.size(17.dp))
                                        Spacer(Modifier.width(5.dp))
                                        Text(
                                            text = stringResource(R.string.laser_play_btn),
                                            fontWeight = FontWeight.Bold,
                                            maxLines = 1
                                        )
                                    }
                                    FilledTonalButton(
                                        onClick = onToggleHide,
                                        shape = CircleShape,
                                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                                        modifier = Modifier.weight(1f)
                                    ) {
                                        Icon(
                                            imageVector = if (settings.petHidden) Icons.Rounded.Visibility
                                            else Icons.Rounded.VisibilityOff,
                                            contentDescription = null,
                                            modifier = Modifier.size(17.dp)
                                        )
                                        Spacer(Modifier.width(5.dp))
                                        Text(
                                            text = stringResource(if (settings.petHidden) R.string.show_pet else R.string.hide_pet),
                                            fontWeight = FontWeight.SemiBold,
                                            maxLines = 1
                                        )
                                    }
                                    FilledTonalIconButton(
                                        onClick = onStopService,
                                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                                            containerColor = MaterialTheme.colorScheme.error.copy(alpha = 0.16f),
                                            contentColor = MaterialTheme.colorScheme.error
                                        )
                                    ) {
                                        Icon(Icons.Rounded.Stop, contentDescription = stringResource(R.string.stop_pet))
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Spacer(Modifier.height(10.dp))

            // Single Vertical Screen — All Collapsible Accordion Cards (NO Horizontal Scroll!)
            Column(
                modifier = Modifier
                    .weight(1f)
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 4.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                if (!hasOverlayPermission) {
                    Surface(
                        shape = RoundedCornerShape(20.dp),
                        color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.65f),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.primary.copy(alpha = 0.25f))
                    ) {
                        Column(
                            modifier = Modifier.padding(14.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            Text(
                                text = "🐾 " + stringResource(R.string.permission_title),
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.Bold
                            )
                            Text(
                                text = stringResource(R.string.permission_disclosure),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onPrimaryContainer
                            )
                        }
                    }
                }

                // 1) KOLEKSI TEMAN (Wrap grid ke bawah, tanpa geser samping)
                CollapsibleSectionCard(
                    emoji = "🐾",
                    title = stringResource(R.string.section_character),
                    summary = activePresetName,
                    expanded = expandPresets,
                    onToggle = { expandPresets = !expandPresets }
                ) {
                    FlowRow(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        styles.forEach { item ->
                            val selected = item.id == settings.styleId &&
                                settings.customStyleJson.isBlank()
                            PresetPetChip(
                                item = item,
                                selected = selected,
                                onClick = { onSelectPreset(item.id) }
                            )
                        }
                    }
                }

                // 2) KUSTOMISASI GAYA (Hewan, Pola, Aksesoris, Warna — semua FlowRow ke bawah)
                CollapsibleSectionCard(
                    emoji = "🎨",
                    title = stringResource(R.string.section_customize),
                    summary = "${animalEmoji(curAnimal)} ${curAnimal.replaceFirstChar { it.uppercase() }} · ${curPattern.replaceFirstChar { it.uppercase() }}",
                    expanded = expandCustomize,
                    onToggle = { expandCustomize = !expandCustomize },
                    trailingBadge = if (settings.customStyleJson.isNotBlank()) {
                        {
                            FilledTonalButton(
                                onClick = { onSelectPreset(settings.styleId) },
                                shape = CircleShape,
                                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 2.dp),
                                modifier = Modifier.height(28.dp)
                            ) {
                                Icon(Icons.Rounded.Refresh, contentDescription = null, modifier = Modifier.size(13.dp))
                                Spacer(Modifier.width(3.dp))
                                Text(
                                    text = stringResource(R.string.customize_reset),
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                        }
                    } else null
                ) {
                    FlowPillGroup(
                        label = stringResource(R.string.customize_animal),
                        options = ANIMALS,
                        selectedKey = curAnimal,
                        onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "animal", it)) }
                    )

                    FlowPillGroup(
                        label = stringResource(R.string.customize_pattern),
                        options = PATTERNS,
                        selectedKey = curPattern,
                        onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "pattern", it)) }
                    )

                    FlowPillGroup(
                        label = stringResource(R.string.customize_accessory),
                        options = ACCESSORIES,
                        selectedKey = curAccessory,
                        onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "accessory", it)) }
                    )

                    FlowColorGroup(
                        label = stringResource(R.string.customize_fur_color),
                        palette = FUR_PALETTE,
                        selectedHex = curFur,
                        onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "fur", it)) }
                    )

                    if (curPattern != "solid") {
                        FlowColorGroup(
                            label = stringResource(R.string.customize_fur2_color),
                            palette = FUR_PALETTE,
                            selectedHex = curFur2,
                            onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "fur2", it)) }
                        )
                    }

                    FlowColorGroup(
                        label = stringResource(R.string.customize_eye_color),
                        palette = EYE_PALETTE,
                        selectedHex = curEye,
                        onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "eye", it)) }
                    )

                    if (curAccessory != "none") {
                        FlowColorGroup(
                            label = stringResource(R.string.customize_acc_color),
                            palette = ACC_PALETTE,
                            selectedHex = curAccColor,
                            onSelect = { onUpdateCustomStyle(updateStyleField(activeStyle, "accessoryColor", it)) }
                        )
                    }
                }

                // 3) MAINAN & EFEK KEKUATAN (FlowRow ke bawah)
                CollapsibleSectionCard(
                    emoji = "🧸",
                    title = stringResource(R.string.section_toys_powers),
                    summary = "$toyLabel · $powerLabel",
                    expanded = expandToysPowers,
                    onToggle = { expandToysPowers = !expandToysPowers }
                ) {
                    FlowPillGroup(
                        label = stringResource(R.string.customize_toy),
                        options = TOYS,
                        selectedKey = settings.toy,
                        onSelect = onSelectToy
                    )

                    FlowPillGroup(
                        label = stringResource(R.string.customize_power),
                        options = POWERS,
                        selectedKey = settings.power,
                        onSelect = onSelectPower
                    )
                }

                // 4) GAYA GERAK & KEYBOARD
                CollapsibleSectionCard(
                    emoji = "🎯",
                    title = stringResource(R.string.section_motion_kb),
                    summary = "$motionSummary · $kbSummary",
                    expanded = expandMotionKb,
                    onToggle = { expandMotionKb = !expandMotionKb }
                ) {
                    Text(
                        text = stringResource(R.string.section_movement),
                        style = MaterialTheme.typography.labelLarge,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        VisualModeCard(
                            emoji = "🎯",
                            title = stringResource(R.string.mode_tap_title),
                            desc = stringResource(R.string.mode_tap_desc),
                            selected = !settings.autoRoaming,
                            onClick = { onToggleAutoRoaming(false) },
                            modifier = Modifier.weight(1f)
                        )
                        VisualModeCard(
                            emoji = "🐾",
                            title = stringResource(R.string.mode_roam_title),
                            desc = stringResource(R.string.mode_roam_desc),
                            selected = settings.autoRoaming,
                            onClick = { onToggleAutoRoaming(true) },
                            modifier = Modifier.weight(1f)
                        )
                    }

                    Surface(
                        shape = RoundedCornerShape(16.dp),
                        color = HoneyGold.copy(alpha = if (isDark) 0.16f else 0.20f)
                    ) {
                        Row(
                            modifier = Modifier.padding(10.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text("✨", fontSize = 16.sp)
                            Spacer(Modifier.width(8.dp))
                            Text(
                                text = stringResource(R.string.laser_tip),
                                style = MaterialTheme.typography.bodySmall,
                                fontWeight = FontWeight.Medium
                            )
                        }
                    }

                    Text(
                        text = stringResource(R.string.section_keyboard),
                        style = MaterialTheme.typography.labelLarge,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        VisualModeCard(
                            emoji = "🛋️",
                            title = stringResource(R.string.kb_sit_title),
                            desc = stringResource(R.string.kb_sit_desc),
                            selected = settings.keyboardMode == NativePetBridge.KEYBOARD_MODE_SIT,
                            onClick = { onChangeKeyboardMode(NativePetBridge.KEYBOARD_MODE_SIT) },
                            modifier = Modifier.weight(1f)
                        )
                        VisualModeCard(
                            emoji = "🙈",
                            title = stringResource(R.string.kb_hide_title),
                            desc = stringResource(R.string.kb_hide_desc),
                            selected = settings.keyboardMode == NativePetBridge.KEYBOARD_MODE_HIDE,
                            onClick = { onChangeKeyboardMode(NativePetBridge.KEYBOARD_MODE_HIDE) },
                            modifier = Modifier.weight(1f)
                        )
                    }
                }

                // 5) TEMA, UKURAN, SUARA & REAKSI HP
                val activeThemeLabel = findStudioTheme(settings.studioTheme).label
                val volPct = (settings.soundVolume * 100).roundToInt()
                val comfortSummary = if (settings.smartSounds && volPct > 0) {
                    "$activeThemeLabel · ${(settings.petSize * 100).roundToInt()}% · 🔊 $volPct%"
                } else {
                    "$activeThemeLabel · ${(settings.petSize * 100).roundToInt()}% · 🔇"
                }
                CollapsibleSectionCard(
                    emoji = "⚙️",
                    title = stringResource(R.string.section_comfort_all),
                    summary = comfortSummary,
                    expanded = expandComfort,
                    onToggle = { expandComfort = !expandComfort }
                ) {
                    // Soft Studio Theme Picker
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 2.dp)
                    ) {
                        Text(
                            text = "🎨 " + stringResource(R.string.pref_studio_theme),
                            style = MaterialTheme.typography.bodyLarge,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier.padding(bottom = 8.dp)
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            STUDIO_THEMES.forEach { theme ->
                                val selected = settings.studioTheme == theme.id
                                Surface(
                                    onClick = { onSelectStudioTheme(theme.id) },
                                    shape = CircleShape,
                                    color = if (selected) MaterialTheme.colorScheme.primaryContainer
                                    else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
                                    border = BorderStroke(
                                        width = if (selected) 2.dp else 1.dp,
                                        color = if (selected) MaterialTheme.colorScheme.primary
                                        else MaterialTheme.colorScheme.outline
                                    )
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .size(18.dp)
                                                .clip(CircleShape)
                                                .background(
                                                    Brush.linearGradient(
                                                        listOf(theme.swatch, theme.swatchAccent)
                                                    )
                                                )
                                                .border(
                                                    1.dp,
                                                    MaterialTheme.colorScheme.outline.copy(alpha = 0.7f),
                                                    CircleShape
                                                )
                                        )
                                        Spacer(Modifier.width(7.dp))
                                        Text(
                                            text = theme.label,
                                            style = MaterialTheme.typography.labelMedium,
                                            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                            color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
                                            else MaterialTheme.colorScheme.onSurface
                                        )
                                    }
                                }
                            }
                        }
                    }

                    HorizontalDivider(
                        color = MaterialTheme.colorScheme.outline.copy(alpha = 0.5f),
                        modifier = Modifier.padding(vertical = 4.dp)
                    )

                    Column {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(
                                text = "📏 " + stringResource(R.string.pref_size),
                                style = MaterialTheme.typography.bodyLarge,
                                fontWeight = FontWeight.SemiBold
                            )
                            Surface(
                                shape = CircleShape,
                                color = MaterialTheme.colorScheme.primaryContainer
                            ) {
                                Text(
                                    text = "${(settings.petSize * 100).roundToInt()}%",
                                    style = MaterialTheme.typography.labelMedium,
                                    fontWeight = FontWeight.Bold,
                                    color = MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp)
                                )
                            }
                        }
                        Slider(
                            value = settings.petSize,
                            onValueChange = onChangePetSize,
                            valueRange = 0.65f..1.5f,
                            colors = SliderDefaults.colors(
                                thumbColor = MaterialTheme.colorScheme.primary,
                                activeTrackColor = MaterialTheme.colorScheme.primary
                            )
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text("🐾 S", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            Text("🐾 M", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            Text("🐾 L", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }

                    CozyToggleRow(
                        badgeBg = Color(0xFFE3F2FD),
                        badgeTint = Color(0xFF1E88E5),
                        icon = { Icon(Icons.AutoMirrored.Rounded.VolumeUp, contentDescription = null, modifier = Modifier.size(20.dp)) },
                        title = stringResource(R.string.pref_sound_title),
                        subtitle = stringResource(R.string.pref_sound_desc),
                        checked = settings.smartSounds,
                        onCheckedChange = onToggleSmartSounds
                    )

                    AnimatedVisibility(visible = settings.smartSounds) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(start = 6.dp, end = 6.dp, top = 2.dp, bottom = 4.dp)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Text(
                                    text = "🔊 " + stringResource(R.string.pref_sound_volume),
                                    style = MaterialTheme.typography.bodyMedium,
                                    fontWeight = FontWeight.SemiBold
                                )
                                Surface(
                                    shape = CircleShape,
                                    color = MaterialTheme.colorScheme.primaryContainer
                                ) {
                                    Text(
                                        text = "${(settings.soundVolume * 100).roundToInt()}%",
                                        style = MaterialTheme.typography.labelMedium,
                                        fontWeight = FontWeight.Bold,
                                        color = MaterialTheme.colorScheme.primary,
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp)
                                    )
                                }
                            }
                            Slider(
                                value = settings.soundVolume,
                                onValueChange = onChangeSoundVolume,
                                onValueChangeFinished = {
                                    onPreviewSoundVolume(curAnimal, settings.soundVolume)
                                },
                                valueRange = 0f..1f,
                                colors = SliderDefaults.colors(
                                    thumbColor = MaterialTheme.colorScheme.primary,
                                    activeTrackColor = MaterialTheme.colorScheme.primary
                                )
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Text("🔇 0%", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                Text("🔉 50%", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                Text("🔊 100%", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                    }

                    CozyToggleRow(
                        badgeBg = Color(0xFFE8F5E9),
                        badgeTint = MintActive,
                        icon = { Icon(Icons.Rounded.BatteryChargingFull, contentDescription = null, modifier = Modifier.size(20.dp)) },
                        title = stringResource(R.string.pref_battery_title),
                        subtitle = stringResource(R.string.pref_battery_desc),
                        checked = settings.batteryReactions,
                        onCheckedChange = onToggleBatteryReactions
                    )

                    CozyToggleRow(
                        badgeBg = Color(0xFFFFF3E0),
                        badgeTint = Color(0xFFEF6C00),
                        icon = { Icon(Icons.Rounded.Vibration, contentDescription = null, modifier = Modifier.size(20.dp)) },
                        title = stringResource(R.string.pref_shake_title),
                        subtitle = stringResource(R.string.pref_shake_desc),
                        checked = settings.shakeReaction,
                        onCheckedChange = onToggleShakeReaction
                    )

                    CozyToggleRow(
                        badgeBg = Color(0xFFF3E5F5),
                        badgeTint = Color(0xFF8E24AA),
                        icon = { Icon(Icons.Rounded.Fullscreen, contentDescription = null, modifier = Modifier.size(20.dp)) },
                        title = stringResource(R.string.pref_fullscreen_title),
                        subtitle = stringResource(R.string.pref_fullscreen_desc),
                        checked = settings.fullscreenAutoHide,
                        onCheckedChange = onToggleFullscreenAutoHide
                    )

                    CozyToggleRow(
                        badgeBg = Color(0xFFFFEBEE),
                        badgeTint = Color(0xFFD81B60),
                        icon = { Icon(Icons.Rounded.NotificationsActive, contentDescription = null, modifier = Modifier.size(20.dp)) },
                        title = stringResource(R.string.pref_notif_title),
                        subtitle = stringResource(R.string.pref_notif_desc),
                        checked = settings.notifReaction && hasNotifAccess,
                        onCheckedChange = { wantOn ->
                            if (wantOn && !hasNotifAccess) {
                                onOpenNotifAccessSettings()
                            } else {
                                onToggleNotifReaction(wantOn)
                            }
                        }
                    )

                    if (settings.notifReaction && !hasNotifAccess) {
                        FilledTonalButton(
                            onClick = onOpenNotifAccessSettings,
                            shape = CircleShape,
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(stringResource(R.string.pref_notif_grant), fontWeight = FontWeight.SemiBold)
                        }
                    }
                }

                // Compact About & Privacy Policy footer
                Surface(
                    shape = RoundedCornerShape(18.dp),
                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f)
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "Pet Screen v${id.my.elkhair.pocketpaws.BuildConfig.VERSION_NAME}",
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = FontWeight.Bold
                            )
                            Text(
                                text = stringResource(R.string.about_footer),
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                        Spacer(Modifier.width(8.dp))
                        FilledTonalButton(
                            onClick = onOpenPrivacyPolicy,
                            shape = CircleShape,
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
                            modifier = Modifier.height(32.dp)
                        ) {
                            Text(
                                text = stringResource(R.string.privacy_policy_btn),
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.SemiBold
                            )
                        }
                    }
                }

                Spacer(Modifier.height(20.dp))
            }
        }
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.drawPawPrint(
    center: Offset,
    radius: Float,
    color: Color
) {
    drawCircle(color = color, radius = radius, center = center)
    drawCircle(color = color, radius = radius * 0.48f, center = center + Offset(-radius * 1.15f, -radius * 0.85f))
    drawCircle(color = color, radius = radius * 0.50f, center = center + Offset(-radius * 0.40f, -radius * 1.40f))
    drawCircle(color = color, radius = radius * 0.50f, center = center + Offset(radius * 0.40f, -radius * 1.40f))
    drawCircle(color = color, radius = radius * 0.48f, center = center + Offset(radius * 1.15f, -radius * 0.85f))
}

@Composable
private fun CollapsibleSectionCard(
    emoji: String,
    title: String,
    summary: String,
    expanded: Boolean,
    onToggle: () -> Unit,
    trailingBadge: (@Composable () -> Unit)? = null,
    content: @Composable () -> Unit
) {
    Surface(
        shape = RoundedCornerShape(22.dp),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(
            width = if (expanded) 1.5.dp else 1.dp,
            color = if (expanded) MaterialTheme.colorScheme.primary.copy(alpha = 0.45f)
            else MaterialTheme.colorScheme.outline
        )
    ) {
        Column(modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable(onClick = onToggle)
                    .padding(horizontal = 16.dp, vertical = 14.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(emoji, fontSize = 20.sp)
                Spacer(Modifier.width(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.Bold
                    )
                    if (!expanded && summary.isNotBlank()) {
                        Text(
                            text = summary,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.primary,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
                if (trailingBadge != null) {
                    trailingBadge()
                    Spacer(Modifier.width(6.dp))
                }
                Icon(
                    imageVector = if (expanded) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }

            AnimatedVisibility(visible = expanded) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(start = 16.dp, end = 16.dp, bottom = 16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.55f))
                    content()
                }
            }
        }
    }
}

@Composable
private fun PresetPetChip(
    item: BuiltinStyleItem,
    selected: Boolean,
    onClick: () -> Unit
) {
    val borderColor = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline
    val bgColor = if (selected) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.65f)
    else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f)

    Row(
        modifier = Modifier
            .clip(CircleShape)
            .background(bgColor)
            .border(width = if (selected) 2.dp else 1.dp, color = borderColor, shape = CircleShape)
            .clickable(onClick = onClick)
            .padding(start = 8.dp, end = 12.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(26.dp)
                .clip(CircleShape)
                .background(
                    Brush.linearGradient(
                        listOf(parseHexColor(item.furHex), parseHexColor(item.fur2Hex))
                    )
                )
                .border(1.dp, MaterialTheme.colorScheme.surface, CircleShape)
        )
        Spacer(Modifier.width(6.dp))
        Text(text = animalEmoji(item.animal), fontSize = 13.sp)
        Spacer(Modifier.width(4.dp))
        Text(
            text = item.name,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = if (selected) FontWeight.ExtraBold else FontWeight.SemiBold
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FlowPillGroup(
    label: String,
    options: List<Pair<String, String>>,
    selectedKey: String,
    onSelect: (String) -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            options.forEach { (key, title) ->
                val selected = key == selectedKey
                Surface(
                    shape = CircleShape,
                    color = if (selected) MaterialTheme.colorScheme.primary
                    else MaterialTheme.colorScheme.surfaceVariant,
                    modifier = Modifier
                        .clip(CircleShape)
                        .clickable { onSelect(key) }
                ) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                        color = if (selected) MaterialTheme.colorScheme.onPrimary
                        else MaterialTheme.colorScheme.onSurface,
                        modifier = Modifier.padding(horizontal = 13.dp, vertical = 8.dp)
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FlowColorGroup(
    label: String,
    palette: List<String>,
    selectedHex: String,
    onSelect: (String) -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            palette.forEach { hex ->
                val color = parseHexColor(hex)
                val selected = hex.equals(selectedHex, ignoreCase = true)
                val checkTint = if (color.luminance() > 0.55f) Color.Black else Color.White
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(color)
                        .border(
                            width = if (selected) 3.dp else 1.2.dp,
                            color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline,
                            shape = CircleShape
                        )
                        .clickable { onSelect(hex) },
                    contentAlignment = Alignment.Center
                ) {
                    if (selected) {
                        Icon(
                            imageVector = Icons.Rounded.Check,
                            contentDescription = null,
                            tint = checkTint,
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun VisualModeCard(
    emoji: String,
    title: String,
    desc: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val borderColor = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline
    val bgColor = if (selected) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.55f)
    else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f)

    Column(
        modifier = modifier
            .clip(RoundedCornerShape(18.dp))
            .background(bgColor)
            .border(width = if (selected) 2.dp else 1.dp, color = borderColor, shape = RoundedCornerShape(18.dp))
            .clickable(onClick = onClick)
            .padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(5.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(emoji, fontSize = 22.sp)
            if (selected) {
                Box(
                    modifier = Modifier
                        .size(20.dp)
                        .clip(CircleShape)
                        .background(MaterialTheme.colorScheme.primary),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        Icons.Rounded.Check,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onPrimary,
                        modifier = Modifier.size(13.dp)
                    )
                }
            }
        }
        Text(
            text = title,
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.Bold
        )
        Text(
            text = desc,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            lineHeight = 16.sp
        )
    }
}

@Composable
private fun CozyToggleRow(
    badgeBg: Color,
    badgeTint: Color,
    icon: @Composable () -> Unit,
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    val isDark = isSystemInDarkTheme()
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(if (isDark) badgeTint.copy(alpha = 0.22f) else badgeBg),
            contentAlignment = Alignment.Center
        ) {
            CompositionLocalProvider(LocalContentColor provides badgeTint) {
                icon()
            }
        }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = title, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.SemiBold)
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        Spacer(Modifier.width(8.dp))
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}
