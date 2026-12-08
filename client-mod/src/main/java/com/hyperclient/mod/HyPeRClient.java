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
        MODULES.put("Keystrokes", true);
        MODULES.put("FPS Counter", true);
        MODULES.put("Coordinates", false);
        HUD_POSITIONS.put("FPS Counter", new int[]{8, 8});
        HUD_POSITIONS.put("Coordinates", new int[]{8, 22});
        HUD_POSITIONS.put("Keystrokes", new int[]{8, 36});
    }

    public static boolean isModuleEnabled(String name) {
        return MODULES.getOrDefault(name, false);
    }

    public static void toggleModule(String name) {
        if (!MODULES.containsKey(name)) return;
        MODULES.put(name, !isModuleEnabled(name));
        saveHudPositions();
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

    public static void saveHudSettings() {
        saveHudPositions();
    }

    public static void resetHudPositions() {
        HUD_POSITIONS.put("FPS Counter", new int[]{8, 8});
        HUD_POSITIONS.put("Coordinates", new int[]{8, 22});
        HUD_POSITIONS.put("Keystrokes", new int[]{8, 36});
        saveHudPositions();
    }

    private static Path hudConfigPath() {
        return FabricLoader.getInstance().getConfigDir().resolve("hyperclient-hud.json");
    }

    private static void loadHudPositions() {
        Path config = hudConfigPath();
        if (!Files.isRegularFile(config)) return;
        try {
            if (Files.size(config) > 64 * 1024) return;
            JsonObject root = JsonParser.parseString(Files.readString(config)).getAsJsonObject();
            JsonElement modulesElement = root.get("modules");
            if (modulesElement != null && modulesElement.isJsonObject()) {
                JsonObject modules = modulesElement.getAsJsonObject();
                MODULES.forEach((name, enabled) -> {
                    JsonElement value = modules.get(name);
                    if (value != null && value.isJsonPrimitive() && value.getAsJsonPrimitive().isBoolean()) {
                        MODULES.put(name, value.getAsBoolean());
                    }
                });
            }
            for (String name : HUD_POSITIONS.keySet()) {
                JsonElement value = root.get(name);
                if (value == null || !value.isJsonObject()) continue;
                JsonObject position = value.getAsJsonObject();
                if (position.has("x") && position.has("y")) {
                    int x = position.get("x").getAsInt();
                    int y = position.get("y").getAsInt();
                    HUD_POSITIONS.put(name, new int[]{Math.max(0, Math.min(x, 10000)), Math.max(0, Math.min(y, 10000))});
                }
            }
        } catch (Exception ignored) {
            // Keep safe defaults if the user's HUD settings file is missing or malformed.
        }
    }

    private static void saveHudPositions() {
        JsonObject root = new JsonObject();
        JsonObject modules = new JsonObject();
        MODULES.forEach((name, enabled) -> modules.addProperty(name, enabled));
        root.add("modules", modules);
        HUD_POSITIONS.forEach((name, position) -> {
            JsonObject value = new JsonObject();
            value.addProperty("x", position[0]);
            value.addProperty("y", position[1]);
            root.add(name, value);
        });
        Path temporary = null;
        try {
            Path config = hudConfigPath();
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
            // A settings write failure should not crash Minecraft or destroy the previous config.
        }
    }

    private static int visibleHudX(MinecraftClient client, String name, String text) {
        int maximum = Math.max(0, client.getWindow().getScaledWidth() - client.textRenderer.getWidth(text));
        return Math.max(0, Math.min(getHudX(name), maximum));
    }

    private static int visibleHudY(MinecraftClient client, String name) {
        int maximum = Math.max(0, client.getWindow().getScaledHeight() - client.textRenderer.fontHeight);
        return Math.max(0, Math.min(getHudY(name), maximum));
    }

    @Override
    public void onInitializeClient() {
        loadHudPositions();
        openMenu = KeyBindingHelper.registerKeyBinding(new KeyBinding(
            "key.hyperclient.open_menu",
            InputUtil.Type.KEYSYM,
            GLFW.GLFW_KEY_RIGHT_SHIFT,
            KeyBinding.MISC_CATEGORY
        ));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openMenu.wasPressed()) {
                if (client.currentScreen == null) client.setScreen(new HyPeRMenuScreen());
                else if (client.currentScreen instanceof HyPeRMenuScreen) client.setScreen(null);
            }
        });

        HudRenderCallback.EVENT.register((context, tickCounter) -> {
            MinecraftClient client = MinecraftClient.getInstance();
            if (client.player == null || client.options.hudHidden) return;

            if (isModuleEnabled("FPS Counter")) {
                String text = "FPS: " + client.getCurrentFps();
                context.drawTextWithShadow(client.textRenderer, text,
                    visibleHudX(client, "FPS Counter", text), visibleHudY(client, "FPS Counter"), 0xFFE9D9FF);
            }
            if (isModuleEnabled("Coordinates")) {
                var pos = client.player.getBlockPos();
                String text = "XYZ: " + pos.getX() + " " + pos.getY() + " " + pos.getZ();
                context.drawTextWithShadow(client.textRenderer, text,
                    visibleHudX(client, "Coordinates", text), visibleHudY(client, "Coordinates"), 0xFFE9D9FF);
            }
            if (isModuleEnabled("Keystrokes")) {
                String keys = (client.options.forwardKey.isPressed() ? "W" : "w") + "  "
                    + (client.options.leftKey.isPressed() ? "A" : "a") + "  "
                    + (client.options.backKey.isPressed() ? "S" : "s") + "  "
                    + (client.options.rightKey.isPressed() ? "D" : "d");
                context.drawTextWithShadow(client.textRenderer, keys,
                    visibleHudX(client, "Keystrokes", keys), visibleHudY(client, "Keystrokes"), 0xFFE9D9FF);
            }
        });
    }
}
