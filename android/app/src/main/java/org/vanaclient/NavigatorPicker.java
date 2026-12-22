package org.vanaclient;

import android.app.Dialog;
import android.os.Build;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.text.Editable;
import android.text.InputFilter;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.BaseAdapter;
import android.widget.EditText;
import android.widget.ImageButton;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/** Destination browser, shared by Classic and Modern. The game owns the area names and ranking. */
final class NavigatorPicker extends Dialog {
    private static final int INK = 0xff0c1824, FIELD = 0xff193040, AQUA = 0xff5ee3d0;
    private static final int TEXT = 0xffe6f2f8, MUTED = 0xffa0bbcb, GOLD = 0xffffcc70;
    private static final String LOCAL = "Nearby", ALL = "All zones";
    private final long id;
    private final VanaClientNativeActivity owner;
    private final EditText input;
    private final Map<Integer, Zone> zones = new LinkedHashMap<>();
    private final List<Integer> nearby = new ArrayList<>();
    private final List<String> regions = new ArrayList<>();
    private final List<Zone> results = new ArrayList<>();
    private final Map<String,Integer> counts = new TreeMap<>();
    private String region = LOCAL;
    private int selection = -1;
    private final boolean rename;
    private ListView areas, places;
    private TextView heading, regionHeading, back, reference, wiki;
    private DestinationIndex.Item manual;
    private final DestinationIndex index = new DestinationIndex();
    private final DestinationIndex.Browser browser = new DestinationIndex.Browser(index);
    private final java.util.Set<String> loading = new java.util.HashSet<>();
    private final java.util.Set<String> failed = new java.util.HashSet<>();
    private final Map<String, TextView> tabs = new LinkedHashMap<>();
    private final boolean journalReady;
    private String category = "Zones", entry = "";

    private static native String catalogue(long id, boolean missions);
    private static native String zoneNames(long id, String query);
    private static native int[] matches(long id, String query);
    static native void complete(long id, int zone, String label);

    private static final class Zone {
        final int id;
        final String name, area;
        final DestinationIndex.Item item;
        Zone(DestinationIndex.Item target, boolean steps, boolean single) {
            item = target;
            id = target.id;
            name = steps ? target.detail : target.title;
            String prefix = target.log.isEmpty() ? "" : target.log + "  ·  ";
            area = steps ? target.area : prefix + (target.key.isEmpty() || single
                    ? target.detail + "  ·  " + target.area
                    : target.available ? "See locations" : target.detail);
        }
        Zone(Zone zone, String name, int choice) {
            id = choice;
            item = null;
            this.name = name;
            area = zone.name + (choice < -1 ? "  ·  Guide location" : "  ·  Zone only");
        }
        Zone(JSONArray row) throws JSONException {
            item = null;
            id = row.getInt(0);
            name = row.getString(1);
            area = row.getString(2);
        }
    }

