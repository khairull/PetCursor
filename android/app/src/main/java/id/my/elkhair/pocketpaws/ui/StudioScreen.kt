package id.my.elkhair.pocketpaws.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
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
import androidx.compose.material.icons.rounded.Close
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
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import id.my.elkhair.pocketpaws.R
import id.my.elkhair.pocketpaws.data.PetSettings
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import id.my.elkhair.pocketpaws.ui.theme.CUSTOM_THEME_PREFIX
import id.my.elkhair.pocketpaws.ui.theme.LocalStagePalette
import id.my.elkhair.pocketpaws.ui.theme.MintActive
import id.my.elkhair.pocketpaws.ui.theme.STUDIO_THEMES
import id.my.elkhair.pocketpaws.ui.theme.extractCustomThemeHex
import kotlinx.coroutines.delay
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.roundToInt
import kotlin.random.Random

data class BuiltinStyleItem(
    val id: String,
    val name: String,
    val animal: String,
    val furHex: String,
    val fur2Hex: String,
    val rawJson: String
)

private enum class StudioPanel {
    COLOR, ACCESSORY, ACTION, POWER, THEME, SETTINGS
}

private data class PreviewActionSpec(
    val id: String,
    val emoji: String,
    val labelRes: Int,
    val speech: String,
    val looping: Boolean
)

