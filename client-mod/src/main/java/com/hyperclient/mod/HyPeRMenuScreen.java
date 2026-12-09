// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
package com.hyperclient.mod;

import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.client.gui.widget.TextFieldWidget;
import net.minecraft.text.Text;

import java.util.List;
import java.util.Locale;

public final class HyPeRMenuScreen extends Screen {
    private enum Page { MODULES, HUD }
    private Page page = Page.MODULES;
    private ModuleRegistry.Category category = ModuleRegistry.Category.ALL;
    private TextFieldWidget searchField;
    private String dragging;
    private int dragOffsetX;
    private int dragOffsetY;
    private List<ModuleRegistry.Definition> visibleModules = List.of();

    public HyPeRMenuScreen() { super(Text.literal("HyPeR Client")); }

    @Override
    protected void init() {
        clearChildren();
        int panelLeft = width / 2 - 190;
        int panelTop = height / 2 - 150;
        addDrawableChild(ButtonWidget.builder(Text.literal("Modules"), button -> {
            page = Page.MODULES; dragging = null; init();
        }).dimensions(panelLeft + 15, panelTop + 24, 170, 20).build());
        addDrawableChild(ButtonWidget.builder(Text.literal("HUD Editor"), button -> {
            page = Page.HUD; dragging = null; init();
        }).dimensions(panelLeft + 195, panelTop + 24, 170, 20).build());
        if (page == Page.MODULES) {
            searchField = new TextFieldWidget(textRenderer, panelLeft + 15, panelTop + 54, 350, 20,
                Text.literal("Search modules"));
            searchField.setPlaceholder(Text.literal("Search modules..."));
            searchField.setMaxLength(48);
            addDrawableChild(searchField);
        }
        addDrawableChild(ButtonWidget.builder(Text.literal("Close"), button -> close())
            .dimensions(width / 2 - 45, panelTop + 264, 90, 20).build());
        refreshVisibleModules();
    }

    private void refreshVisibleModules() {
        if (page != Page.MODULES) { visibleModules = List.of(); return; }
        String query = searchField == null ? "" : searchField.getText().trim().toLowerCase(Locale.ROOT);
        visibleModules = ModuleRegistry.all().stream()
            .filter(module -> category == ModuleRegistry.Category.ALL || module.category() == category)
            .filter(module -> query.isEmpty()
                || module.name().toLowerCase(Locale.ROOT).contains(query)
                || module.description().toLowerCase(Locale.ROOT).contains(query)
                || module.category().label().toLowerCase(Locale.ROOT).contains(query))
            .toList();
    }

    private int panelLeft() { return width / 2 - 190; }
    private int panelTop() { return height / 2 - 150; }

    private void drawCategory(DrawContext context, int x, int y, String label,
                              ModuleRegistry.Category value, int mouseX, int mouseY) {
        boolean selected = category == value;
        boolean hovered = mouseX >= x && mouseX <= x + 82 && mouseY >= y && mouseY <= y + 18;
        int background = selected ? 0xFF7541B8 : hovered ? 0xFF392746 : 0xFF21182D;
        context.fill(x, y, x + 82, y + 18, background);
        context.drawCenteredTextWithShadow(textRenderer, label, x + 41, y + 5,
            selected ? 0xFFFFFFFF : 0xFFD8C9E8);
    }

    @Override
    public void render(DrawContext context, int mouseX, int mouseY, float delta) {
        renderBackground(context, mouseX, mouseY, delta);
        int left = panelLeft();
        int top = panelTop();
        context.fill(left, top, left + 380, top + 300, 0xEE100C1C);
        context.fill(left, top, left + 380, top + 3, 0xFF9B5CFF);
        context.drawCenteredTextWithShadow(textRenderer, "HyPeR CLIENT", width / 2, top + 8, 0xFFE9D9FF);
        context.drawCenteredTextWithShadow(textRenderer, page == Page.MODULES ? "MODULE CENTER" : "HUD EDITOR",
            width / 2, top + 46, 0xFFB99AE8);
        if (page == Page.MODULES) {
            int categoryY = top + 80;
            drawCategory(context, left + 15, categoryY, "All", ModuleRegistry.Category.ALL, mouseX, mouseY);
            drawCategory(context, left + 103, categoryY, "HUD", ModuleRegistry.Category.HUD, mouseX, mouseY);
            drawCategory(context, left + 191, categoryY, "PvP", ModuleRegistry.Category.PVP, mouseX, mouseY);
            drawCategory(context, left + 279, categoryY, "Utility", ModuleRegistry.Category.UTILITY, mouseX, mouseY);
            refreshVisibleModules();
            if (visibleModules.isEmpty()) {
                context.drawCenteredTextWithShadow(textRenderer, "No modules match your search.",
                    width / 2, top + 135, 0xFFB9A8CC);
            } else {
                for (int index = 0; index < visibleModules.size(); index++) {
                    ModuleRegistry.Definition module = visibleModules.get(index);
                    int column = index % 2;
                    int row = index / 2;
                    int x = left + 15 + column * 180;
                    int y = top + 108 + row * 38;
                    boolean enabled = HyPeRClient.isModuleEnabled(module.name());
                    boolean hovered = mouseX >= x && mouseX <= x + 170 && mouseY >= y && mouseY <= y + 32;
                    context.fill(x, y, x + 170, y + 32, hovered ? 0xFF392746 : 0xFF21182D);
                    context.fill(x, y, x + 3, y + 32, enabled ? 0xFF9B5CFF : 0xFF51445E);
                    context.drawTextWithShadow(textRenderer, module.name(), x + 9, y + 5, 0xFFFFFFFF);
                    context.drawTextWithShadow(textRenderer, enabled ? "ON" : "OFF", x + 135, y + 5,
                        enabled ? 0xFFBFA0FF : 0xFF9B91A5);
                    context.drawText(textRenderer, module.category().label(), x + 9, y + 19, 0xFFB9A8CC, false);
                }
            }
            context.drawText(textRenderer, "Right Shift  |  Toggle menu", left + 15, top + 270, 0xFF8F829E, false);
        } else {
            context.drawTextWithShadow(textRenderer, "Drag widgets to reposition them.", left + 15, top + 68, 0xFFB9A8CC);
            drawHudWidget(context, "FPS Counter", "FPS: 144", 0xFF9B5CFF);
            drawHudWidget(context, "Coordinates", "XYZ: 120 64 -32", 0xFF4F9BCE);
            drawHudWidget(context, "Keystrokes", "W   A   S   D", 0xFF4BAE82);
            context.drawText(textRenderer, "Positions are saved automatically.", left + 15, top + 246, 0xFF8F829E, false);
        }
        super.render(context, mouseX, mouseY, delta);
    }

