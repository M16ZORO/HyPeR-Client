// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
package com.hyperclient.mod;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import org.lwjgl.glfw.GLFW;

import java.io.IOException;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.LinkedHashMap;
import java.util.Map;

public final class HyPeRClient implements ClientModInitializer {
    private static KeyBinding openMenu;
    private static final Map<String, Boolean> MODULES = new LinkedHashMap<>();
    private static final Map<String, int[]> HUD_POSITIONS = new LinkedHashMap<>();

    static {
        for (ModuleRegistry.Definition module : ModuleRegistry.all()) {
            MODULES.put(module.id(), module.enabledByDefault());
            if (module.hasHudWidget()) {
                HUD_POSITIONS.put(module.name(), new int[]{8, 8 + HUD_POSITIONS.size() * 26});
            }
        }
    }

    public static boolean isModuleEnabled(String id) { return MODULES.getOrDefault(id, false); }

    public static void toggleModule(String id) {
        if (!MODULES.containsKey(id)) return;
        MODULES.put(id, !isModuleEnabled(id));
        saveSettings();
    }

    public static int getHudX(String name) {
        int[] position = HUD_POSITIONS.get(name);
        return position == null ? 8 : position[0];
    }

    public static int getHudY(String name) {
        int[] position = HUD_POSITIONS.get(name);
        return position == null ? 8 : position[1];
    }

    public static void setHudPosition(String name, int x, int y) {
        if (!HUD_POSITIONS.containsKey(name)) return;
        HUD_POSITIONS.put(name, new int[]{Math.max(0, Math.min(x, 10000)), Math.max(0, Math.min(y, 10000))});
    }

    public static void saveHudSettings() { saveSettings(); }

    public static void resetHudPositions() {
        int index = 0;
        for (String name : HUD_POSITIONS.keySet()) {
            HUD_POSITIONS.put(name, new int[]{8, 8 + index * 26});
            index++;
        }
        saveSettings();
    }

    private static Path configPath() {
        return FabricLoader.getInstance().getConfigDir().resolve("hyperclient-hud.json");
    }

    private static void loadSettings() {
        Path config = configPath();
        if (!Files.isRegularFile(config)) return;
        try {
            if (Files.size(config) > 64 * 1024) return;
            JsonObject root = JsonParser.parseString(Files.readString(config)).getAsJsonObject();
            JsonElement modulesElement = root.get("modules");
            if (modulesElement != null && modulesElement.isJsonObject()) {
                JsonObject modules = modulesElement.getAsJsonObject();
                MODULES.forEach((id, enabled) -> {
                    JsonElement value = modules.get(id);
                    if (value == null) {
                        ModuleRegistry.Definition definition = ModuleRegistry.findById(id);
                        if (definition != null) value = modules.get(definition.name());
                    }
                    if (value != null && value.isJsonPrimitive() && value.getAsJsonPrimitive().isBoolean()) {
                        MODULES.put(id, value.getAsBoolean());
                    }
                });
            }
            JsonElement positionsElement = root.get("hud");
            // Migrate the original flat HUD-position format without discarding existing user settings.
            if (positionsElement == null) positionsElement = root;
            if (positionsElement != null && positionsElement.isJsonObject()) {
                JsonObject positions = positionsElement.getAsJsonObject();
                for (String name : HUD_POSITIONS.keySet()) {
                    JsonElement value = positions.get(name);
                    if (value == null || !value.isJsonObject()) continue;
                    JsonObject position = value.getAsJsonObject();
                    if (position.has("x") && position.has("y")
                        && position.get("x").isJsonPrimitive() && position.get("x").getAsJsonPrimitive().isNumber()
                        && position.get("y").isJsonPrimitive() && position.get("y").getAsJsonPrimitive().isNumber()) {
                        int x = position.get("x").getAsInt();
                        int y = position.get("y").getAsInt();
                        HUD_POSITIONS.put(name, new int[]{
                            Math.max(0, Math.min(x, 10000)), Math.max(0, Math.min(y, 10000))
                        });
                    }
                }
            }
        } catch (Exception ignored) {
            // Preserve safe defaults if the user's settings file is missing or malformed.
        }
    }

