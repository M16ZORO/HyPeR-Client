// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
package com.hyperclient.mod;

import org.junit.jupiter.api.Test;

import java.util.HashSet;
import java.util.Set;

import static org.junit.jupiter.api.Assertions.*;

final class ModuleRegistryTest {
    @Test
    void everyModuleHasAUniqueStableIdentifier() {
        Set<String> identifiers = new HashSet<>();
        for (ModuleRegistry.Definition module : ModuleRegistry.all()) {
            assertNotNull(module.id());
            assertFalse(module.id().isBlank());
            assertTrue(module.id().matches("[a-z0-9]+(?:-[a-z0-9]+)*"), module.id());
            assertTrue(identifiers.add(module.id()), "Duplicate module identifier: " + module.id());
        }
    }

    @Test
    void everyModuleHasCompleteDisplayMetadata() {
        assertFalse(ModuleRegistry.all().isEmpty());
        for (ModuleRegistry.Definition module : ModuleRegistry.all()) {
            assertNotNull(module.name());
            assertFalse(module.name().isBlank());
            assertNotNull(module.description());
            assertFalse(module.description().isBlank());
            assertNotNull(module.category());
            assertNotEquals(ModuleRegistry.Category.ALL, module.category(),
                "ALL is a filter, not a module category");
        }
    }

    @Test
    void initialModuleSetCoversHudPvpAndUtility() {
        assertTrue(ModuleRegistry.all().stream().anyMatch(module -> module.category() == ModuleRegistry.Category.HUD));
        assertTrue(ModuleRegistry.all().stream().anyMatch(module -> module.category() == ModuleRegistry.Category.PVP));
        assertTrue(ModuleRegistry.all().stream().anyMatch(module -> module.category() == ModuleRegistry.Category.UTILITY));
    }

    @Test
    void everyHudModuleHasAWidgetAndNonHudModulesDoNotRequireOne() {
        for (ModuleRegistry.Definition module : ModuleRegistry.all()) {
            if (module.category() == ModuleRegistry.Category.HUD) {
                assertTrue(module.hasHudWidget(), module.name());
            }
        }
        assertTrue(ModuleRegistry.all().stream().anyMatch(module ->
            module.id().equals("auto-sprint") && !module.hasHudWidget()));
    }

    @Test
    void stableIdentifiersResolveIndependentlyOfDisplayNames() {
        assertEquals("auto-sprint", ModuleRegistry.findById("auto-sprint").id());
        assertEquals("ping-display", ModuleRegistry.findById("ping-display").id());
        assertNull(ModuleRegistry.findById("not-a-module"));
    }

    @Test
    void coreModuleDefaultsRemainPredictable() {
        assertTrue(find("keystrokes").enabledByDefault());
        assertTrue(find("fps-counter").enabledByDefault());
        assertFalse(find("coordinates").enabledByDefault());
        assertFalse(find("auto-sprint").enabledByDefault());
        assertTrue(find("ping-display").enabledByDefault());
        assertTrue(find("armor-status").enabledByDefault());
    }

    private static ModuleRegistry.Definition find(String id) {
        return ModuleRegistry.all().stream()
            .filter(module -> module.id().equals(id))
            .findFirst()
            .orElseThrow(() -> new AssertionError("Missing module: " + id));
    }
}