private val PREVIEW_ACTIONS = listOf(
    PreviewActionSpec("sit", "🪑", R.string.act_sit, "Duduk manis~ 🐾", true),
    PreviewActionSpec("sleep", "😴", R.string.act_sleep, "Zzz... 😴", true),
    PreviewActionSpec("jump", "🦘", R.string.act_jump, "Hup! Lompat! ✨", false),
    PreviewActionSpec("roll", "🤸", R.string.act_roll, "Wuuush! Salto! 🤸", true),
    PreviewActionSpec("startle", "😱", R.string.act_startle, "Kaget!! 😱", false),
    PreviewActionSpec("sneeze", "🤧", R.string.act_sneeze, "Hachoo!! 🤧", false),
    PreviewActionSpec("walk", "🚶", R.string.act_walk, "Jalan santai~ 🐾", true),
    PreviewActionSpec("run", "🏃", R.string.act_run, "Lari kencang! 💨", true),
    PreviewActionSpec("play", "🧶", R.string.act_play, "Asyik main! 🧶", true),
    PreviewActionSpec("stretch", "🧘", R.string.act_stretch, "Hooaaam~ 🧘", false),
    PreviewActionSpec("meow", "🗣️", R.string.act_meow, "Meow~! ✨", false),
    PreviewActionSpec("pet", "🥰", R.string.act_pet, "Purrrr~ Manja ♥", false),
    PreviewActionSpec("dizzy", "💫", R.string.act_dizzy, "Pusing~ @_@ 💫", false),
    PreviewActionSpec("angry", "😠", R.string.act_angry, "Grrr! Kesal! 😠", false),
    PreviewActionSpec("fall", "🙃", R.string.act_fall, "Rebahan dulu~ 🙃", false)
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

private data class AccessorySpec(
    val id: String,
    val labelRes: Int,
    val iconRes: Int,
    val slot: String, // "head" | "face" | "neck" | "back"
    val defaultColor: String
)

private val WEARABLE_ACCESSORIES = listOf(
    // Head slot (6 distinct 3D hats/headwear)
    AccessorySpec("kopiah", R.string.acc_kopiah, R.drawable.acc_kopiah, "head", "auto"),
    AccessorySpec("cap", R.string.acc_cap, R.drawable.acc_cap, "head", "auto"),
    AccessorySpec("cowboy", R.string.acc_cowboy, R.drawable.acc_cowboy, "head", "auto"),
    AccessorySpec("crown", R.string.acc_crown, R.drawable.acc_crown, "head", "auto"),
    AccessorySpec("beanie", R.string.acc_beanie, R.drawable.acc_beanie, "head", "auto"),
    AccessorySpec("headphone", R.string.acc_headphone, R.drawable.acc_headphone, "head", "auto"),
    // Face slot (4 distinct 3D eyewear shapes)
    AccessorySpec("glasses_round", R.string.acc_glasses_round, R.drawable.acc_glasses_round, "face", "auto"),
    AccessorySpec("glasses_square", R.string.acc_glasses_square, R.drawable.acc_glasses_square, "face", "auto"),
    AccessorySpec("glasses_shades", R.string.acc_glasses_shades, R.drawable.acc_glasses_shades, "face", "auto"),
    AccessorySpec("glasses_heart", R.string.acc_glasses_heart, R.drawable.acc_glasses_heart, "face", "auto"),
    // Neck slot (4 distinct 3D neckwear styles)
    AccessorySpec("bow", R.string.acc_bow, R.drawable.acc_bow, "neck", "auto"),
    AccessorySpec("tie", R.string.acc_tie, R.drawable.acc_tie, "neck", "auto"),
    AccessorySpec("collar", R.string.acc_collar, R.drawable.acc_collar, "neck", "auto"),
    AccessorySpec("scarf", R.string.acc_scarf, R.drawable.acc_scarf, "neck", "auto"),
    // Back slot (3 distinct 3D back accessories)
    AccessorySpec("cape", R.string.acc_cape, R.drawable.acc_cape, "back", "auto"),
    AccessorySpec("wings", R.string.acc_wings, R.drawable.acc_wings, "back", "auto"),
    AccessorySpec("backpack", R.string.acc_backpack, R.drawable.acc_backpack, "back", "auto")
)

private fun normalizeAccessoryId(raw: String): String = when (raw.lowercase()) {
    "glasses" -> "glasses_round"
    "santa" -> "kopiah"
    else -> raw.lowercase()
}

private fun accessorySlot(kind: String): String =
    WEARABLE_ACCESSORIES.firstOrNull { it.id == normalizeAccessoryId(kind) }?.slot ?: "neck"

private fun readWornAccessories(style: JSONObject): List<Pair<String, String>> {
    val fallbackColor = style.optString("accessoryColor", "D8392F").uppercase()
    val bySlot = LinkedHashMap<String, Pair<String, String>>()
    val arr = style.optJSONArray("accessories")
    if (arr != null && arr.length() > 0) {
        for (i in 0 until arr.length()) {
            val obj = arr.optJSONObject(i) ?: continue
            val kind = normalizeAccessoryId(obj.optString("kind", "none"))
            if (kind == "none" || WEARABLE_ACCESSORIES.none { it.id == kind }) continue
            val col = obj.optString("color", fallbackColor).ifBlank { fallbackColor }.uppercase()
            bySlot[accessorySlot(kind)] = kind to col
        }
        return bySlot.values.toList()
    }
    val legacy = normalizeAccessoryId(style.optString("accessory", "none"))
    if (legacy != "none" && WEARABLE_ACCESSORIES.any { it.id == legacy }) {
        return listOf(legacy to fallbackColor)
    }
    return emptyList()
}

private fun writeWornAccessories(base: JSONObject, items: List<Pair<String, String>>): String {
    val copy = JSONObject(base.toString())
    val arr = JSONArray()
    items.forEach { (kind, color) ->
        arr.put(
            JSONObject().apply {
                put("kind", kind)
                put("color", color.uppercase())
            }
        )
    }
    copy.put("accessories", arr)
    val first = items.firstOrNull()
    copy.put("accessory", first?.first ?: "none")
    if (first != null) {
        copy.put("accessoryColor", first.second.uppercase())
    }
    return copy.toString()
}

private val TOYS = listOf(
    "yarn" to "🧶 Yarn",
    "mouse" to "🐭 Mouse",
    "feather" to "🪶 Feather",
    "fish" to "🐟 Fish",
    "any" to "🎲 Random",
    "none" to "🚫 None"
)

private val POWERS = listOf(
    Triple("none", "✨", "None"),
    Triple("stars", "🌟", "Stars"),
    Triple("lightning", "⚡", "Lightning"),
    Triple("fire", "🔥", "Fire"),
    Triple("ice", "❄️", "Ice"),
    Triple("quake", "🌊", "Quake"),
    Triple("shadow", "🌑", "Shadow")
)

// Expanded, richer click-to-pick palettes (natural, soft pastels, and vibrant accents)
private val FUR_PALETTE = listOf(
    "1B1D24", "393E4A", "6D7685", "A9B2BF", "FFFFFF",
    "FBF5EA", "EFE2CC", "DFC197", "C89262", "8A5E3B",
    "F08C2E", "DF6D32", "B94A22", "F7C97E", "F4A6C1",
    "E97B9B", "B79CED", "8BB8E8", "79C7A3", "63B8C4"
)

private val EYE_PALETTE = listOf(
    "8CCB5E", "4BAE6F", "E8B838", "F2D24B", "58B4E8",
    "3B7DE0", "A37CF0", "F16BA8", "E8534A", "3A2A22",
    "64DFDF", "F79D65", "C084FC", "FFFFFF"
)

private val ACC_PALETTE = listOf(
    "E04238", "FF785A", "F4B942", "3EA85E", "38B2AC",
    "3B82F6", "7C5CE6", "EC5BA6", "F9A8D4", "A7F3D0",
    "BFDBFE", "FDE68A", "1E2229", "5A4A42", "9CA3AF", "FAF8F5"
)

private val POWER_PALETTE = listOf(
    "FFD166", "FF6B35", "FF4D6D", "F78FB3", "C77DFF",
    "7B2CBF", "4CC9F0", "3A86FF", "72EFDD", "52B788",
    "B5E48C", "FFE5EC", "F8961E", "FF99C8", "A0C4FF", "FFFFFF"
)

private val THEME_BG_PALETTE = listOf(
    "FF8A65", "F06292", "BA68C8", "7986CB",
    "4FC3F7", "4DB6AC", "81C784", "DCE775",
    "FFD54F", "FFB74D", "A1887F", "90A4AE"
)

private const val BASE_PREVIEW_ZOOM = 1.65f

private fun animalEmoji(animal: String): String = when (animal) {
    "dog" -> "🐶"
    "fox" -> "🦊"
    "bear" -> "🐻"
    "bunny" -> "🐰"
    else -> "🐱"
}

private fun defaultPowerHex(power: String): String = when (power) {
    "lightning" -> "4CC9F0"
    "fire" -> "FF6B35"
    "ice" -> "72EFDD"
    "quake" -> "4895EF"
    "shadow" -> "9D4EDD"
    else -> "FFD166"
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

private fun hsvToHex(hue: Float, sat: Float = 0.72f, value: Float = 0.94f): String {
    val argb = android.graphics.Color.HSVToColor(floatArrayOf(hue.coerceIn(0f, 360f), sat, value))
    return String.format("%06X", argb and 0xFFFFFF)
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
    onSelectPreset: (String, String) -> Unit,
    onUpdateCustomStyle: (String) -> Unit,
    onSelectToy: (String) -> Unit,
    onSelectPower: (String) -> Unit,
    onSelectPowerColor: (String) -> Unit,
    onChangeKeyboardMode: (Int) -> Unit,
    onToggleAutoRoaming: (Boolean) -> Unit,
    onChangePetSize: (Float) -> Unit,
    onChangePetOpacity: (Float) -> Unit,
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
    val stageColors = LocalStagePalette.current
    val styles = remember { loadBuiltinStyles() }
    val activeStyle = remember(settings.styleId, settings.customStyleJson, styles) {
        resolveActiveStyleJson(settings, styles)
    }

    // Minimalist 1-by-1 floating panel state: null = 100% pure Fullscreen Hero Pet!
    var openPanel by remember { mutableStateOf<StudioPanel?>(null) }
    var colorTarget by remember { mutableStateOf("fur") } // "fur" | "fur2" | "eye"
    var focusedAccKind by remember { mutableStateOf<String?>(null) }
    var isOrbitRotated by remember { mutableStateOf(false) }
    var resetOrbitTrigger by remember { mutableIntStateOf(0) }
    var activePreviewAction by remember { mutableStateOf("sit") }
    var previewActionTrigger by remember { mutableIntStateOf(0) }
    var customSpeech by remember { mutableStateOf("") }
    var previewZoom by remember { mutableFloatStateOf(1.0f) }
    val animatedZoom by animateFloatAsState(
        targetValue = previewZoom,
        animationSpec = tween(140),
        label = "previewZoom"
    )

    var tapCount by remember { mutableIntStateOf(0) }
    var speechKind by remember { mutableIntStateOf(0) } // 1=tap, 2=pet, 3=dizzy, 4=swipe/change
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
                4 -> "Gaya baru! ✨"
                5 -> customSpeech
                else -> when (tapCount % 3) {
                    1 -> "Purr~ ♥"
                    2 -> "Meow! ✨"
                    else -> "Nyaa~ 🐾"
                }
            }
            delay(if (speechKind == 3) 2400L else 1700L)
            speechText = ""
        }
    }

    val curAnimal = activeStyle.optString("animal", "cat")
    val curPattern = activeStyle.optString("pattern", "tuxedo")
    val curWornAccessories = remember(activeStyle) { readWornAccessories(activeStyle) }
    val effectiveFocusedAcc = focusedAccKind?.takeIf { k -> curWornAccessories.any { it.first == k } }
        ?: curWornAccessories.lastOrNull()?.first
    val curFur = activeStyle.optString("fur", "17181C").uppercase()
    val curFur2 = activeStyle.optString("fur2", "FBFAF6").uppercase()
    val curEye = activeStyle.optString("eye", "8CCB5E").uppercase()
    val curAccColor = activeStyle.optString("accessoryColor", "D8392F").uppercase()

    val curIdx = styles.indexOfFirst { it.id == settings.styleId }.coerceAtLeast(0)
    val activePresetName = if (settings.customStyleJson.isNotBlank()) {
        styles.getOrNull(curIdx)?.name?.let { "$it · Custom" } ?: "Custom"
    } else {
        styles.getOrNull(curIdx)?.name ?: "Tuxedo"
    }
    val prevPresetEmoji = if (styles.isNotEmpty()) {
        animalEmoji(styles[(curIdx - 1 + styles.size) % styles.size].animal)
    } else "🐱"
    val nextPresetEmoji = if (styles.isNotEmpty()) {
        animalEmoji(styles[(curIdx + 1) % styles.size].animal)
    } else "🐶"

    val activePowerObj = POWERS.firstOrNull { it.first == settings.power } ?: POWERS.first()
    val effectivePowerHex = if (settings.powerColor.equals("auto", ignoreCase = true) || settings.powerColor.isBlank()) {
        defaultPowerHex(settings.power)
    } else {
        settings.powerColor
    }

    fun selectPresetPreservingAccessories(target: BuiltinStyleItem) {
        if (curWornAccessories.isNotEmpty()) {
            val baseJson = runCatching { JSONObject(target.rawJson) }.getOrElse { JSONObject() }
            val merged = writeWornAccessories(baseJson, curWornAccessories)
            onSelectPreset(target.id, merged)
        } else {
            onSelectPreset(target.id, "")
        }
        speechKind = 4
        tapCount += 1
    }

    fun stepPreset(delta: Int) {
        if (styles.isEmpty()) return
        val next = (curIdx + delta + styles.size) % styles.size
        selectPresetPreservingAccessories(styles[next])
    }

    fun randomizeStyle() {
        val randAnimal = ANIMALS[Random.nextInt(ANIMALS.size)].first
        val randPattern = PATTERNS[Random.nextInt(PATTERNS.size)].first
        val randFur = FUR_PALETTE[Random.nextInt(FUR_PALETTE.size)]
        val randFur2 = FUR_PALETTE[Random.nextInt(FUR_PALETTE.size)]
        val randEye = EYE_PALETTE[Random.nextInt(EYE_PALETTE.size)]
        val randAccCount = 1 + Random.nextInt(2)
        val pickedSlots = mutableSetOf<String>()
        val randAccList = mutableListOf<Pair<String, String>>()
        WEARABLE_ACCESSORIES.shuffled().forEach { spec ->
            if (randAccList.size < randAccCount && pickedSlots.add(spec.slot)) {
                randAccList.add(spec.id to ACC_PALETTE[Random.nextInt(ACC_PALETTE.size)])
            }
        }
        val randPower = POWERS[1 + Random.nextInt(POWERS.size - 1)].first
        val randPowerCol = POWER_PALETTE[Random.nextInt(POWER_PALETTE.size)]

        val baseJson = JSONObject(activeStyle.toString()).apply {
            put("animal", randAnimal)
            put("pattern", randPattern)
            put("fur", randFur)
            put("fur2", randFur2)
            put("eye", randEye)
        }
        focusedAccKind = randAccList.lastOrNull()?.first
        onUpdateCustomStyle(writeWornAccessories(baseJson, randAccList))
        onSelectPower(randPower)
        onSelectPowerColor(randPowerCol)
        speechKind = 4
        tapCount += 1
    }

    val stageBrush = Brush.verticalGradient(
        colors = listOf(stageColors.stageTop, stageColors.stageBottom)
    )
    val panelSurfaceColor = MaterialTheme.colorScheme.surface.copy(alpha = if (isDark) 0.92f else 0.94f)
    val glassPillColor = MaterialTheme.colorScheme.surface.copy(alpha = if (isDark) 0.78f else 0.86f)

    CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onBackground) {
    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .background(stageBrush)
    ) {
        val isWide = maxWidth >= 680.dp
        val isPanelOpen = openPanel != null
        val screenH = maxHeight

        // 1) Ambient fullscreen decorative paw prints + subtle radial power aura
        val pawTint = MaterialTheme.colorScheme.primary.copy(alpha = if (isDark) 0.08f else 0.07f)
        val powerAuraColor = if (settings.power != "none") {
            parseHexColor(effectivePowerHex).copy(alpha = if (isDark) 0.24f else 0.22f)
        } else {
            Color.Transparent
        }
        Canvas(modifier = Modifier.fillMaxSize()) {
            drawPawPrint(Offset(size.width * 0.12f, size.height * 0.22f), 14f, pawTint)
            drawPawPrint(Offset(size.width * 0.84f, size.height * 0.18f), 11f, pawTint)
            drawPawPrint(Offset(size.width * 0.18f, size.height * 0.78f), 16f, pawTint)
            drawPawPrint(Offset(size.width * 0.78f, size.height * 0.74f), 12f, pawTint)
            if (powerAuraColor.alpha > 0f) {
                val centerX = if (isWide && isPanelOpen) size.width * 0.28f else size.width * 0.48f
                val centerY = if (!isWide && isPanelOpen) size.height * 0.30f else size.height * 0.48f
                drawCircle(
                    brush = Brush.radialGradient(
                        colors = listOf(powerAuraColor, Color.Transparent),
                        center = Offset(centerX, centerY),
                        radius = size.minDimension * 0.42f
                    ),
                    radius = size.minDimension * 0.42f,
                    center = Offset(centerX, centerY)
                )
            }
        }

        // 2) CENTER FULLSCREEN BIG HERO PET STAGE (Direct Swipe on Pet + Name Right Below!)
        val heroFractionW by animateFloatAsState(
            targetValue = if (isWide && isPanelOpen) 0.50f else 1.0f,
            animationSpec = tween(260),
            label = "heroW"
        )
        val heroFractionH by animateFloatAsState(
            targetValue = if (!isWide && isPanelOpen) 0.53f else 1.0f,
            animationSpec = tween(260),
            label = "heroH"
        )
        val petStageSize by animateDpAsState(
            targetValue = when {
                isWide && isPanelOpen -> 395.dp
                isWide -> 465.dp
                isPanelOpen -> 265.dp
                else -> 370.dp
            },
            animationSpec = tween(260),
            label = "petStageSize"
        )

        Box(
            modifier = Modifier
                .align(if (isWide) Alignment.CenterStart else Alignment.TopCenter)
                .fillMaxWidth(heroFractionW)
                .fillMaxHeight(heroFractionH)
                .statusBarsPadding()
                .padding(
                    top = 60.dp,
                    bottom = if (!isWide && isPanelOpen) 8.dp else 24.dp,
                    end = if (isWide && isPanelOpen) 8.dp else 56.dp,
                    start = 12.dp
                ),
            contentAlignment = Alignment.Center
        ) {
            // Clean clickable side preset switcher pills (so 1-finger drag on pet is 100% free for 360° 3D orbit!)
            if (styles.size > 1) {
                Surface(
                    shape = CircleShape,
                    color = glassPillColor.copy(alpha = 0.72f),
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.55f)),
                    shadowElevation = 2.dp,
                    modifier = Modifier
                        .align(Alignment.CenterStart)
                        .padding(start = 4.dp)
                        .clip(CircleShape)
                        .clickable { stepPreset(-1) }
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        Text(
                            text = "‹",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        Text(text = prevPresetEmoji, fontSize = 18.sp)
                    }
                }
                Surface(
                    shape = CircleShape,
                    color = glassPillColor.copy(alpha = 0.72f),
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.55f)),
                    shadowElevation = 2.dp,
                    modifier = Modifier
                        .align(Alignment.CenterEnd)
                        .padding(end = 4.dp)
                        .clip(CircleShape)
                        .clickable { stepPreset(1) }
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        Text(text = nextPresetEmoji, fontSize = 18.sp)
                        Text(
                            text = "›",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
            }

            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center
            ) {
                // Speech Bubble Pill
                Surface(
                    shape = CircleShape,
                    color = glassPillColor,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.7f)),
                    shadowElevation = 2.dp
                ) {
                    Text(
                        text = speechText.ifBlank { defaultHint },
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.Bold,
                        color = if (speechText.isNotBlank()) MaterialTheme.colorScheme.primary
                        else MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 5.dp)
                    )
                }

                Spacer(Modifier.height(4.dp))

                // BIG INTERACTIVE 3D PET (Drag anywhere to orbit 360° & tilt up/down, pinch to zoom, tap/2x tap!)
                Box(
                    modifier = Modifier.size(petStageSize),
                    contentAlignment = Alignment.Center
                ) {
                    val shadowW = (petStageSize * 0.54f * animatedZoom).coerceIn(88.dp, petStageSize * 0.88f)
                    val shadowH = (26.dp * animatedZoom).coerceIn(14.dp, 38.dp)
                    Canvas(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .padding(bottom = 16.dp)
                            .size(width = shadowW, height = shadowH)
                    ) {
                        drawOval(color = Color.Black.copy(alpha = if (isDark) 0.28f else 0.11f))
                    }
                    PetPreviewView(
                        styleId = settings.styleId,
                        customStyleJson = settings.customStyleJson,
                        toy = settings.toy,
                        power = settings.power,
                        powerColor = settings.powerColor,
                        petSize = (BASE_PREVIEW_ZOOM * animatedZoom).coerceIn(0.65f, 2.8f),
                        resetOrbitTrigger = resetOrbitTrigger,
                        previewAction = activePreviewAction,
                        previewActionTrigger = previewActionTrigger,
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
                        onOrbitChanged = { rotated -> isOrbitRotated = rotated },
                        onPinchZoom = { factor ->
                            previewZoom = (previewZoom * factor).coerceIn(0.50f, 1.65f)
                        },
                        onSoundCue = { cue -> onPreviewSoundCue(cue, curAnimal) }
                    )
                }

                // PET NAME CLEANLY RIGHT UNDERNEATH THE PET
                Text(
                    text = activePresetName,
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.ExtraBold,
                    color = MaterialTheme.colorScheme.onBackground,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                val metaLine = buildString {
                    append(curAnimal.replaceFirstChar { it.uppercase() })
                    append(" · ")
                    append(curPattern.replaceFirstChar { it.uppercase() })
                    if (settings.power != "none") {
                        append(" · ${activePowerObj.second} ${activePowerObj.third}")
                    }
                }
                Text(
                    text = metaLine,
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )

                // Minimal clickable swipe progress dots directly under the pet's name
                if (styles.isNotEmpty()) {
                    Spacer(Modifier.height(8.dp))
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        styles.forEachIndexed { idx, item ->
                            val isSelected = idx == curIdx
                            val dotW by animateDpAsState(
                                targetValue = if (isSelected) 20.dp else 7.dp,
                                animationSpec = tween(200),
                                label = "dotW"
                            )
                            Box(
                                modifier = Modifier
                                    .height(7.dp)
                                    .width(dotW)
                                    .clip(CircleShape)
                                    .background(
                                        if (isSelected) MaterialTheme.colorScheme.primary
                                        else MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.28f)
                                    )
                                    .clickable {
                                        selectPresetPreservingAccessories(item)
                                    }
                            )
                        }
                    }
                }
            }
            // Subtle Floating Zoom & 360° Reset View Pill
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                modifier = Modifier
                    .align(Alignment.BottomStart)
                    .navigationBarsPadding()
                    .padding(start = 6.dp, bottom = 4.dp)
            ) {
                Surface(
                    shape = CircleShape,
                    color = glassPillColor,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.7f)),
                    shadowElevation = 2.dp
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.padding(horizontal = 4.dp, vertical = 2.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .clip(CircleShape)
                                .clickable {
                                    previewZoom = (previewZoom - 0.15f).coerceIn(0.50f, 1.65f)
                                },
                            contentAlignment = Alignment.Center
                        ) {
                            Text(
                                text = "−",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.ExtraBold,
                                color = MaterialTheme.colorScheme.onSurface
                            )
                        }
                        Box(
                            modifier = Modifier
                                .clip(CircleShape)
                                .clickable { previewZoom = 1.0f }
                                .padding(horizontal = 6.dp, vertical = 4.dp),
                            contentAlignment = Alignment.Center
                        ) {
                            Text(
                                text = "${(previewZoom * 100).roundToInt()}%",
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.Bold,
                                color = if (kotlin.math.abs(previewZoom - 1.0f) > 0.03f)
                                    MaterialTheme.colorScheme.primary
                                else MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .clip(CircleShape)
                                .clickable {
                                    previewZoom = (previewZoom + 0.15f).coerceIn(0.50f, 1.65f)
                                },
                            contentAlignment = Alignment.Center
                        ) {
                            Text(
                                text = "+",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.ExtraBold,
                                color = MaterialTheme.colorScheme.onSurface
                            )
                        }
                    }
                }
                // Compact 360° Reset Angle button
                Surface(
                    shape = CircleShape,
                    color = if (isOrbitRotated) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.92f)
                    else glassPillColor,
                    border = BorderStroke(
                        1.dp,
                        if (isOrbitRotated) MaterialTheme.colorScheme.primary.copy(alpha = 0.7f)
                        else MaterialTheme.colorScheme.outline.copy(alpha = 0.7f)
                    ),
                    shadowElevation = 2.dp,
                    modifier = Modifier
                        .clip(CircleShape)
                        .clickable {
                            resetOrbitTrigger += 1
                            isOrbitRotated = false
                            previewZoom = 1.0f
                        }
                ) {
                    Text(
                        text = "↻ 360°",
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.Bold,
                        color = if (isOrbitRotated) MaterialTheme.colorScheme.onPrimaryContainer
                        else MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 9.dp)
                    )
                }
            }
        }

        // 3) TOP FLOATING MINIMAL HUD (Transparent overlay, zero bulky top box)
        Row(
            modifier = Modifier
                .align(Alignment.TopCenter)
                .fillMaxWidth()
                .statusBarsPadding()
                .padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            // Compact Brand + Active Status Dot Pill
            Surface(
                shape = CircleShape,
                color = glassPillColor,
                contentColor = MaterialTheme.colorScheme.onSurface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.7f)),
                shadowElevation = 2.dp
            ) {
                Row(
                    modifier = Modifier.padding(start = 6.dp, end = 12.dp, top = 5.dp, bottom = 5.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Surface(
                        shape = CircleShape,
                        color = Color(0xFF191A1F),
                        modifier = Modifier.size(28.dp)
                    ) {
                        Image(
                            painter = painterResource(id = R.drawable.ic_app_logo),
                            contentDescription = null,
                            modifier = Modifier.fillMaxSize()
                        )
                    }
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = stringResource(R.string.app_name),
                        style = MaterialTheme.typography.titleSmall,
                        fontWeight = FontWeight.ExtraBold
                    )
                    Spacer(Modifier.width(7.dp))
                    val dotCol by animateColorAsState(
                        if (isServiceRunning) MintActive else MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.45f),
                        label = "dotCol"
                    )
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .clip(CircleShape)
                            .background(dotCol)
                    )
                }
            }

            // Right Floating Primary Controls: Randomize + Call/Laser/Hide/Stop
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Surface(
                    onClick = { randomizeStyle() },
                    shape = CircleShape,
                    color = glassPillColor,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.7f)),
                    shadowElevation = 2.dp,
                    modifier = Modifier.size(38.dp)
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Text("🎲", fontSize = 16.sp)
                    }
                }

                if (!hasOverlayPermission) {
                    Button(
                        onClick = onRequestOverlayPermission,
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                        modifier = Modifier.height(38.dp)
                    ) {
                        Icon(Icons.Rounded.Pets, contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text(
                            text = stringResource(R.string.permission_grant_btn),
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.Bold
                        )
                    }
                } else if (!isServiceRunning) {
                    Button(
                        onClick = onStartService,
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                        modifier = Modifier.height(38.dp)
                    ) {
                        Icon(Icons.Rounded.PlayArrow, contentDescription = null, modifier = Modifier.size(17.dp))
                        Spacer(Modifier.width(4.dp))
                        Text(
                            text = stringResource(R.string.start_pet),
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.Bold
                        )
                    }
                } else {
                    Button(
                        onClick = onLaunchLaserPlay,
                        shape = CircleShape,
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                        modifier = Modifier.height(38.dp)
                    ) {
                        Icon(Icons.Rounded.GpsFixed, contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(4.dp))
                        Text(
                            text = stringResource(R.string.laser_play_btn),
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.Bold
                        )
                    }
                    Surface(
                        onClick = onToggleHide,
                        shape = CircleShape,
                        color = glassPillColor,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.7f)),
                        shadowElevation = 2.dp,
                        modifier = Modifier.size(38.dp)
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                imageVector = if (settings.petHidden) Icons.Rounded.Visibility else Icons.Rounded.VisibilityOff,
                                contentDescription = stringResource(if (settings.petHidden) R.string.show_pet else R.string.hide_pet),
                                modifier = Modifier.size(18.dp)
                            )
                        }
                    }
                    FilledTonalIconButton(
                        onClick = onStopService,
                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                            containerColor = MaterialTheme.colorScheme.error.copy(alpha = 0.18f),
                            contentColor = MaterialTheme.colorScheme.error
                        ),
                        modifier = Modifier.size(38.dp)
                    ) {
                        Icon(Icons.Rounded.Stop, contentDescription = stringResource(R.string.stop_pet), modifier = Modifier.size(18.dp))
                    }
                }
            }
        }

        // 4) RIGHT-EDGE FLOATING VERTICAL ICON DOCK (5 clean buttons, open 1-by-1!)
        val dockTopPadding by animateDpAsState(
            targetValue = if (!isWide && isPanelOpen) 72.dp else 0.dp,
            animationSpec = tween(240),
            label = "dockTop"
        )
        Column(
            modifier = Modifier
                .align(if (!isWide && isPanelOpen) Alignment.TopEnd else Alignment.CenterEnd)
                .statusBarsPadding()
                .padding(end = 12.dp, top = dockTopPadding),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            DockIconButton(
                emoji = "🎨",
                label = stringResource(R.string.dock_color),
                selected = openPanel == StudioPanel.COLOR,
                glassColor = glassPillColor,
                onClick = { openPanel = if (openPanel == StudioPanel.COLOR) null else StudioPanel.COLOR }
            )
            DockIconButton(
                emoji = "🎀",
                label = stringResource(R.string.dock_acc),
                selected = openPanel == StudioPanel.ACCESSORY,
                glassColor = glassPillColor,
                onClick = { openPanel = if (openPanel == StudioPanel.ACCESSORY) null else StudioPanel.ACCESSORY }
            )
            DockIconButton(
                emoji = "🎭",
                label = stringResource(R.string.dock_action),
                selected = openPanel == StudioPanel.ACTION,
                glassColor = glassPillColor,
                onClick = { openPanel = if (openPanel == StudioPanel.ACTION) null else StudioPanel.ACTION }
            )
            DockIconButton(
                emoji = "⚡",
                label = stringResource(R.string.dock_power),
                selected = openPanel == StudioPanel.POWER,
                glassColor = glassPillColor,
                onClick = { openPanel = if (openPanel == StudioPanel.POWER) null else StudioPanel.POWER }
            )
            DockIconButton(
                emoji = "🖌️",
                label = stringResource(R.string.dock_theme),
                selected = openPanel == StudioPanel.THEME,
                glassColor = glassPillColor,
                onClick = { openPanel = if (openPanel == StudioPanel.THEME) null else StudioPanel.THEME }
            )
            DockIconButton(
                emoji = "⚙️",
                label = stringResource(R.string.dock_settings),
                selected = openPanel == StudioPanel.SETTINGS,
                glassColor = glassPillColor,
                onClick = { openPanel = if (openPanel == StudioPanel.SETTINGS) null else StudioPanel.SETTINGS }
            )
        }

        // 5) FLOATING POPOVER PANEL (Opens ONLY 1 at a time: Side Panel on Tablet, Bottom Card on Phone!)
        if (isWide) {
            AnimatedVisibility(
                visible = openPanel != null,
                enter = fadeIn(tween(200)) + slideInHorizontally(tween(240)) { it / 3 },
                exit = fadeOut(tween(160)) + slideOutHorizontally(tween(200)) { it / 3 },
                modifier = Modifier
                    .align(Alignment.CenterEnd)
                    .statusBarsPadding()
                    .navigationBarsPadding()
                    .padding(top = 64.dp, bottom = 16.dp, end = 78.dp)
                    .width(385.dp)
                    .heightIn(max = (screenH - 96.dp).coerceAtLeast(320.dp))
            ) {
                openPanel?.let { panel ->
                    FloatingPanelCard(
                        panel = panel,
                        surfaceColor = panelSurfaceColor,
                        onClose = { openPanel = null }
                    ) {
                        PanelContent(
                            panel = panel,
                            settings = settings,
                            hasNotifAccess = hasNotifAccess,
                            activeStyle = activeStyle,
                            curAnimal = curAnimal,
                            curPattern = curPattern,
                            wornAccessories = curWornAccessories,
                            focusedAccKind = effectiveFocusedAcc,
                            onChangeFocusedAcc = { focusedAccKind = it },
                            activePreviewAction = activePreviewAction,
                            onTriggerPreviewAction = { spec ->
                                activePreviewAction = spec.id
                                previewActionTrigger += 1
                                customSpeech = spec.speech
                                speechKind = 5
                                tapCount += 1
                            },
                            curFur = curFur,
                            curFur2 = curFur2,
                            curEye = curEye,
                            curAccColor = curAccColor,
                            colorTarget = colorTarget,
                            onChangeColorTarget = { colorTarget = it },
                            onSelectPreset = { id -> onSelectPreset(id, "") },
                            onUpdateCustomStyle = onUpdateCustomStyle,
                            onSelectToy = onSelectToy,
                            onSelectPower = onSelectPower,
                            onSelectPowerColor = onSelectPowerColor,
                            onSelectStudioTheme = onSelectStudioTheme,
                            onChangePetSize = onChangePetSize,
                            onChangePetOpacity = onChangePetOpacity,
                            onChangeKeyboardMode = onChangeKeyboardMode,
                            onToggleAutoRoaming = onToggleAutoRoaming,
                            onToggleSmartSounds = onToggleSmartSounds,
                            onChangeSoundVolume = onChangeSoundVolume,
                            onPreviewSoundVolume = onPreviewSoundVolume,
                            onToggleBatteryReactions = onToggleBatteryReactions,
                            onToggleShakeReaction = onToggleShakeReaction,
                            onToggleFullscreenAutoHide = onToggleFullscreenAutoHide,
                            onToggleNotifReaction = onToggleNotifReaction,
                            onOpenNotifAccessSettings = onOpenNotifAccessSettings,
                            onOpenPrivacyPolicy = onOpenPrivacyPolicy
                        )
                    }
                }
            }
        } else {
            AnimatedVisibility(
                visible = openPanel != null,
                enter = fadeIn(tween(200)) + slideInVertically(tween(240)) { it / 2 },
                exit = fadeOut(tween(160)) + slideOutVertically(tween(200)) { it / 2 },
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .navigationBarsPadding()
                    .padding(horizontal = 12.dp, vertical = 10.dp)
                    .fillMaxWidth()
                    .heightIn(max = (screenH * 0.46f).coerceAtLeast(240.dp))
            ) {
                openPanel?.let { panel ->
                    FloatingPanelCard(
                        panel = panel,
                        surfaceColor = panelSurfaceColor,
                        onClose = { openPanel = null }
                    ) {
                        PanelContent(
                            panel = panel,
                            settings = settings,
                            hasNotifAccess = hasNotifAccess,
                            activeStyle = activeStyle,
                            curAnimal = curAnimal,
                            curPattern = curPattern,
                            wornAccessories = curWornAccessories,
                            focusedAccKind = effectiveFocusedAcc,
                            onChangeFocusedAcc = { focusedAccKind = it },
                            activePreviewAction = activePreviewAction,
                            onTriggerPreviewAction = { spec ->
                                activePreviewAction = spec.id
                                previewActionTrigger += 1
                                customSpeech = spec.speech
                                speechKind = 5
                                tapCount += 1
                            },
                            curFur = curFur,
                            curFur2 = curFur2,
                            curEye = curEye,
                            curAccColor = curAccColor,
                            colorTarget = colorTarget,
                            onChangeColorTarget = { colorTarget = it },
                            onSelectPreset = { id -> onSelectPreset(id, "") },
                            onUpdateCustomStyle = onUpdateCustomStyle,
                            onSelectToy = onSelectToy,
                            onSelectPower = onSelectPower,
                            onSelectPowerColor = onSelectPowerColor,
                            onSelectStudioTheme = onSelectStudioTheme,
                            onChangePetSize = onChangePetSize,
                            onChangePetOpacity = onChangePetOpacity,
                            onChangeKeyboardMode = onChangeKeyboardMode,
                            onToggleAutoRoaming = onToggleAutoRoaming,
                            onToggleSmartSounds = onToggleSmartSounds,
                            onChangeSoundVolume = onChangeSoundVolume,
                            onPreviewSoundVolume = onPreviewSoundVolume,
                            onToggleBatteryReactions = onToggleBatteryReactions,
                            onToggleShakeReaction = onToggleShakeReaction,
                            onToggleFullscreenAutoHide = onToggleFullscreenAutoHide,
                            onToggleNotifReaction = onToggleNotifReaction,
                            onOpenNotifAccessSettings = onOpenNotifAccessSettings,
                            onOpenPrivacyPolicy = onOpenPrivacyPolicy
                        )
                    }
                }
            }
        }
    }
    }
}