    private static void saveSettings() {
        JsonObject root = new JsonObject();
        JsonObject modules = new JsonObject();
        MODULES.forEach((id, enabled) -> modules.addProperty(id, enabled));
        root.add("modules", modules);
        JsonObject hud = new JsonObject();
        HUD_POSITIONS.forEach((name, position) -> {
            JsonObject value = new JsonObject();
            value.addProperty("x", position[0]);
            value.addProperty("y", position[1]);
            hud.add(name, value);
        });
        root.add("hud", hud);

        Path temporary = null;
        try {
            Path config = configPath();
            Files.createDirectories(config.getParent());
            temporary = config.resolveSibling(config.getFileName().toString() + ".tmp");
            Files.writeString(temporary, root.toString());
            try {
                Files.move(temporary, config, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
            } catch (AtomicMoveNotSupportedException ignored) {
                Files.move(temporary, config, StandardCopyOption.REPLACE_EXISTING);
            }
        } catch (IOException ignored) {
            if (temporary != null) {
                try { Files.deleteIfExists(temporary); } catch (IOException cleanupIgnored) { }
            }
            // A settings write failure must not crash Minecraft or destroy the previous config.
        }
    }

    private static int visibleHudX(MinecraftClient client, String name, String value) {
        int maximum = Math.max(0, client.getWindow().getScaledWidth() - client.textRenderer.getWidth(value));
        return Math.max(0, Math.min(getHudX(name), maximum));
    }

    private static int visibleHudY(MinecraftClient client, String name) {
        int maximum = Math.max(0, client.getWindow().getScaledHeight() - client.textRenderer.fontHeight);
        return Math.max(0, Math.min(getHudY(name), maximum));
    }

    @Override
    public void onInitializeClient() {
        loadSettings();
        openMenu = KeyBindingHelper.registerKeyBinding(new KeyBinding(
            "key.hyperclient.open_menu", InputUtil.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, KeyBinding.MISC_CATEGORY
        ));
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openMenu.wasPressed()) {
                if (client.currentScreen == null) client.setScreen(new HyPeRMenuScreen());
                else if (client.currentScreen instanceof HyPeRMenuScreen) client.setScreen(null);
            }
            if (client.player != null && isModuleEnabled("auto-sprint")) {
                boolean shouldSprint = client.options.forwardKey.isPressed()
                    && !client.options.sneakKey.isPressed()
                    && !client.player.isUsingItem()
                    && client.player.getHungerManager().getFoodLevel() > 6;
                client.player.setSprinting(shouldSprint);
            }
        });
        HudRenderCallback.EVENT.register((context, tickCounter) -> {
            MinecraftClient client = MinecraftClient.getInstance();
            if (client.player == null || client.options.hudHidden) return;
            if (isModuleEnabled("fps-counter")) {
                String value = "FPS: " + client.getCurrentFps();
                context.drawTextWithShadow(client.textRenderer, value,
                    visibleHudX(client, "FPS Counter", value), visibleHudY(client, "FPS Counter"), 0xFFE9D9FF);
            }
            if (isModuleEnabled("ping-display")) {
                var network = client.getNetworkHandler();
                var entry = network == null ? null : network.getPlayerListEntry(client.player.getUuid());
                if (entry != null) {
                    String value = "Ping: " + entry.getLatency() + "ms";
                    context.drawTextWithShadow(client.textRenderer, value,
                        visibleHudX(client, "Ping", value), visibleHudY(client, "Ping"), 0xFFE9D9FF);
                }
            }
            if (isModuleEnabled("coordinates")) {
                var position = client.player.getBlockPos();
                String value = "XYZ: " + position.getX() + " " + position.getY() + " " + position.getZ();
                context.drawTextWithShadow(client.textRenderer, value,
                    visibleHudX(client, "Coordinates", value), visibleHudY(client, "Coordinates"), 0xFFE9D9FF);
            }
            if (isModuleEnabled("keystrokes")) {
                String value = (client.options.forwardKey.isPressed() ? "W" : "w") + "  "
                    + (client.options.leftKey.isPressed() ? "A" : "a") + "  "
                    + (client.options.backKey.isPressed() ? "S" : "s") + "  "
                    + (client.options.rightKey.isPressed() ? "D" : "d");
                context.drawTextWithShadow(client.textRenderer, value,
                    visibleHudX(client, "Keystrokes", value), visibleHudY(client, "Keystrokes"), 0xFFE9D9FF);
            }
            if (isModuleEnabled("armor-status")) {
                StringBuilder armor = new StringBuilder("Armor: ");
                boolean first = true;
                for (var stack : client.player.getArmorItems()) {
                    if (!first) armor.append("  ");
                    first = false;
                    if (stack.isEmpty() || stack.getMaxDamage() <= 0) {
                        armor.append("--");
                    } else {
                        int remaining = Math.max(0, stack.getMaxDamage() - stack.getDamage());
                        int percent = (int) Math.round(remaining * 100.0 / stack.getMaxDamage());
                        armor.append(percent).append('%');
                    }
                }
                String value = armor.toString();
                context.drawTextWithShadow(client.textRenderer, value,
                    visibleHudX(client, "Armor Status", value), visibleHudY(client, "Armor Status"), 0xFFE9D9FF);
            }
        });
    }
}
