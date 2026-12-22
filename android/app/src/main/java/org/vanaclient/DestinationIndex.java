package org.vanaclient;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Pattern;

/** A picker snapshot. IDs below -1 index the native request, including after filtering. */
final class DestinationIndex {
    /** Character progress is an optional filter, never a prerequisite for browsing. */
    static final class Browser {
        final Map<String, DestinationIndex> books = new HashMap<>();
        private final DestinationIndex active;
        boolean activeOnly;

        Browser(DestinationIndex active) { this.active = active; }

        boolean showAll(String kind) {
            return !activeOnly && (kind.equals("Missions") || kind.equals("Quests"));
        }

        DestinationIndex select(String kind) {
            return showAll(kind) ? books.get(kind) : active;
        }
    }

    // The log slots are defined in dat/journal.rs. Shared titles need their area
    // in both search and display, especially the three nations' rank missions.
    private static final String[] MISSIONS = {
            "San d'Oria", "Bastok", "Windurst", "Rise of the Zilart", "Chains of Promathia",
            "Assault", "Treasures of Aht Urhgan", "Campaign Ops", "Wings of the Goddess",
            "Seekers of Adoulin", "Rhapsodies of Vana'diel", "The Voracious Resurgence",
            "A Crystalline Prophecy", "A Moogle Kupo d'Etat", "A Shantotto Ascension"
    };
    private static final String[] QUESTS = {
            "San d'Oria", "Bastok", "Windurst", "Jeuno", "Other Areas", "Outlands",
            "Aht Urhgan", "Crystal War", "Abyssea", "Adoulin", "Coalition"
    };

    private static String logName(String key) {
        int end = key.indexOf(':', 2);
        if (end < 3) return "";
        String[] names = key.startsWith("m:") ? MISSIONS : QUESTS;
        try {
            int i = Integer.parseInt(key.substring(2, end));
            return i >= 0 && i < names.length ? names[i] : "";
        } catch (NumberFormatException badKey) {
            return "";
        }
    }

    static final class Item {
        final String kind, key, title, detail, area, search, page, log;
        final int id;
        final boolean available;

        Item(int id, String kind, String key, String title, String detail, String area, boolean available, String page) {
            this.page = page;
            this.id = id;
            this.kind = kind;
            this.key = key;
            this.title = title;
            this.detail = detail;
            this.area = area;
            this.available = available;
            log = logName(key);
            search = normalise(log + " " + title + " " + detail + " " + area);
        }
    }

    private static final Pattern SEPARATOR = Pattern.compile("[^\\p{L}\\p{N}]+");
    private final List<Item> items = new ArrayList<>();
    private final Map<String, Integer> single = new HashMap<>();

    private final int offset;

    DestinationIndex() { this(0); }
    DestinationIndex(int offset) { this.offset = offset; }

    private static String normalise(String text) {
        return SEPARATOR.matcher(text.toLowerCase(Locale.ROOT)).replaceAll("");
    }

    void add(String kind, String key, String title, String detail, String area, boolean available) {
        add(kind, key, title, detail, area, available, "");
    }

    void add(String kind, String key, String title, String detail, String area, boolean available, String page) {
        int id = -2 - offset - items.size();
        items.add(new Item(id, kind, key, title, detail, area, available, page));
        // A single lead can still be the quest giver or a zone mentioned in the description.
        boolean lead = !page.isEmpty() || detail.startsWith("Related ") || detail.startsWith("Journal ")
                || detail.startsWith("Guide ") || detail.startsWith("Wiki ") || detail.startsWith("Campaign officer ")
                || detail.startsWith("Starting NPC ") || detail.startsWith("Chapter opening ");
        if (!key.isEmpty()) single.merge(key, available && !lead ? id : -1, (first, next) -> -1);
    }

    boolean needsSearch(String kind, String entry) {
        if (entry.isEmpty()) return false;
        List<Item> stops = results(kind, entry, "");
        return !stops.isEmpty() && stops.stream().noneMatch(item -> item.available);
    }

    int onlyStop(String kind, String entry) {
        int id = single.getOrDefault(entry, -1);
        return id < -1 && items.get(-2 - id - offset).kind.equals(kind) ? id : -1;
    }

    List<Item> results(String kind, String entry, String query) {
        String q = normalise(query);
        Set<String> seen = new HashSet<>();
        List<Item> out = new ArrayList<>();
        for (Item item : items) {
            if (!item.kind.equals(kind) || !item.search.contains(q)) continue;
            if (!entry.isEmpty() && !item.key.equals(entry)) continue;
            if (entry.isEmpty() && !item.key.isEmpty() && !seen.add(item.key)) continue;
            out.add(item);
        }
        return out;
    }
}