@Composable
private fun DockIconButton(
    emoji: String,
    label: String,
    selected: Boolean,
    glassColor: Color,
    onClick: () -> Unit
) {
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(18.dp),
        color = if (selected) MaterialTheme.colorScheme.primary else glassColor,
        border = BorderStroke(
            width = if (selected) 2.dp else 1.dp,
            color = if (selected) MaterialTheme.colorScheme.primary
            else MaterialTheme.colorScheme.outline.copy(alpha = 0.75f)
        ),
        shadowElevation = if (selected) 6.dp else 2.dp,
        modifier = Modifier.size(width = 54.dp, height = 54.dp)
    ) {
        Column(
            modifier = Modifier.fillMaxSize(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center
        ) {
            Text(emoji, fontSize = 18.sp)
            Text(
                text = label,
                fontSize = 9.5.sp,
                lineHeight = 11.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                color = if (selected) MaterialTheme.colorScheme.onPrimary
                else MaterialTheme.colorScheme.onSurface
            )
        }
    }
}

@Composable
private fun FloatingPanelCard(
    panel: StudioPanel,
    surfaceColor: Color,
    onClose: () -> Unit,
    content: @Composable () -> Unit
) {
    val (emoji, title) = when (panel) {
        StudioPanel.COLOR -> "🎨" to stringResource(R.string.section_customize)
        StudioPanel.ACCESSORY -> "🎀" to stringResource(R.string.customize_accessory)
        StudioPanel.ACTION -> "🎭" to stringResource(R.string.section_actions)
        StudioPanel.POWER -> "⚡" to stringResource(R.string.section_toys_powers)
        StudioPanel.THEME -> "🖌️" to stringResource(R.string.pref_studio_theme)
        StudioPanel.SETTINGS -> "⚙️" to stringResource(R.string.dock_settings)
    }

    Surface(
        shape = RoundedCornerShape(26.dp),
        color = surfaceColor,
        contentColor = MaterialTheme.colorScheme.onSurface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.85f)),
        shadowElevation = 10.dp
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 14.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(emoji, fontSize = 18.sp)
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.ExtraBold
                    )
                }
                Surface(
                    onClick = onClose,
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    modifier = Modifier.size(30.dp)
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            Icons.Rounded.Close,
                            contentDescription = "Close",
                            modifier = Modifier.size(16.dp),
                            tint = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
            }

            Spacer(Modifier.height(10.dp))

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                content()
                Spacer(Modifier.height(4.dp))
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PanelContent(
    panel: StudioPanel,
    settings: PetSettings,
    hasNotifAccess: Boolean,
    activeStyle: JSONObject,
    curAnimal: String,
    curPattern: String,
    wornAccessories: List<Pair<String, String>>,
    focusedAccKind: String?,
    onChangeFocusedAcc: (String?) -> Unit,
    activePreviewAction: String,
    onTriggerPreviewAction: (PreviewActionSpec) -> Unit,
    curFur: String,
    curFur2: String,
    curEye: String,
    curAccColor: String,
    colorTarget: String,
    onChangeColorTarget: (String) -> Unit,
    onSelectPreset: (String) -> Unit,
    onUpdateCustomStyle: (String) -> Unit,
    onSelectToy: (String) -> Unit,
    onSelectPower: (String) -> Unit,
    onSelectPowerColor: (String) -> Unit,
    onSelectStudioTheme: (String) -> Unit,
    onChangePetSize: (Float) -> Unit,
    onChangePetOpacity: (Float) -> Unit,
    onChangeKeyboardMode: (Int) -> Unit,
    onToggleAutoRoaming: (Boolean) -> Unit,
    onToggleSmartSounds: (Boolean) -> Unit,
    onChangeSoundVolume: (Float) -> Unit,
    onPreviewSoundVolume: (String, Float) -> Unit,
    onToggleBatteryReactions: (Boolean) -> Unit,
    onToggleShakeReaction: (Boolean) -> Unit,
    onToggleFullscreenAutoHide: (Boolean) -> Unit,
    onToggleNotifReaction: (Boolean) -> Unit,
    onOpenNotifAccessSettings: () -> Unit,
    onOpenPrivacyPolicy: () -> Unit
) {
    when (panel) {
        StudioPanel.ACTION -> {
            Text(
                text = stringResource(R.string.action_preview_hint),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                PREVIEW_ACTIONS.chunked(3).forEach { rowItems ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        rowItems.forEach { spec ->
                            val isActive = spec.looping && activePreviewAction == spec.id
                            Surface(
                                onClick = { onTriggerPreviewAction(spec) },
                                shape = RoundedCornerShape(16.dp),
                                color = if (isActive) MaterialTheme.colorScheme.primaryContainer
                                else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.6f),
                                contentColor = if (isActive) MaterialTheme.colorScheme.onPrimaryContainer
                                else MaterialTheme.colorScheme.onSurface,
                                border = BorderStroke(
                                    width = if (isActive) 2.dp else 1.dp,
                                    color = if (isActive) MaterialTheme.colorScheme.primary
                                    else MaterialTheme.colorScheme.outline.copy(alpha = 0.65f)
                                ),
                                modifier = Modifier.weight(1f)
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(vertical = 10.dp, horizontal = 4.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(4.dp)
                                ) {
                                    Text(spec.emoji, fontSize = 22.sp)
                                    Text(
                                        text = stringResource(spec.labelRes),
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.Bold,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                }
                            }
                        }
                        repeat(3 - rowItems.size) {
                            Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }
        }

        StudioPanel.COLOR -> {
            // Species
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                SubLabel(stringResource(R.string.customize_animal))
                if (settings.customStyleJson.isNotBlank()) {
                    Row(
                        modifier = Modifier
                            .clip(CircleShape)
                            .clickable { onSelectPreset(settings.styleId) }
                            .padding(horizontal = 8.dp, vertical = 2.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Icon(
                            Icons.Rounded.Refresh,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.size(14.dp)
                        )
                        Spacer(Modifier.width(3.dp))
                        Text(
                            text = stringResource(R.string.customize_reset),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.primary
                        )
                    }
                }
            }
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                ANIMALS.forEach { (id, label) ->
                    CompactChip(
                        label = label,
                        selected = curAnimal == id,
                        onClick = { onUpdateCustomStyle(updateStyleField(activeStyle, "animal", id)) }
                    )
                }
            }

            // Coat Pattern
            SubLabel(stringResource(R.string.customize_pattern))
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                PATTERNS.forEach { (id, label) ->
                    CompactChip(
                        label = label,
                        selected = curPattern == id,
                        onClick = { onUpdateCustomStyle(updateStyleField(activeStyle, "pattern", id)) }
                    )
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))

            // Color Target Switcher (Bulu Utama / Bulu Pola / Mata)
            val targets = listOf(
                Triple("fur", stringResource(R.string.customize_fur_color), curFur),
                Triple("fur2", stringResource(R.string.customize_fur2_color), curFur2),
                Triple("eye", stringResource(R.string.customize_eye_color), curEye)
            )
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                targets.forEach { (id, label, hex) ->
                    val selected = colorTarget == id
                    Surface(
                        onClick = { onChangeColorTarget(id) },
                        shape = CircleShape,
                        color = if (selected) MaterialTheme.colorScheme.primaryContainer
                        else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.7f),
                        border = BorderStroke(
                            width = if (selected) 2.dp else 1.dp,
                            color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline
                        )
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(14.dp)
                                    .clip(CircleShape)
                                    .background(parseHexColor(hex))
                                    .border(1.dp, MaterialTheme.colorScheme.outline, CircleShape)
                            )
                            Spacer(Modifier.width(6.dp))
                            Text(
                                text = label,
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
                                else MaterialTheme.colorScheme.onSurface
                            )
                        }
                    }
                }
            }

            // Clickable Varied Swatch Grid + Unlimited Rainbow Hue Bar
            val activeHex = when (colorTarget) {
                "fur2" -> curFur2
                "eye" -> curEye
                else -> curFur
            }
            val activePalette = if (colorTarget == "eye") EYE_PALETTE else FUR_PALETTE
            ColorSwatchGrid(
                palette = activePalette,
                selectedHex = activeHex,
                onPick = { hex -> onUpdateCustomStyle(updateStyleField(activeStyle, colorTarget, hex)) }
            )
            RainbowSpectrumPicker(
                label = stringResource(R.string.custom_spectrum),
                onPickHex = { hex -> onUpdateCustomStyle(updateStyleField(activeStyle, colorTarget, hex)) }
            )
        }

        StudioPanel.ACCESSORY -> {
            var selectedSlotTab by remember { mutableStateOf("head") }
            val slotTabs = listOf(
                "head" to stringResource(R.string.acc_slot_head),
                "face" to stringResource(R.string.acc_slot_face),
                "neck" to stringResource(R.string.acc_slot_neck),
                "back" to stringResource(R.string.acc_slot_back)
            )

            // Helpful one-liner explaining multi-slot combo + individual coloring
            Text(
                text = "✨ " + stringResource(R.string.acc_combo_hint),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )

            // Active worn pills: tap a pill to color it individually, tap X to remove just that item!
            if (wornAccessories.isNotEmpty()) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    wornAccessories.forEach { (kind, hex) ->
                        val spec = WEARABLE_ACCESSORIES.firstOrNull { it.id == kind }
                        val isFocused = focusedAccKind == kind
                        Surface(
                            onClick = {
                                onChangeFocusedAcc(kind)
                                if (spec != null) selectedSlotTab = spec.slot
                            },
                            shape = CircleShape,
                            color = if (isFocused) MaterialTheme.colorScheme.primaryContainer
                            else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.8f),
                            border = BorderStroke(
                                width = if (isFocused) 2.dp else 1.dp,
                                color = if (isFocused) MaterialTheme.colorScheme.primary
                                else MaterialTheme.colorScheme.outline
                            )
                        ) {
                            Row(
                                modifier = Modifier.padding(start = 8.dp, end = 6.dp, top = 5.dp, bottom = 5.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            if (hex.equals("auto", ignoreCase = true)) MaterialTheme.colorScheme.primary
                                            else parseHexColor(hex)
                                        )
                                        .border(1.dp, MaterialTheme.colorScheme.outline, CircleShape)
                                )
                                Spacer(Modifier.width(5.dp))
                                Text(
                                    text = spec?.let { stringResource(it.labelRes) } ?: kind,
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = if (isFocused) FontWeight.ExtraBold else FontWeight.SemiBold,
                                    color = if (isFocused) MaterialTheme.colorScheme.onPrimaryContainer
                                    else MaterialTheme.colorScheme.onSurface
                                )
                                Spacer(Modifier.width(4.dp))
                                Icon(
                                    imageVector = Icons.Rounded.Close,
                                    contentDescription = "Remove",
                                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier
                                        .size(15.dp)
                                        .clip(CircleShape)
                                        .clickable {
                                            val next = wornAccessories.filterNot { it.first == kind }
                                            if (focusedAccKind == kind) {
                                                onChangeFocusedAcc(next.lastOrNull()?.first)
                                            }
                                            onUpdateCustomStyle(writeWornAccessories(activeStyle, next))
                                        }
                                )
                            }
                        }
                    }

                    // Clear All pill
                    Surface(
                        onClick = {
                            onChangeFocusedAcc(null)
                            onUpdateCustomStyle(writeWornAccessories(activeStyle, emptyList()))
                        },
                        shape = CircleShape,
                        color = MaterialTheme.colorScheme.error.copy(alpha = 0.12f),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.error.copy(alpha = 0.35f))
                    ) {
                        Text(
                            text = stringResource(R.string.acc_clear_all),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.error,
                            modifier = Modifier.padding(horizontal = 9.dp, vertical = 5.dp)
                        )
                    }
                }
            }

            // 4 Clean Body-Slot Tabs (Kepala / Wajah / Leher / Punggung)
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                slotTabs.forEach { (slotId, title) ->
                    val isTab = selectedSlotTab == slotId
                    val slotWorn = wornAccessories.firstOrNull { accessorySlot(it.first) == slotId }
                    Surface(
                        onClick = {
                            selectedSlotTab = slotId
                            if (slotWorn != null) onChangeFocusedAcc(slotWorn.first)
                        },
                        shape = CircleShape,
                        color = if (isTab) MaterialTheme.colorScheme.primary
                        else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.72f),
                        border = BorderStroke(
                            width = 1.dp,
                            color = if (isTab) MaterialTheme.colorScheme.primary
                            else MaterialTheme.colorScheme.outline
                        ),
                        modifier = Modifier.weight(1f)
                    ) {
                        Row(
                            modifier = Modifier.padding(vertical = 7.dp, horizontal = 4.dp),
                            horizontalArrangement = Arrangement.Center,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            if (slotWorn != null) {
                                Box(
                                    modifier = Modifier
                                        .size(7.dp)
                                        .clip(CircleShape)
                                        .background(
                                            if (slotWorn.second.equals("auto", ignoreCase = true)) Color.White
                                            else parseHexColor(slotWorn.second)
                                        )
                                        .border(0.8.dp, Color.White, CircleShape)
                                )
                                Spacer(Modifier.width(4.dp))
                            }
                            Text(
                                text = title,
                                fontSize = 11.sp,
                                fontWeight = if (isTab) FontWeight.ExtraBold else FontWeight.SemiBold,
                                color = if (isTab) MaterialTheme.colorScheme.onPrimary
                                else MaterialTheme.colorScheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }
                }
            }

            // Accurate Vector-Icon Accessory Cards for the active slot (same slot replaces; other slots stay!)
            val slotItems = WEARABLE_ACCESSORIES.filter { it.slot == selectedSlotTab }
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                slotItems.chunked(3).forEach { rowItems ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        rowItems.forEach { spec ->
                            val wornEntry = wornAccessories.firstOrNull { it.first == spec.id }
                            val isWorn = wornEntry != null
                            val isFocused = focusedAccKind == spec.id
                            Surface(
                                onClick = {
                                    if (isWorn) {
                                        if (isFocused) {
                                            val next = wornAccessories.filterNot { it.first == spec.id }
                                            onChangeFocusedAcc(next.lastOrNull()?.first)
                                            onUpdateCustomStyle(writeWornAccessories(activeStyle, next))
                                        } else {
                                            onChangeFocusedAcc(spec.id)
                                        }
                                    } else {
                                        val withoutSameSlot = wornAccessories.filterNot {
                                            accessorySlot(it.first) == spec.slot
                                        }
                                        val next = withoutSameSlot + (spec.id to spec.defaultColor)
                                        onChangeFocusedAcc(spec.id)
                                        onUpdateCustomStyle(writeWornAccessories(activeStyle, next))
                                    }
                                },
                                shape = RoundedCornerShape(16.dp),
                                color = when {
                                    isFocused -> MaterialTheme.colorScheme.primaryContainer
                                    isWorn -> MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.85f)
                                    else -> MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.62f)
                                },
                                border = BorderStroke(
                                    width = if (isFocused) 2.2.dp else if (isWorn) 1.5.dp else 1.dp,
                                    color = when {
                                        isFocused -> MaterialTheme.colorScheme.primary
                                        isWorn -> MaterialTheme.colorScheme.primary.copy(alpha = 0.55f)
                                        else -> MaterialTheme.colorScheme.outline
                                    }
                                ),
                                modifier = Modifier.weight(1f)
                            ) {
                                Box(modifier = Modifier.fillMaxWidth()) {
                                    if (wornEntry != null) {
                                        Box(
                                            modifier = Modifier
                                                .align(Alignment.TopEnd)
                                                .padding(6.dp)
                                                .size(10.dp)
                                                .clip(CircleShape)
                                                .background(
                                                    if (wornEntry.second.equals("auto", ignoreCase = true))
                                                        MaterialTheme.colorScheme.primary
                                                    else parseHexColor(wornEntry.second)
                                                )
                                                .border(1.dp, Color.White, CircleShape)
                                        )
                                    }
                                    Column(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(vertical = 8.dp, horizontal = 6.dp),
                                        horizontalAlignment = Alignment.CenterHorizontally,
                                        verticalArrangement = Arrangement.spacedBy(4.dp)
                                    ) {
                                        Image(
                                            painter = painterResource(id = spec.iconRes),
                                            contentDescription = stringResource(spec.labelRes),
                                            modifier = Modifier.size(34.dp)
                                        )
                                        Text(
                                            text = stringResource(spec.labelRes),
                                            style = MaterialTheme.typography.labelSmall,
                                            fontWeight = if (isWorn) FontWeight.ExtraBold else FontWeight.SemiBold,
                                            color = if (isWorn) MaterialTheme.colorScheme.onPrimaryContainer
                                            else MaterialTheme.colorScheme.onSurface,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                    }
                                }
                            }
                        }
                        repeat(3 - rowItems.size) {
                            Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))

            val targetAccSpec = WEARABLE_ACCESSORIES.firstOrNull { it.id == focusedAccKind }
            val targetAccHex = wornAccessories.firstOrNull { it.first == focusedAccKind }?.second ?: curAccColor
            val isTargetAuto = targetAccHex.equals("auto", ignoreCase = true)
            val applyFocusedAccColor: (String) -> Unit = { hex ->
                val cleanHex = if (hex.equals("auto", ignoreCase = true)) "auto" else hex.uppercase()
                if (focusedAccKind != null && wornAccessories.any { it.first == focusedAccKind }) {
                    val next = wornAccessories.map { (k, c) ->
                        if (k == focusedAccKind) k to cleanHex else k to c
                    }
                    onUpdateCustomStyle(writeWornAccessories(activeStyle, next))
                } else if (!cleanHex.equals("auto", ignoreCase = true)) {
                    onUpdateCustomStyle(updateStyleField(activeStyle, "accessoryColor", cleanHex))
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                SubLabel(
                    if (targetAccSpec != null) {
                        stringResource(R.string.acc_color_for, stringResource(targetAccSpec.labelRes))
                    } else {
                        stringResource(R.string.customize_acc_color)
                    }
                )
                if (targetAccSpec != null) {
                    CompactChip(
                        label = stringResource(R.string.power_color_auto),
                        selected = isTargetAuto,
                        onClick = { applyFocusedAccColor("auto") }
                    )
                }
            }

            ColorSwatchGrid(
                palette = ACC_PALETTE,
                selectedHex = if (isTargetAuto) "" else targetAccHex,
                onPick = applyFocusedAccColor
            )
            RainbowSpectrumPicker(
                label = stringResource(R.string.custom_spectrum),
                onPickHex = applyFocusedAccColor
            )
        }

        StudioPanel.POWER -> {
            // Clickable Powers Grid
            SubLabel(stringResource(R.string.customize_power))
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                POWERS.chunked(4).forEach { rowItems ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(7.dp)
                    ) {
                        rowItems.forEach { (id, emoji, label) ->
                            VisualChoiceTile(
                                emoji = emoji,
                                label = label,
                                selected = settings.power == id,
                                onClick = { onSelectPower(id) },
                                modifier = Modifier.weight(1f)
                            )
                        }
                        repeat(4 - rowItems.size) {
                            Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))

            // Colorable Power Swatches (Auto + 16 vivid glow colors + Rainbow bar!)
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                SubLabel("✨ " + stringResource(R.string.power_color_title))
                val isAuto = settings.powerColor.equals("auto", ignoreCase = true) || settings.powerColor.isBlank()
                CompactChip(
                    label = stringResource(R.string.power_color_auto),
                    selected = isAuto,
                    onClick = { onSelectPowerColor("auto") }
                )
            }
            ColorSwatchGrid(
                palette = POWER_PALETTE,
                selectedHex = settings.powerColor.uppercase(),
                onPick = { hex ->
                    onSelectPowerColor(hex)
                    if (settings.power == "none") onSelectPower("stars")
                }
            )
            RainbowSpectrumPicker(
                label = stringResource(R.string.custom_spectrum),
                onPickHex = { hex ->
                    onSelectPowerColor(hex)
                    if (settings.power == "none") onSelectPower("stars")
                }
            )

            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))

            // Clickable Toys
            SubLabel(stringResource(R.string.customize_toy))
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                TOYS.forEach { (id, label) ->
                    CompactChip(
                        label = label,
                        selected = settings.toy == id,
                        onClick = { onSelectToy(id) }
                    )
                }
            }
        }

        StudioPanel.THEME -> {
            // 2-column Soft Pastel Background & Panel Theme Picker
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                STUDIO_THEMES.chunked(2).forEach { pair ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        pair.forEach { theme ->
                            val selected = settings.studioTheme == theme.id
                            Surface(
                                onClick = { onSelectStudioTheme(theme.id) },
                                shape = RoundedCornerShape(18.dp),
                                color = if (selected) MaterialTheme.colorScheme.primaryContainer
                                else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
                                border = BorderStroke(
                                    width = if (selected) 2.dp else 1.dp,
                                    color = if (selected) MaterialTheme.colorScheme.primary
                                    else MaterialTheme.colorScheme.outline
                                ),
                                modifier = Modifier.weight(1f)
                            ) {
                                Row(
                                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(24.dp)
                                            .clip(CircleShape)
                                            .background(
                                                Brush.linearGradient(listOf(theme.swatch, theme.swatchAccent))
                                            )
                                            .border(1.dp, MaterialTheme.colorScheme.outline, CircleShape)
                                    )
                                    Spacer(Modifier.width(10.dp))
                                    Text(
                                        text = theme.label,
                                        style = MaterialTheme.typography.labelLarge,
                                        fontWeight = if (selected) FontWeight.ExtraBold else FontWeight.SemiBold,
                                        color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
                                        else MaterialTheme.colorScheme.onSurface
                                    )
                                }
                            }
                        }
                    }
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.55f))

            val customBgHex = extractCustomThemeHex(settings.studioTheme)
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                SubLabel("🎨 " + stringResource(R.string.theme_custom_bg))
                if (customBgHex != null) {
                    Surface(
                        shape = CircleShape,
                        color = MaterialTheme.colorScheme.primaryContainer,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.primary)
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(10.dp)
                                    .clip(CircleShape)
                                    .background(parseHexColor(customBgHex))
                            )
                            Spacer(Modifier.width(5.dp))
                            Text(
                                text = "#$customBgHex",
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.Bold,
                                color = MaterialTheme.colorScheme.onPrimaryContainer
                            )
                        }
                    }
                }
            }

            ColorSwatchGrid(
                palette = THEME_BG_PALETTE,
                selectedHex = customBgHex ?: "",
                onPick = { hex -> onSelectStudioTheme("$CUSTOM_THEME_PREFIX$hex") }
            )

            RainbowSpectrumPicker(
                label = stringResource(R.string.custom_spectrum),
                onPickHex = { hex -> onSelectStudioTheme("$CUSTOM_THEME_PREFIX$hex") }
            )
        }

        StudioPanel.SETTINGS -> {
            // Pet Size Slider
            Column {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = "📏 " + stringResource(R.string.pref_size),
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.SemiBold
                    )
                    Text(
                        text = "${(settings.petSize * 100).roundToInt()}%",
                        style = MaterialTheme.typography.labelMedium,
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.primary
                    )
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
            }

            // Pet Transparency Toggle (Off = 100% solid, On = max 80% safe pass-through) + Tip
            val isTransparent = settings.petOpacity < 0.99f
            CozyToggleRow(
                badgeBg = Color(0xFFE0F2F1),
                badgeTint = Color(0xFF00796B),
                icon = { Icon(Icons.Rounded.Visibility, contentDescription = null, modifier = Modifier.size(18.dp)) },
                title = stringResource(R.string.pref_transparency_title),
                subtitle = stringResource(R.string.pref_transparency_desc),
                checked = isTransparent,
                onCheckedChange = { enable -> onChangePetOpacity(if (enable) 0.80f else 1.0f) }
            )
            AnimatedVisibility(visible = isTransparent) {
                Column(modifier = Modifier.fillMaxWidth()) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Text(
                            text = "💧 " + stringResource(R.string.pref_transparency_level),
                            style = MaterialTheme.typography.labelLarge,
                            fontWeight = FontWeight.SemiBold
                        )
                        Text(
                            text = "${(settings.petOpacity.coerceIn(0.50f, 0.80f) * 100).roundToInt()}%",
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.primary
                        )
                    }
                    Slider(
                        value = settings.petOpacity.coerceIn(0.50f, 0.80f),
                        onValueChange = { v -> onChangePetOpacity(v.coerceIn(0.50f, 0.80f)) },
                        valueRange = 0.50f..0.80f,
                        colors = SliderDefaults.colors(
                            thumbColor = MaterialTheme.colorScheme.primary,
                            activeTrackColor = MaterialTheme.colorScheme.primary
                        )
                    )
                }
            }
            Surface(
                shape = RoundedCornerShape(14.dp),
                color = MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.65f)
            ) {
                Text(
                    text = "💡 " + stringResource(R.string.pref_transparency_tip),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                    modifier = Modifier.padding(10.dp)
                )
            }

            // Movement Mode
            SubLabel(stringResource(R.string.section_movement))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                ChoiceCard(
                    emoji = "🎯",
                    title = stringResource(R.string.mode_tap_title),
                    desc = stringResource(R.string.mode_tap_desc),
                    selected = !settings.autoRoaming,
                    onClick = { onToggleAutoRoaming(false) },
                    modifier = Modifier.weight(1f)
                )
                ChoiceCard(
                    emoji = "🐾",
                    title = stringResource(R.string.mode_roam_title),
                    desc = stringResource(R.string.mode_roam_desc),
                    selected = settings.autoRoaming,
                    onClick = { onToggleAutoRoaming(true) },
                    modifier = Modifier.weight(1f)
                )
            }

            // Keyboard Mode
            SubLabel(stringResource(R.string.section_keyboard))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                ChoiceCard(
                    emoji = "🛋️",
                    title = stringResource(R.string.kb_sit_title),
                    desc = stringResource(R.string.kb_sit_desc),
                    selected = settings.keyboardMode == NativePetBridge.KEYBOARD_MODE_SIT,
                    onClick = { onChangeKeyboardMode(NativePetBridge.KEYBOARD_MODE_SIT) },
                    modifier = Modifier.weight(1f)
                )
                ChoiceCard(
                    emoji = "🙈",
                    title = stringResource(R.string.kb_hide_title),
                    desc = stringResource(R.string.kb_hide_desc),
                    selected = settings.keyboardMode == NativePetBridge.KEYBOARD_MODE_HIDE,
                    onClick = { onChangeKeyboardMode(NativePetBridge.KEYBOARD_MODE_HIDE) },
                    modifier = Modifier.weight(1f)
                )
            }

            // Smart Sounds + Volume Slider
            CozyToggleRow(
                badgeBg = Color(0xFFE3F2FD),
                badgeTint = Color(0xFF1E88E5),
                icon = { Icon(Icons.AutoMirrored.Rounded.VolumeUp, contentDescription = null, modifier = Modifier.size(18.dp)) },
                title = stringResource(R.string.pref_sound_title),
                subtitle = stringResource(R.string.pref_sound_desc),
                checked = settings.smartSounds,
                onCheckedChange = onToggleSmartSounds
            )
            AnimatedVisibility(visible = settings.smartSounds) {
                Column(modifier = Modifier.fillMaxWidth()) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Text(
                            text = "🔊 " + stringResource(R.string.pref_sound_volume),
                            style = MaterialTheme.typography.labelLarge,
                            fontWeight = FontWeight.SemiBold
                        )
                        Text(
                            text = "${(settings.soundVolume * 100).roundToInt()}%",
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.primary
                        )
                    }
                    Slider(
                        value = settings.soundVolume,
                        onValueChange = onChangeSoundVolume,
                        onValueChangeFinished = { onPreviewSoundVolume(curAnimal, settings.soundVolume) },
                        valueRange = 0f..1f,
                        colors = SliderDefaults.colors(
                            thumbColor = MaterialTheme.colorScheme.primary,
                            activeTrackColor = MaterialTheme.colorScheme.primary
                        )
                    )
                }
            }

            CozyToggleRow(
                badgeBg = Color(0xFFE8F5E9),
                badgeTint = MintActive,
                icon = { Icon(Icons.Rounded.BatteryChargingFull, contentDescription = null, modifier = Modifier.size(18.dp)) },
                title = stringResource(R.string.pref_battery_title),
                subtitle = stringResource(R.string.pref_battery_desc),
                checked = settings.batteryReactions,
                onCheckedChange = onToggleBatteryReactions
            )
            CozyToggleRow(
                badgeBg = Color(0xFFFFF3E0),
                badgeTint = Color(0xFFEF6C00),
                icon = { Icon(Icons.Rounded.Vibration, contentDescription = null, modifier = Modifier.size(18.dp)) },
                title = stringResource(R.string.pref_shake_title),
                subtitle = stringResource(R.string.pref_shake_desc),
                checked = settings.shakeReaction,
                onCheckedChange = onToggleShakeReaction
            )
            CozyToggleRow(
                badgeBg = Color(0xFFF3E5F5),
                badgeTint = Color(0xFF8E24AA),
                icon = { Icon(Icons.Rounded.Fullscreen, contentDescription = null, modifier = Modifier.size(18.dp)) },
                title = stringResource(R.string.pref_fullscreen_title),
                subtitle = stringResource(R.string.pref_fullscreen_desc),
                checked = settings.fullscreenAutoHide,
                onCheckedChange = onToggleFullscreenAutoHide
            )
            CozyToggleRow(
                badgeBg = Color(0xFFFFEBEE),
                badgeTint = Color(0xFFD81B60),
                icon = { Icon(Icons.Rounded.NotificationsActive, contentDescription = null, modifier = Modifier.size(18.dp)) },
                title = stringResource(R.string.pref_notif_title),
                subtitle = stringResource(R.string.pref_notif_desc),
                checked = settings.notifReaction && hasNotifAccess,
                onCheckedChange = { wantOn ->
                    if (wantOn && !hasNotifAccess) onOpenNotifAccessSettings()
                    else onToggleNotifReaction(wantOn)
                }
            )

            // Tips & Privacy Footer
            Surface(
                shape = RoundedCornerShape(14.dp),
                color = MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.65f)
            ) {
                Text(
                    text = "✨ " + stringResource(R.string.laser_tip),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                    modifier = Modifier.padding(10.dp)
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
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
    }
}

