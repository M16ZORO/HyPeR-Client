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
        new Definition("coordinates", "Coordinates", "Displays your current block coordinates.", Category.UTILITY, false, true)
    );

    private ModuleRegistry() {}
    public static List<Definition> all() { return MODULES; }
}
