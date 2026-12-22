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
    static final class Item {
        final String kind, key, title, detail, area, search;
        final int id;
        final boolean available;

        Item(int id, String kind, String key, String title, String detail, String area, boolean available) {
            this.id = id;
            this.kind = kind;
            this.key = key;
            this.title = title;
            this.detail = detail;
            this.area = area;
            this.available = available;
            search = normalise(title + " " + detail + " " + area);
        }
    }

    private static final Pattern SEPARATOR = Pattern.compile("[^\\p{L}\\p{N}]+");
    private final List<Item> items = new ArrayList<>();
    private final Map<String, Integer> single = new HashMap<>();

    private static String normalise(String text) {
        return SEPARATOR.matcher(text.toLowerCase(Locale.ROOT)).replaceAll("");
    }

    void add(String kind, String key, String title, String detail, String area, boolean available) {
        int id = -2 - items.size();
        items.add(new Item(id, kind, key, title, detail, area, available));
        // A single lead can still be the quest giver or a zone mentioned in the description.
        boolean lead = detail.startsWith("Related contact ·") || detail.startsWith("Journal ")
                || detail.startsWith("Guide stop ·") || detail.startsWith("Guide option ·");
        if (!key.isEmpty()) single.merge(key, available && !lead ? id : -1, (first, next) -> -1);
    }

    boolean needsSearch(String kind, String entry) {
        if (entry.isEmpty()) return false;
        List<Item> stops = results(kind, entry, "");
        return !stops.isEmpty() && stops.stream().noneMatch(item -> item.available);
    }

    int onlyStop(String kind, String entry) {
        int id = single.getOrDefault(entry, -1);
        return id < -1 && items.get(-2 - id).kind.equals(kind) ? id : -1;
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