@Composable
private fun AccessoryMiniIcon(
    kind: String,
    tint: Color,
    outlineTint: Color,
    modifier: Modifier = Modifier
) {
    Canvas(modifier = modifier) {
        val w = size.width
        val h = size.height
        val stroke = Stroke(width = w * 0.085f, cap = StrokeCap.Round, join = StrokeJoin.Round)
        val thinStroke = Stroke(width = w * 0.06f, cap = StrokeCap.Round, join = StrokeJoin.Round)
        when (kind) {
            "kopiah" -> {
                // Authentic flat-topped rounded Muslim Songkok / Peci (no visor!)
                val path = Path().apply {
                    moveTo(w * 0.16f, h * 0.76f)
                    lineTo(w * 0.20f, h * 0.30f)
                    quadraticTo(w * 0.50f, h * 0.24f, w * 0.80f, h * 0.30f)
                    lineTo(w * 0.84f, h * 0.76f)
                    quadraticTo(w * 0.50f, h * 0.84f, w * 0.16f, h * 0.76f)
                    close()
                }
                drawPath(path, color = tint)
                drawPath(path, color = outlineTint, style = thinStroke)
                // Subtle top rim highlight characteristic of velvet Songkok
                drawLine(
                    color = Color.White.copy(alpha = 0.45f),
                    start = Offset(w * 0.24f, h * 0.35f),
                    end = Offset(w * 0.76f, h * 0.35f),
                    strokeWidth = w * 0.045f,
                    cap = StrokeCap.Round
                )
            }
            "cap" -> {
                // Unmistakable Baseball Cap with curved dome + projecting front visor + top button
                val dome = Path().apply {
                    moveTo(w * 0.14f, h * 0.68f)
                    cubicTo(w * 0.14f, h * 0.26f, w * 0.68f, h * 0.26f, w * 0.72f, h * 0.68f)
                    close()
                }
                drawPath(dome, color = tint)
                drawPath(dome, color = outlineTint, style = thinStroke)
                val visor = Path().apply {
                    moveTo(w * 0.56f, h * 0.62f)
                    quadraticTo(w * 0.86f, h * 0.62f, w * 0.94f, h * 0.72f)
                    quadraticTo(w * 0.72f, h * 0.78f, w * 0.14f, h * 0.70f)
                    close()
                }
                drawPath(visor, color = tint)
                drawPath(visor, color = outlineTint, style = thinStroke)
                drawCircle(color = Color.White.copy(alpha = 0.85f), radius = w * 0.06f, center = Offset(w * 0.43f, h * 0.30f))
            }
            "cowboy" -> {
                // Wide upturned-sides Cowboy Hat with pinched crown + hatband
                val crown = Path().apply {
                    moveTo(w * 0.28f, h * 0.66f)
                    lineTo(w * 0.34f, h * 0.26f)
                    quadraticTo(w * 0.50f, h * 0.36f, w * 0.66f, h * 0.26f)
                    lineTo(w * 0.72f, h * 0.66f)
                    close()
                }
                drawPath(crown, color = tint)
                drawPath(crown, color = outlineTint, style = thinStroke)
                val brim = Path().apply {
                    moveTo(w * 0.06f, h * 0.56f)
                    quadraticTo(w * 0.50f, h * 0.84f, w * 0.94f, h * 0.56f)
                    quadraticTo(w * 0.50f, h * 0.70f, w * 0.06f, h * 0.56f)
                    close()
                }
                drawPath(brim, color = tint)
                drawPath(brim, color = outlineTint, style = thinStroke)
                drawLine(
                    color = Color.White.copy(alpha = 0.82f),
                    start = Offset(w * 0.30f, h * 0.58f),
                    end = Offset(w * 0.70f, h * 0.58f),
                    strokeWidth = w * 0.065f,
                    cap = StrokeCap.Round
                )
            }
            "crown" -> {
                val path = Path().apply {
                    moveTo(w * 0.16f, h * 0.76f)
                    lineTo(w * 0.12f, h * 0.34f)
                    lineTo(w * 0.34f, h * 0.54f)
                    lineTo(w * 0.50f, h * 0.26f)
                    lineTo(w * 0.66f, h * 0.54f)
                    lineTo(w * 0.88f, h * 0.34f)
                    lineTo(w * 0.84f, h * 0.76f)
                    close()
                }
                drawPath(path, color = tint)
                drawPath(path, color = outlineTint, style = thinStroke)
                drawCircle(color = Color.White, radius = w * 0.055f, center = Offset(w * 0.50f, h * 0.24f))
                drawCircle(color = Color.White, radius = w * 0.05f, center = Offset(w * 0.12f, h * 0.32f))
                drawCircle(color = Color.White, radius = w * 0.05f, center = Offset(w * 0.88f, h * 0.32f))
            }
            "beanie" -> {
                val dome = Path().apply {
                    moveTo(w * 0.18f, h * 0.68f)
                    cubicTo(w * 0.18f, h * 0.26f, w * 0.82f, h * 0.26f, w * 0.82f, h * 0.68f)
                    close()
                }
                drawPath(dome, color = tint)
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.14f, h * 0.62f),
                    size = Size(w * 0.72f, h * 0.20f),
                    cornerRadius = CornerRadius(w * 0.08f, w * 0.08f)
                )
                drawRoundRect(
                    color = outlineTint,
                    topLeft = Offset(w * 0.14f, h * 0.62f),
                    size = Size(w * 0.72f, h * 0.20f),
                    cornerRadius = CornerRadius(w * 0.08f, w * 0.08f),
                    style = thinStroke
                )
                drawCircle(color = Color.White, radius = w * 0.11f, center = Offset(w * 0.50f, h * 0.22f))
                drawCircle(color = outlineTint, radius = w * 0.11f, center = Offset(w * 0.50f, h * 0.22f), style = thinStroke)
            }
            "glasses_round" -> {
                drawCircle(color = tint, radius = w * 0.17f, center = Offset(w * 0.28f, h * 0.52f), style = stroke)
                drawCircle(color = tint, radius = w * 0.17f, center = Offset(w * 0.72f, h * 0.52f), style = stroke)
                drawLine(color = tint, start = Offset(w * 0.45f, h * 0.52f), end = Offset(w * 0.55f, h * 0.52f), strokeWidth = w * 0.08f, cap = StrokeCap.Round)
            }
            "glasses_square" -> {
                drawRoundRect(color = tint, topLeft = Offset(w * 0.10f, h * 0.36f), size = Size(w * 0.34f, h * 0.30f), cornerRadius = CornerRadius(w * 0.04f), style = stroke)
                drawRoundRect(color = tint, topLeft = Offset(w * 0.56f, h * 0.36f), size = Size(w * 0.34f, h * 0.30f), cornerRadius = CornerRadius(w * 0.04f), style = stroke)
                drawLine(color = tint, start = Offset(w * 0.44f, h * 0.48f), end = Offset(w * 0.56f, h * 0.48f), strokeWidth = w * 0.08f, cap = StrokeCap.Round)
            }
            "glasses_shades" -> {
                drawRoundRect(color = Color(0xFF1C2029), topLeft = Offset(w * 0.09f, h * 0.36f), size = Size(w * 0.36f, h * 0.30f), cornerRadius = CornerRadius(w * 0.07f))
                drawRoundRect(color = Color(0xFF1C2029), topLeft = Offset(w * 0.55f, h * 0.36f), size = Size(w * 0.36f, h * 0.30f), cornerRadius = CornerRadius(w * 0.07f))
                drawRoundRect(color = tint, topLeft = Offset(w * 0.09f, h * 0.36f), size = Size(w * 0.36f, h * 0.30f), cornerRadius = CornerRadius(w * 0.07f), style = stroke)
                drawRoundRect(color = tint, topLeft = Offset(w * 0.55f, h * 0.36f), size = Size(w * 0.36f, h * 0.30f), cornerRadius = CornerRadius(w * 0.07f), style = stroke)
                drawLine(color = tint, start = Offset(w * 0.45f, h * 0.44f), end = Offset(w * 0.55f, h * 0.44f), strokeWidth = w * 0.09f, cap = StrokeCap.Round)
                drawLine(color = Color.White.copy(alpha = 0.55f), start = Offset(w * 0.16f, h * 0.45f), end = Offset(w * 0.25f, h * 0.58f), strokeWidth = w * 0.05f, cap = StrokeCap.Round)
                drawLine(color = Color.White.copy(alpha = 0.55f), start = Offset(w * 0.62f, h * 0.45f), end = Offset(w * 0.71f, h * 0.58f), strokeWidth = w * 0.05f, cap = StrokeCap.Round)
            }
            "glasses_heart" -> {
                fun drawHeart(cx: Float) {
                    val p = Path().apply {
                        moveTo(cx, h * 0.45f)
                        cubicTo(cx - w * 0.07f, h * 0.32f, cx - w * 0.20f, h * 0.38f, cx - w * 0.17f, h * 0.52f)
                        lineTo(cx, h * 0.68f)
                        lineTo(cx + w * 0.17f, h * 0.52f)
                        cubicTo(cx + w * 0.20f, h * 0.38f, cx + w * 0.07f, h * 0.32f, cx, h * 0.45f)
                        close()
                    }
                    drawPath(p, color = tint, style = thinStroke)
                }
                drawHeart(w * 0.27f)
                drawHeart(w * 0.73f)
                drawLine(color = tint, start = Offset(w * 0.44f, h * 0.48f), end = Offset(w * 0.56f, h * 0.48f), strokeWidth = w * 0.07f, cap = StrokeCap.Round)
            }
            "bow" -> {
                val leftWing = Path().apply {
                    moveTo(w * 0.48f, h * 0.50f)
                    lineTo(w * 0.14f, h * 0.26f)
                    lineTo(w * 0.14f, h * 0.74f)
                    close()
                }
                val rightWing = Path().apply {
                    moveTo(w * 0.52f, h * 0.50f)
                    lineTo(w * 0.86f, h * 0.26f)
                    lineTo(w * 0.86f, h * 0.74f)
                    close()
                }
                drawPath(leftWing, color = tint)
                drawPath(rightWing, color = tint)
                drawCircle(color = Color.White, radius = w * 0.09f, center = Offset(w * 0.50f, h * 0.50f))
                drawCircle(color = outlineTint, radius = w * 0.09f, center = Offset(w * 0.50f, h * 0.50f), style = thinStroke)
            }
            "tie" -> {
                val knot = Path().apply {
                    moveTo(w * 0.38f, h * 0.14f)
                    lineTo(w * 0.62f, h * 0.14f)
                    lineTo(w * 0.56f, h * 0.30f)
                    lineTo(w * 0.44f, h * 0.30f)
                    close()
                }
                val blade = Path().apply {
                    moveTo(w * 0.44f, h * 0.30f)
                    lineTo(w * 0.56f, h * 0.30f)
                    lineTo(w * 0.64f, h * 0.72f)
                    lineTo(w * 0.50f, h * 0.90f)
                    lineTo(w * 0.36f, h * 0.72f)
                    close()
                }
                drawPath(knot, color = tint)
                drawPath(blade, color = tint)
                drawPath(blade, color = outlineTint, style = thinStroke)
            }
            "collar" -> {
                drawArc(
                    color = tint,
                    startAngle = 15f,
                    sweepAngle = 150f,
                    useCenter = false,
                    topLeft = Offset(w * 0.12f, h * 0.22f),
                    size = Size(w * 0.76f, h * 0.46f),
                    style = Stroke(width = w * 0.13f, cap = StrokeCap.Round)
                )
                drawCircle(color = Color(0xFFF4B942), radius = w * 0.13f, center = Offset(w * 0.50f, h * 0.72f))
                drawCircle(color = outlineTint, radius = w * 0.13f, center = Offset(w * 0.50f, h * 0.72f), style = thinStroke)
            }
            "scarf" -> {
                drawRoundRect(color = tint, topLeft = Offset(w * 0.16f, h * 0.24f), size = Size(w * 0.68f, h * 0.24f), cornerRadius = CornerRadius(w * 0.10f))
                drawRoundRect(color = tint, topLeft = Offset(w * 0.54f, h * 0.40f), size = Size(w * 0.22f, h * 0.46f), cornerRadius = CornerRadius(w * 0.06f))
                drawLine(color = Color.White.copy(alpha = 0.8f), start = Offset(w * 0.56f, h * 0.74f), end = Offset(w * 0.74f, h * 0.74f), strokeWidth = w * 0.06f, cap = StrokeCap.Round)
            }
            "cape" -> {
                val p = Path().apply {
                    moveTo(w * 0.34f, h * 0.18f)
                    lineTo(w * 0.66f, h * 0.18f)
                    quadraticTo(w * 0.84f, h * 0.55f, w * 0.88f, h * 0.84f)
                    quadraticTo(w * 0.50f, h * 0.76f, w * 0.12f, h * 0.84f)
                    quadraticTo(w * 0.16f, h * 0.55f, w * 0.34f, h * 0.18f)
                    close()
                }
                drawPath(p, color = tint)
                drawPath(p, color = outlineTint, style = thinStroke)
            }
            "wings" -> {
                val lw = Path().apply {
                    moveTo(w * 0.48f, h * 0.56f)
                    cubicTo(w * 0.30f, h * 0.16f, w * 0.06f, h * 0.26f, w * 0.12f, h * 0.52f)
                    quadraticTo(w * 0.18f, h * 0.74f, w * 0.46f, h * 0.66f)
                    close()
                }
                val rw = Path().apply {
                    moveTo(w * 0.52f, h * 0.56f)
                    cubicTo(w * 0.70f, h * 0.16f, w * 0.94f, h * 0.26f, w * 0.88f, h * 0.52f)
                    quadraticTo(w * 0.82f, h * 0.74f, w * 0.54f, h * 0.66f)
                    close()
                }
                drawPath(lw, color = tint)
                drawPath(rw, color = tint)
                drawPath(lw, color = outlineTint, style = thinStroke)
                drawPath(rw, color = outlineTint, style = thinStroke)
            }
            "backpack" -> {
                drawRoundRect(color = tint, topLeft = Offset(w * 0.22f, h * 0.24f), size = Size(w * 0.56f, h * 0.62f), cornerRadius = CornerRadius(w * 0.14f))
                drawRoundRect(color = outlineTint, topLeft = Offset(w * 0.22f, h * 0.24f), size = Size(w * 0.56f, h * 0.62f), cornerRadius = CornerRadius(w * 0.14f), style = thinStroke)
                drawRoundRect(color = Color.White.copy(alpha = 0.35f), topLeft = Offset(w * 0.30f, h * 0.54f), size = Size(w * 0.40f, h * 0.22f), cornerRadius = CornerRadius(w * 0.07f))
                drawArc(color = tint, startAngle = 180f, sweepAngle = 180f, useCenter = false, topLeft = Offset(w * 0.36f, h * 0.12f), size = Size(w * 0.28f, h * 0.20f), style = thinStroke)
            }
        }
    }
}

