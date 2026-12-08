// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
package com.hyperclient.mod;

import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.text.Text;

public final class HyPeRMenuScreen extends Screen {
    private int page = 0;
    private String dragging = null;
    private int dragOffsetX;
    private int dragOffsetY;

    public HyPeRMenuScreen() {
        super(Text.literal("HyPeR Client"));
    }

    @Override
    protected void init() {
        clearChildren();
        int left = width / 2 - 150;
        addDrawableChild(ButtonWidget.builder(Text.literal("Modules"), b -> { page = 0; dragging = null; init(); })
            .dimensions(left, height / 2 - 105, 145, 22).build());
        addDrawableChild(ButtonWidget.builder(Text.literal("HUD Editor"), b -> { page = 1; dragging = null; init(); })
            .dimensions(left + 155, height / 2 - 105, 145, 22).build());

        if (page == 0) {
            String[] names = {"Keystrokes", "FPS Counter", "Coordinates"};
            for (int index = 0; index < names.length; index++) {
                final String module = names[index];
                boolean enabled = HyPeRClient.isModuleEnabled(module);
                addDrawableChild(ButtonWidget.builder(
                    Text.literal((enabled ? "ON  " : "OFF ") + module),
                    b -> { HyPeRClient.toggleModule(module); b.setMessage(Text.literal((HyPeRClient.isModuleEnabled(module) ? "ON  " : "OFF ") + module)); }
                ).dimensions(left + (index % 2) * 155, height / 2 - 70 + (index / 2) * 28, 145, 22).build());
            }
        } else {
            addDrawableChild(ButtonWidget.builder(Text.literal("Reset HUD positions"), b -> HyPeRClient.resetHudPositions())
                .dimensions(left, height / 2 + 72, 300, 22).build());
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
        if (page == 1) {
            context.drawTextWithShadow(textRenderer, "Drag the widgets to position them.", left + 16, top + 55, 0xFFB9A8CC);
            drawHudWidget(context, "FPS Counter", "FPS: 144", 0xFF9B5CFF);
            drawHudWidget(context, "Coordinates", "XYZ: 120 64 -32", 0xFF4F9BCE);
            drawHudWidget(context, "Keystrokes", "W   A   S   D", 0xFF4BAE82);
        }
        super.render(context, mouseX, mouseY, delta);
    }

    private void drawHudWidget(DrawContext context, String name, String sample, int accent) {
        int x = getWidgetX(name);
        int y = getWidgetY(name);
        int w = getWidgetWidth(name);
        context.fill(x, y, x + w, y + 22, 0xCC21182D);
        context.fill(x, y, x + 3, y + 22, accent);
        context.drawTextWithShadow(textRenderer, sample, x + 9, y + 7, 0xFFFFFFFF);
    }

    private int getWidgetX(String name) {
        return Math.max(0, Math.min(HyPeRClient.getHudX(name), Math.max(0, width - getWidgetWidth(name))));
    }

    private int getWidgetY(String name) {
        return Math.max(0, Math.min(HyPeRClient.getHudY(name), Math.max(0, height - 22)));
    }

    private int getWidgetWidth(String name) {
        String sample = switch (name) {
            case "Coordinates" -> "XYZ: 120 64 -32";
            case "Keystrokes" -> "W   A   S   D";
            default -> "FPS: 144";
        };
        return textRenderer.getWidth(sample) + 18;
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (page == 1 && button == 0) {
            String[] names = {"FPS Counter", "Coordinates", "Keystrokes"};
            for (String name : names) {
                int x = getWidgetX(name);
                int y = getWidgetY(name);
                int w = getWidgetWidth(name);
                if (mouseX >= x && mouseX <= x + w && mouseY >= y && mouseY <= y + 22) {
                    dragging = name;
                    dragOffsetX = (int) mouseX - x;
                    dragOffsetY = (int) mouseY - y;
                    return true;
                }
            }
        }
        return super.mouseClicked(mouseX, mouseY, button);
    }

    @Override
    public boolean mouseDragged(double mouseX, double mouseY, int button, double deltaX, double deltaY) {
        if (page == 1 && dragging != null && button == 0) {
            int x = Math.max(0, Math.min((int) mouseX - dragOffsetX, Math.max(0, width - getWidgetWidth(dragging))));
            int y = Math.max(0, Math.min((int) mouseY - dragOffsetY, Math.max(0, height - 22)));
            HyPeRClient.setHudPosition(dragging, x, y);
            return true;
        }
        return super.mouseDragged(mouseX, mouseY, button, deltaX, deltaY);
    }

    @Override
    public boolean mouseReleased(double mouseX, double mouseY, int button) {
        if (button == 0 && dragging != null) {
            dragging = null;
            HyPeRClient.saveHudSettings();
        }
        return super.mouseReleased(mouseX, mouseY, button);
    }

    @Override
    public void renderBackground(DrawContext context, int mouseX, int mouseY, float delta) {
        context.fill(0, 0, width, height, 0x9905000B);
    }

    @Override
    public boolean shouldPause() { return false; }
}
