package com.hyperclient.mod;

import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.text.Text;
import java.util.LinkedHashMap;
import java.util.Map;

public final class HyPeRMenuScreen extends Screen {
    private final Map<String, Boolean> modules = new LinkedHashMap<>();
    private int page = 0;

    public HyPeRMenuScreen() {
        super(Text.literal("HyPeR Client"));
        modules.put("Keystrokes", true);
        modules.put("FPS Counter", true);
        modules.put("CPS Counter", false);
        modules.put("Coordinates", false);
        modules.put("Armor Status", false);
        modules.put("Potion Effects", false);
    }

    @Override
    protected void init() {
        clearChildren();
        int left = width / 2 - 150;
        addDrawableChild(ButtonWidget.builder(Text.literal("Modules"), b -> { page = 0; init(); })
            .dimensions(left, height / 2 - 105, 145, 22).build());
        addDrawableChild(ButtonWidget.builder(Text.literal("HUD Editor"), b -> { page = 1; init(); })
            .dimensions(left + 155, height / 2 - 105, 145, 22).build());

        if (page == 0) {
            int index = 0;
            for (String name : modules.keySet()) {
                final String module = name;
                boolean enabled = modules.get(module);
                addDrawableChild(ButtonWidget.builder(
                    Text.literal((enabled ? "ON  " : "OFF ") + module),
                    b -> { modules.put(module, !modules.get(module)); b.setMessage(Text.literal((modules.get(module) ? "ON  " : "OFF ") + module)); }
                ).dimensions(left + (index % 2) * 155, height / 2 - 70 + (index / 2) * 28, 145, 22).build());
                index++;
            }
        } else {
            addDrawableChild(ButtonWidget.builder(Text.literal("HUD layout editor — coming next"), b -> {})
                .dimensions(left, height / 2 - 65, 300, 24).build());
        }
        addDrawableChild(ButtonWidget.builder(Text.literal("Close"), b -> close())
            .dimensions(width / 2 - 45, height / 2 + 105, 90, 22).build());
    }

    @Override
    public void render(DrawContext context, int mouseX, int mouseY, float delta) {
        renderBackground(context, mouseX, mouseY, delta);
        int left = width / 2 - 165;
        int top = height / 2 - 125;
        context.fill(left, top, left + 330, top + 270, 0xEE100C1C);
        context.fill(left, top, left + 330, top + 3, 0xFF9B5CFF);
        context.drawCenteredTextWithShadow(textRenderer, "HyPeR CLIENT", width / 2, top + 14, 0xFFE9D9FF);
        context.drawCenteredTextWithShadow(textRenderer, page == 0 ? "CLIENT MODULES" : "HUD EDITOR", width / 2, top + 34, 0xFFB99AE8);
        super.render(context, mouseX, mouseY, delta);
    }

    @Override
    public boolean shouldPause() { return false; }
}