    private void drawHudWidget(DrawContext context, String name, String sample, int accent) {
        int x = getWidgetX(name);
        int y = getWidgetY(name);
        int widgetWidth = textRenderer.getWidth(sample) + 18;
        context.fill(x, y, x + widgetWidth, y + 22, 0xCC21182D);
        context.fill(x, y, x + 3, y + 22, accent);
        context.drawTextWithShadow(textRenderer, sample, x + 9, y + 7, 0xFFFFFFFF);
    }

    private int getWidgetWidth(String name) {
        String sample = switch (name) {
            case "Coordinates" -> "XYZ: 120 64 -32";
            case "Keystrokes" -> "W   A   S   D";
            default -> "FPS: 144";
        };
        return textRenderer.getWidth(sample) + 18;
    }

    private int getWidgetX(String name) {
        return Math.max(0, Math.min(HyPeRClient.getHudX(name), Math.max(0, width - getWidgetWidth(name))));
    }

    private int getWidgetY(String name) {
        return Math.max(0, Math.min(HyPeRClient.getHudY(name), Math.max(0, height - 22)));
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (button == 0) {
            int left = panelLeft();
            int top = panelTop();
            if (page == Page.MODULES) {
                int categoryY = top + 80;
                ModuleRegistry.Category[] categories = {
                    ModuleRegistry.Category.ALL, ModuleRegistry.Category.HUD,
                    ModuleRegistry.Category.PVP, ModuleRegistry.Category.UTILITY
                };
                for (int index = 0; index < categories.length; index++) {
                    int x = left + 15 + index * 88;
                    if (mouseX >= x && mouseX <= x + 82 && mouseY >= categoryY && mouseY <= categoryY + 18) {
                        category = categories[index];
                        return true;
                    }
                }
                refreshVisibleModules();
                for (int index = 0; index < visibleModules.size(); index++) {
                    int column = index % 2;
                    int row = index / 2;
                    int x = left + 15 + column * 180;
                    int y = top + 108 + row * 38;
                    if (mouseX >= x && mouseX <= x + 170 && mouseY >= y && mouseY <= y + 32) {
                        HyPeRClient.toggleModule(visibleModules.get(index).name());
                        return true;
                    }
                }
            } else {
                for (String name : List.of("FPS Counter", "Coordinates", "Keystrokes")) {
                    int x = getWidgetX(name);
                    int y = getWidgetY(name);
                    int widgetWidth = getWidgetWidth(name);
                    if (mouseX >= x && mouseX <= x + widgetWidth && mouseY >= y && mouseY <= y + 22) {
                        dragging = name;
                        dragOffsetX = (int) mouseX - x;
                        dragOffsetY = (int) mouseY - y;
                        return true;
                    }
                }
            }
        }
        return super.mouseClicked(mouseX, mouseY, button);
    }

    @Override
    public boolean mouseDragged(double mouseX, double mouseY, int button, double deltaX, double deltaY) {
        if (page == Page.HUD && dragging != null && button == 0) {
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
    public boolean charTyped(char chr, int modifiers) {
        if (page == Page.MODULES && searchField != null && searchField.charTyped(chr, modifiers)) return true;
        return super.charTyped(chr, modifiers);
    }

    @Override
    public boolean keyPressed(int keyCode, int scanCode, int modifiers) {
        if (page == Page.MODULES && searchField != null && searchField.keyPressed(keyCode, scanCode, modifiers)) return true;
        return super.keyPressed(keyCode, scanCode, modifiers);
    }

    @Override
    public void renderBackground(DrawContext context, int mouseX, int mouseY, float delta) {
        context.fill(0, 0, width, height, 0x9905000B);
    }

    @Override
    public boolean shouldPause() { return false; }
}