@Composable
private fun SubLabel(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.labelLarge,
        fontWeight = FontWeight.Bold,
        color = MaterialTheme.colorScheme.onSurfaceVariant
    )
}

@Composable
private fun CompactChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit
) {
    Surface(
        onClick = onClick,
        shape = CircleShape,
        color = if (selected) MaterialTheme.colorScheme.primaryContainer
        else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
        border = BorderStroke(
            width = if (selected) 1.8.dp else 1.dp,
            color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline
        )
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
            color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
            else MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp)
        )
    }
}

@Composable
private fun VisualChoiceTile(
    emoji: String,
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        color = if (selected) MaterialTheme.colorScheme.primaryContainer
        else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.62f),
        border = BorderStroke(
            width = if (selected) 2.dp else 1.dp,
            color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline
        ),
        modifier = modifier
    ) {
        Column(
            modifier = Modifier.padding(vertical = 9.dp, horizontal = 6.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(emoji, fontSize = 18.sp)
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                fontWeight = if (selected) FontWeight.ExtraBold else FontWeight.SemiBold,
                color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
                else MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColorSwatchGrid(
    palette: List<String>,
    selectedHex: String,
    onPick: (String) -> Unit
) {
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        palette.forEach { hex ->
            val selected = selectedHex.equals(hex, ignoreCase = true)
            val fillColor = parseHexColor(hex)
            val checkTint = if (fillColor.luminance() > 0.55f) Color(0xFF1A1614) else Color.White
            Box(
                modifier = Modifier
                    .size(31.dp)
                    .clip(CircleShape)
                    .background(fillColor)
                    .border(
                        width = if (selected) 2.5.dp else 1.dp,
                        color = if (selected) MaterialTheme.colorScheme.primary
                        else MaterialTheme.colorScheme.outline.copy(alpha = 0.8f),
                        shape = CircleShape
                    )
                    .clickable { onPick(hex) },
                contentAlignment = Alignment.Center
            ) {
                if (selected) {
                    Icon(
                        Icons.Rounded.Check,
                        contentDescription = null,
                        tint = checkTint,
                        modifier = Modifier.size(16.dp)
                    )
                }
            }
        }
    }
}

/**
 * Interactive continuous rainbow spectrum bar: tap or slide to pick ANY custom color!
 */
@Composable
private fun RainbowSpectrumPicker(
    label: String,
    onPickHex: (String) -> Unit
) {
    val spectrumColors = remember {
        listOf(
            Color(0xFFFF4D6D), Color(0xFFFF922B), Color(0xFFFFD43B),
            Color(0xFF51CF66), Color(0xFF22B8CF), Color(0xFF4C6EF5),
            Color(0xFF9775FA), Color(0xFFF06595), Color(0xFFFF4D6D)
        )
    }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(
            text = "🌈 $label",
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            fontWeight = FontWeight.SemiBold
        )
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(22.dp)
                .clip(CircleShape)
                .background(Brush.horizontalGradient(spectrumColors))
                .border(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.6f), CircleShape)
                .pointerInput(Unit) {
                    detectTapGestures { pos ->
                        val hue = ((pos.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)) * 360f
                        onPickHex(hsvToHex(hue))
                    }
                }
                .pointerInput(Unit) {
                    detectHorizontalDragGestures { change, _ ->
                        val hue = ((change.position.x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)) * 360f
                        onPickHex(hsvToHex(hue))
                    }
                }
        )
    }
}