    NavigatorPicker(VanaClientNativeActivity activity, long request, String payload) throws JSONException {
        super(activity, android.R.style.Theme_Material_NoActionBar);
        owner = activity;
        id = request;
        JSONObject data = new JSONObject(payload);
        rename = !data.isNull("label");
        journalReady = data.optBoolean("ready");
        entry = data.isNull("focus") ? "" : data.getString("focus");
        if (!entry.isEmpty()) category = entry.startsWith("m:") ? "Missions" : "Quests";
        fillIndex(index, data.optJSONArray("items"));
        JSONArray rows = data.getJSONArray("zones");
        for (int i = 0; i < rows.length(); i++) {
            Zone zone = new Zone(rows.getJSONArray(i));
            zones.put(zone.id, zone);
            counts.put(zone.area, counts.getOrDefault(zone.area, 0) + 1);
        }
        JSONArray neighbours = data.getJSONArray("near");
        for (int i = 0; i < neighbours.length(); i++) {
            int zone = neighbours.getInt(i);
            if (zones.containsKey(zone) && !nearby.contains(zone)) nearby.add(zone);
        }
        if (!nearby.isEmpty()) regions.add(LOCAL);
        else region = ALL;
        regions.add(ALL);
        regions.addAll(counts.keySet());
        counts.put(LOCAL, nearby.size());
        counts.put(ALL, zones.size());

        LinearLayout page = strip(LinearLayout.VERTICAL);
        page.setPadding(dp(22), dp(10), dp(22), dp(8));
        page.setBackgroundColor(INK);
        LinearLayout top = strip(LinearLayout.HORIZONTAL);
        if (rename) {
            top.addView(text("Rename pin", 20, TEXT, true), flex());
        } else {
            for (String name : new String[]{"Zones","NPCs","Missions","Quests","Players"}) {
                TextView tab = text(name, 15, TEXT, true);
                tab.setGravity(Gravity.CENTER);
                tab.setOnClickListener(v -> browse(name, ""));
                tabs.put(name, tab);
                top.addView(tab, flex());
            }
        }
        back = action("Back to map", false);
        back.setOnClickListener(v -> goBack());
        top.addView(back);
        page.addView(top, row(46));

        LinearLayout bar = strip(LinearLayout.HORIZONTAL);
        bar.setBackground(fill(FIELD));
        input = new EditText(activity);
        input.setBackground(null);
        input.setSingleLine(true);
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        input.setImeOptions(EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN |
                (rename ? EditorInfo.IME_ACTION_DONE : EditorInfo.IME_ACTION_SEARCH));
        input.setHint(rename ? "Pin name" : "Type or say a zone name");
        input.setHintTextColor(MUTED);
        input.setTextColor(TEXT);
        input.setTextSize(17);
        input.setPadding(dp(15),0,dp(8),0);
        input.setFilters(new InputFilter[]{new InputFilter.LengthFilter(rename ? 40 : 80)});
        if (rename) {
            input.setText(data.getString("label"));
            input.selectAll();
        }
        bar.addView(input, flex());
        ImageButton mic = new ImageButton(activity);
        mic.setContentDescription(rename ? "Dictate pin name" : "Speak destination");
        mic.setImageResource(android.R.drawable.ic_btn_speak_now);
        mic.setColorFilter(INK);
        mic.setBackground(fill(AQUA));
        mic.setOnClickListener(v -> owner.speakDestination(this));
        if (!rename) {
            TextView clear = action("Clear", false);
            clear.setOnClickListener(v -> input.setText(""));
            bar.addView(clear);
        }
        bar.addView(mic, new LinearLayout.LayoutParams(dp(56), dp(48)));
        page.addView(bar, row(48));

        if (!rename) {
            reference = text("", 14, GOLD, false);
            reference.setPadding(dp(10),dp(4),dp(10),dp(4));
            reference.setMaxLines(2);
            reference.setEllipsize(android.text.TextUtils.TruncateAt.END);
            reference.setOnClickListener(v -> {
                if (manual != null) new android.app.AlertDialog.Builder(owner)
                        .setTitle(manual.title).setMessage(manual.detail + "\n\n" + manual.area)
                        .setPositiveButton("Close", null).show();
            });
            page.addView(reference, new LinearLayout.LayoutParams(-1, -2));
            if (index.needsSearch(category, entry)) {
                manual = index.results(category, entry, "").get(0);
                category = "NPCs";
                entry = "";
            }
        }

        if (rename) {
            TextView save = action("Save name", true);
            save.setOnClickListener(v -> saveName());
            LinearLayout.LayoutParams button = row(48);
            button.topMargin = dp(14);
            page.addView(save, button);
        } else {
            LinearLayout heads = strip(LinearLayout.HORIZONTAL);
            regionHeading = text("REGIONS", 12, MUTED, true);
            regionHeading.setGravity(Gravity.CENTER);
            regionHeading.setOnClickListener(v -> {
                if (!entry.isEmpty() || !isJournal()) return;
                browser.activeOnly = !browser.activeOnly;
                failed.remove(category);
                refresh();
            });
            regionHeading.setMinimumHeight(dp(42));
            heads.addView(regionHeading, weighted(0.36f));
            heading = text("", 13, GOLD, true);
            heading.setPadding(dp(10), 0, 0, 0);
            heading.setMaxLines(2);
            heading.setEllipsize(android.text.TextUtils.TruncateAt.END);
            heads.addView(heading, weighted(0.64f));
            wiki = action("BG Wiki ↗", false);
            wiki.setContentDescription("Open this walkthrough in your browser");
            heads.addView(wiki);
            page.addView(heads, row(42));
            LinearLayout body = strip(LinearLayout.HORIZONTAL);
            body.setGravity(Gravity.TOP);
            areas = list(true);
            places = list(false);
            body.addView(areas, weighted(0.36f));
            body.addView(places, weighted(0.64f));
            page.addView(body, new LinearLayout.LayoutParams(-1, 0, 1f));
            areas.setOnItemClickListener((parent,v,pos,key) -> {
                region = regions.get(pos);
                if (input.length() != 0) input.setText("");
                else refresh();
                hideKeyboard();
            });
            places.setOnItemClickListener((parent,v,pos,key) -> {
                Zone row = results.get(pos);
                if (row.item != null) {
                    if (!row.item.available) {
                        if (!row.item.key.isEmpty()) {
                            manual = row.item;
                            browse("NPCs", "");
                        }
                        return;
                    }
                    if (entry.isEmpty() && !row.item.key.isEmpty()) {
                        if (current().onlyStop(category, row.item.key) == -1) {
                            browse(category, row.item.key);
                            return;
                        }
                    }
                }
                selection = row.id;
                dismiss();
            });
            input.addTextChangedListener(new TextWatcher() {
                public void beforeTextChanged(CharSequence s,int st,int count,int after) {}
                public void onTextChanged(CharSequence s,int st,int before,int count) {}
                public void afterTextChanged(Editable s) { refresh(); }
            });
            refresh();
        }
        input.setOnEditorActionListener((v,action,event) -> {
            if (rename) saveName(); else hideKeyboard();
            return true;
        });
        top.setFocusableInTouchMode(true);
        top.requestFocus();
        setContentView(page);
        setOnDismissListener(dialog -> {
            input.removeCallbacks(retryNames);
            complete(id,selection,selection==0 ? input.getText().toString().trim() : "");
            owner.pickerClosed(this);
        });
        Window window = getWindow();
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false);
            page.setOnApplyWindowInsetsListener((view, bars) -> {
                android.graphics.Insets safe = bars.getInsets(WindowInsets.Type.systemBars()
                        | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                boolean typing = bars.isVisible(WindowInsets.Type.ime());
                top.setVisibility(typing ? View.GONE : View.VISIBLE);
                view.setPadding(safe.left + dp(22), safe.top + dp(4), safe.right + dp(22), safe.bottom + dp(6));
                return bars;
            });
        }
        window.setStatusBarColor(INK);
        window.setNavigationBarColor(INK);
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE |
                WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
    }

    private static void fillIndex(DestinationIndex index, JSONArray items) throws JSONException {
        for (int i = 0; items != null && i < items.length(); i++) {
            JSONObject item = items.getJSONObject(i);
            index.add(item.getString("kind"), item.getString("key"), item.getString("title"),
                    item.getString("detail"), item.getString("area"), item.getBoolean("available"),
                    item.isNull("page") ? "" : item.getString("page"));
        }
    }

    private boolean isJournal() {
        return category.equals("Missions") || category.equals("Quests");
    }

    private DestinationIndex current() {
        // Journal shortcuts can directly preview an active step before either book is loaded.
        if (!entry.isEmpty() && !browser.books.containsKey(category)
                && !index.results(category, entry, "").isEmpty()) return index;
        return browser.select(category);
    }

    private void loadBook(String kind) {
        if (failed.contains(kind) || !loading.add(kind)) return;
        new Thread(() -> {
            DestinationIndex loaded = null;
            try {
                String json = catalogue(id, kind.equals("Missions"));
                if (json != null) {
                    JSONObject data = new JSONObject(json);
                    DestinationIndex book = new DestinationIndex(data.getInt("offset"));
                    fillIndex(book, data.getJSONArray("items"));
                    loaded = book;
                }
            } catch (JSONException ignored) {
                // Leave the character's journal available even if the full index fails.
            }
            final DestinationIndex ready = loaded;
            owner.runOnUiThread(() -> {
                if (!isShowing()) return;
                loading.remove(kind);
                if (ready == null) failed.add(kind);
                else browser.books.put(kind, ready);
                if (kind.equals(category) && browser.showAll(kind)) refresh();
            });
        }, "navigator-journal").start();
    }

    void showOrPreview() {
        int only = index.onlyStop(category, entry);
        if (only == -1) {
            show();
            if (current() == null) refresh();
        } else {
            complete(id, only, "");
            owner.pickerClosed(this);
        }
    }

    private void browse(String kind, String key) {
        if (!kind.equals("NPCs") && !kind.equals("Zones")) manual = null;
        category = kind;
        entry = key;
        hideKeyboard();
        if (input.length() == 0) refresh();
        else input.setText("");
    }

    private void goBack() {
        if (entry.isEmpty()) dismiss();
        else browse(category, "");
    }

    @Override public void onBackPressed() { goBack(); }

    private void saveName() {
        if (input.getText().toString().trim().isEmpty()) {
            input.setError("Enter a name");
            return;
        }
        selection = 0;
        dismiss();
    }

    void transcript(String words) {
        if (!isShowing() || words == null || words.trim().isEmpty()) return;
        input.setText(words);
        input.setSelection(input.length());
        hideKeyboard();
    }

    private void hideKeyboard() {
        owner.getSystemService(InputMethodManager.class).hideSoftInputFromWindow(input.getWindowToken(),0);
    }

    private final Runnable retryNames = () -> {
        if (isShowing() && category.equals("NPCs")) refresh();
    };

    private void appendZoneNames(String query) {
        if (query.isEmpty()) return;
        String json = zoneNames(id, query);
        if (json == null) return;
        if (json.isEmpty()) {
            input.postDelayed(retryNames, 300);
            return;
        }
        try {
            JSONArray rows = new JSONArray(json);
            for (int i = 0; i < rows.length(); i++) {
                JSONArray row = rows.getJSONArray(i);
                Zone zone = zones.get(row.getInt(0));
                String name = row.getString(1);
                if (zone == null) continue;
                boolean exact = false;
                for (Zone existing : results) {
                    if (existing.item != null && name.equalsIgnoreCase(existing.name)
                            && zone.name.equals(existing.item.area)) {
                        exact = true;
                        break;
                    }
                }
                if (!exact) results.add(new Zone(zone, name, row.optInt(2, zone.id)));
            }
        } catch (JSONException ignored) {
            // Nearby results are independent of the optional name index.
        }
    }

    private void refresh() {
        input.removeCallbacks(retryNames);
        String q = input.getText().toString().trim();
        results.clear();
        boolean zonesOnly = category.equals("Zones");
        reference.setVisibility(manual == null ? View.GONE : View.VISIBLE);
        if (manual != null) reference.setText(manual.title + "  ·  " + manual.detail
                + "\nTap for journal details  ·  " + manual.area.replace('\n', ' '));
        areas.setVisibility(zonesOnly ? View.VISIBLE : View.GONE);
        boolean filter = isJournal() && entry.isEmpty();
        regionHeading.setVisibility(zonesOnly || filter ? View.VISIBLE : View.GONE);
        regionHeading.setEnabled(filter);
        regionHeading.setText(filter ? (browser.activeOnly ? "Show all" : "Show active only") : "REGIONS");
        regionHeading.setTextColor(filter ? AQUA : MUTED);
        regionHeading.setBackground(filter ? fill(FIELD) : null);
        for (Map.Entry<String, TextView> tab : tabs.entrySet()) {
            boolean active = tab.getKey().equals(category);
            tab.getValue().setTextColor(active ? AQUA : MUTED);
            tab.getValue().setBackground(active ? fill(0xff1d454c) : null);
        }
        back.setText(entry.isEmpty() ? "Back to map" : "Back to " + category);
        input.setHint(entry.isEmpty() ? "Type or say a name" : "Find a stop, NPC or zone");
        DestinationIndex selected = current();
        if (selected == null) {
            if (isShowing()) loadBook(category);
        } else if (!zonesOnly) {
            boolean steps = !entry.isEmpty();
            for (DestinationIndex.Item item : selected.results(category, entry, q)) {
                boolean single = !steps && selected.onlyStop(category, item.key) != -1;
                results.add(new Zone(item, steps, single));
            }
            if (category.equals("NPCs")) appendZoneNames(q);
        } else if (!q.isEmpty()) {
            int[] ranked = matches(id,q);
            if (ranked != null) for (int key : ranked) {
                Zone z = zones.get(key);
                if (z != null) results.add(z);
            }
        } else {
            for (Zone zone : zones.values()) {
                if (region.equals(ALL) || region.equals(zone.area) || region.equals(LOCAL) && nearby.contains(zone.id)) {
                    results.add(zone);
                }
            }
        }
        if (zonesOnly && q.isEmpty()) results.sort((a,b) -> a.name.compareToIgnoreCase(b.name));
        String empty = "No matches. Try a shorter name.";
        if (q.isEmpty()) {
            if (!entry.isEmpty()) empty = "This journal entry is no longer active.";
            else if (category.equals("Players")) empty = "No other visible players nearby.";
            else if (browser.showAll(category)) empty = "No journal entries found in this installation.";
            else if (isJournal())
                empty = journalReady ? "No active entries. Tap Show all to browse." : "Open your in-game journal to load progress.";
        }
        if (selected == null) empty = failed.contains(category)
                ? "Journal unavailable. Check the installation or try active only."
                : "Loading all " + category + "…";
        String section = zonesOnly ? (q.isEmpty() ? region : "Best matches") :
                (category.equals("Players") ? "Nearby players  ·  Location at selection" :
                (category.equals("NPCs") ? "Search 3+ letters for more locations and zone records" : (browser.activeOnly ? "Active " : "All ") + category));
        if (!entry.isEmpty() && !results.isEmpty()) {
            DestinationIndex.Item first = results.get(0).item;
            section = first.title + (first.available ? "  ·  Choose a location" : "  ·  Tap for details");
        }
        DestinationIndex.Item guide = manual;
        if (!entry.isEmpty() && !results.isEmpty()) guide = results.get(0).item;
        String page = guide == null ? "" : guide.page;
        wiki.setVisibility(page.isEmpty() ? View.GONE : View.VISIBLE);
        if (!page.isEmpty()) wiki.setOnClickListener(v -> {
            android.net.Uri link = android.net.Uri.parse("https://www.bg-wiki.com/ffxi/" + page);
            try {
                owner.startActivity(new android.content.Intent(android.content.Intent.ACTION_VIEW, link));
            } catch (android.content.ActivityNotFoundException noBrowser) {
                android.widget.Toast.makeText(owner, "No web browser available.", android.widget.Toast.LENGTH_SHORT).show();
            }
        });
        heading.setText(results.isEmpty() ? empty : section + "   ·   " + results.size());
        ((BaseAdapter) areas.getAdapter()).notifyDataSetChanged();
        ((BaseAdapter) places.getAdapter()).notifyDataSetChanged();
        if (!results.isEmpty()) places.setSelection(0);
    }

    private ListView list(boolean left) {
        ListView list = new ListView(owner);
        list.setDividerHeight(1);
        list.setAdapter(new BaseAdapter() {
            @Override public boolean areAllItemsEnabled() { return left; }
            @Override public boolean isEnabled(int i) {
                return left || results.get(i).item == null || results.get(i).item.available
                        || !results.get(i).item.key.isEmpty();
            }
            public int getCount() { return left ? regions.size() : results.size(); }
            public Object getItem(int i) { return left ? regions.get(i) : results.get(i); }
            public long getItemId(int i) { return i; }
            public View getView(int i, View recycled, ViewGroup group) {
                boolean chosen = left && input.length()==0 && regions.get(i).equals(region);
                LinearLayout line = strip(LinearLayout.HORIZONTAL);
                line.setBackground(chosen ? fill(0xff1d454c) : null);
                line.setPadding(dp(12),dp(6),dp(12),dp(6));
                line.setMinimumHeight(dp(left ? 48 : 58));
                if (left) {
                    String area = regions.get(i);
                    line.addView(text(area,15,chosen ? AQUA : TEXT,chosen), weighted(1));
                    line.addView(text(String.valueOf(counts.get(area)),13,MUTED,false));
                } else {
                    Zone z = results.get(i);
                    LinearLayout label = strip(LinearLayout.VERTICAL);
                    label.addView(text(z.name,17,isEnabled(i) ? TEXT : MUTED,true));
                    label.addView(text(z.area,13,MUTED,false));
                    line.addView(label, weighted(1));
                    if (isEnabled(i)) line.addView(text("›",25,AQUA,true));
                }
                return line;
            }
        });
        return list;
    }

    private int dp(int n) { return Math.round(n * owner.getResources().getDisplayMetrics().density); }
    private GradientDrawable fill(int colour) {
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(colour);
        bg.setCornerRadius(dp(11));
        return bg;
    }
    private LinearLayout strip(int orientation) {
        LinearLayout v = new LinearLayout(owner);
        v.setOrientation(orientation);
        v.setGravity(Gravity.CENTER_VERTICAL);
        return v;
    }
    private TextView text(String label,int size,int colour,boolean bold) {
        TextView v = new TextView(owner);
        v.setText(label);
        v.setTextColor(colour);
        v.setTextSize(size);
        if (bold) v.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));
        return v;
    }
    private TextView action(String title,boolean primary) {
        TextView v = text(title,15,primary ? INK : AQUA,true);
        v.setGravity(Gravity.CENTER);
        v.setPadding(dp(14),0,dp(14),0);
        v.setMinimumHeight(dp(46));
        if (primary) v.setBackground(fill(AQUA));
        return v;
    }
    private static LinearLayout.LayoutParams weighted(float weight) {return new LinearLayout.LayoutParams(0,-2,weight);}
    private static LinearLayout.LayoutParams flex() {return new LinearLayout.LayoutParams(0,-1,1);}
    private LinearLayout.LayoutParams row(int height) {return new LinearLayout.LayoutParams(-1,dp(height));}
}
