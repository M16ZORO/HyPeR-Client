package com.hyperclient.mod;

import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.loader.api.FabricLoader;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import org.lwjgl.glfw.GLFW;

import java.util.LinkedHashMap;
import java.util.Map;

public final class HyPeRClient implements ClientModInitializer {
    private static KeyBinding openMenu;
    private static final Map<String, Boolean> MODULES = new LinkedHashMap<>();
    private static final Map<String, int[]> HUD_POSITIONS = new LinkedHashMap<>();

    static {
        MODULES.put("Keystrokes", true);
        MODULES.put("FPS Counter", true);
        MODULES.put("CPS Counter", false);
        MODULES.put("Coordinates", false);
        MODULES.put("Armor Status", false);
        MODULES.put("Potion Effects", false);
        HUD_POSITIONS.put("FPS Counter", new int[]{8, 8});
        HUD_POSITIONS.put("Coordinates", new int[]{8, 22});
        HUD_POSITIONS.put("Keystrokes", new int[]{8, 36});
    }

    public static boolean isModuleEnabled(String name) {
        return MODULES.getOrDefault(name, false);
    }

    public static void toggleModule(String name) {
        MODULES.put(name, !isModuleEnabled(name));
    }

    @Override
    public void onInitializeClient() {
        loadHudPositions();
        openMenu = KeyBindingHelper.registerKeyBinding(new KeyBinding(
            "key.hyperclient.open_menu",
            InputUtil.Type.KEYSYM,
            GLFW.GLFW_KEY_RIGHT_SHIFT,
            KeyBinding.Category.MISC
        ));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openMenu.wasPressed()) {
                if (client.currentScreen == null) client.setScreen(new HyPeRMenuScreen());
                else if (client.currentScreen instanceof HyPeRMenuScreen) client.setScreen(null);
            }
        });

        HudRenderCallback.EVENT.register((context, tickCounter) -> {
            var client = net.minecraft.client.MinecraftClient.getInstance();
            if (client.player == null || client.options.hudHidden) return;

            int y = 8;
            if (isModuleEnabled("FPS Counter")) {
                context.drawTextWithShadow(client.textRenderer, "FPS: " + client.getCurrentFps(), 8, y, 0xFFE9D9FF);
                y += 12;
            }
            if (isModuleEnabled("Coordinates")) {
                var pos = client.player.getBlockPos();
                context.drawTextWithShadow(client.textRenderer,
                    "XYZ: " + pos.getX() + " " + pos.getY() + " " + pos.getZ(),
                    8, y, 0xFFE9D9FF);
                y += 12;
            }
            if (isModuleEnabled("Keystrokes")) {
                String keys = (client.options.forwardKey.isPressed() ? "W" : "w") + "  "
                    + (client.options.leftKey.isPressed() ? "A" : "a") + "  "
                    + (client.options.backKey.isPressed() ? "S" : "s") + "  "
                    + (client.options.rightKey.isPressed() ? "D" : "d");
                context.drawTextWithShadow(client.textRenderer, keys, 8, y, 0xFFE9D9FF);
            }
        });
    }
}
