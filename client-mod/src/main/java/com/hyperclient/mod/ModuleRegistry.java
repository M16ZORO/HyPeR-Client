// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
package com.hyperclient.mod;

import java.util.List;

public final class ModuleRegistry {
    public enum Category {
        ALL("All"), HUD("HUD"), PVP("PvP"), UTILITY("Utility");
        private final String label;
        Category(String label) { this.label = label; }
        public String label() { return label; }
    }

    public record Definition(String id, String name, String description, Category category,
                             boolean enabledByDefault, boolean hasHudWidget) {}

    private static final List<Definition> MODULES = List.of(
        new Definition("keystrokes", "Keystrokes", "Shows movement key states on screen.", Category.HUD, true, true),
        new Definition("fps-counter", "FPS Counter", "Displays the current client frame rate.", Category.HUD, true, true),
        new Definition("coordinates", "Coordinates", "Displays your current block coordinates.", Category.UTILITY, false, true),
        new Definition("auto-sprint", "Auto Sprint", "Automatically sprints while moving forward when vanilla sprint conditions allow.", Category.PVP, false, false),
        new Definition("ping-display", "Ping", "Displays your current connection latency to the server.", Category.UTILITY, true, true),
        new Definition("armor-status", "Armor Status", "Shows remaining durability for each equipped armor piece.", Category.HUD, true, true)
    );

    private ModuleRegistry() {}
    public static List<Definition> all() { return MODULES; }

    public static Definition findById(String id) {
        return MODULES.stream().filter(module -> module.id().equals(id)).findFirst().orElse(null);
    }
}
