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

/** Scrollable region browser, shared by Classic and Modern. The game owns the area names and ranking. */
final class WayfinderPicker extends Dialog {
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
    private TextView heading;

    private static native int[] matches(long id, String query);
    static native void complete(long id, int zone, String label);

    private static final class Zone {
        final int id;
        final String name, area;
        Zone(JSONArray row) throws JSONException {
            id = row.getInt(0);
            name = row.getString(1);
            area = row.getString(2);
        }
    }

    WayfinderPicker(VanaClientNativeActivity activity, long request, String payload) throws JSONException {
        super(activity, android.R.style.Theme_Material_NoActionBar);
        owner = activity;
        id = request;
        JSONObject data = new JSONObject(payload);
        rename = !data.isNull("label");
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
        TextView title = text(rename ? "Rename pin" : "Find a zone", 20, TEXT, true);
        title.setGravity(Gravity.CENTER_VERTICAL);
        top.addView(title, flex());
        TextView back = action("Back to map", false);
        back.setOnClickListener(v -> dismiss());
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
        mic.setContentDescription(rename ? "Dictate pin name" : "Speak zone name");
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

        if (rename) {
            TextView save = action("Save name", true);
            save.setOnClickListener(v -> saveName());
            LinearLayout.LayoutParams button = row(48);
            button.topMargin = dp(14);
            page.addView(save, button);
        } else {
            LinearLayout heads = strip(LinearLayout.HORIZONTAL);
            heads.addView(text("REGIONS", 12, MUTED, true), weighted(0.36f));
            heading = text("", 12, GOLD, true);
            heads.addView(heading, weighted(0.64f));
            page.addView(heads, row(34));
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
                selection = results.get(pos).id;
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
        title.setFocusableInTouchMode(true);
        title.requestFocus();
        setContentView(page);
        setOnDismissListener(dialog -> {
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

    private void refresh() {
        String q = input.getText().toString().trim();
        results.clear();
        if (!q.isEmpty()) {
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
        heading.setText(results.isEmpty() ? "No matches. Try a shorter name." :
                (q.isEmpty() ? region : "Best matches") + "   ·   " + results.size());
        ((BaseAdapter) areas.getAdapter()).notifyDataSetChanged();
        ((BaseAdapter) places.getAdapter()).notifyDataSetChanged();
        if (!results.isEmpty()) places.setSelection(0);
    }

    private ListView list(boolean left) {
        ListView list = new ListView(owner);
        list.setDividerHeight(1);
        list.setAdapter(new BaseAdapter() {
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
                    label.addView(text(z.name,17,TEXT,true));
                    label.addView(text(z.area,13,MUTED,false));
                    line.addView(label, weighted(1));
                    line.addView(text("›",25,AQUA,true));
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