@Composable
private fun ChoiceCard(
    emoji: String,
    title: String,
    desc: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        color = if (selected) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.7f)
        else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
        contentColor = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
        else MaterialTheme.colorScheme.onSurface,
        border = BorderStroke(
            width = if (selected) 2.dp else 1.dp,
            color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline
        ),
        modifier = modifier
    ) {
        Column(modifier = Modifier.padding(10.dp)) {
            Text("$emoji $title", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(2.dp))
            Text(
                text = desc,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis
            )
        }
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
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { onCheckedChange(!checked) }
            .padding(vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(badgeBg),
            contentAlignment = Alignment.Center
        ) {
            CompositionLocalProvider(LocalContentColor provides badgeTint) {
                icon()
            }
        }
        Spacer(Modifier.width(10.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold)
            Text(subtitle, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.drawPawPrint(
    center: Offset,
    radius: Float,
    color: Color
) {
    drawCircle(color = color, radius = radius, center = center)
    val toeR = radius * 0.44f
    val offsets = listOf(
        Offset(-radius * 0.85f, -radius * 0.95f),
        Offset(-radius * 0.28f, -radius * 1.25f),
        Offset(radius * 0.34f, -radius * 1.25f),
        Offset(radius * 0.88f, -radius * 0.92f)
    )
    offsets.forEach { d ->
        drawCircle(color = color, radius = toeR, center = center + d)
    }
}
