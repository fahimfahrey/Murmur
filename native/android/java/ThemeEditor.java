package local.murmur.voice;

import android.app.Activity;
import android.content.ClipData;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.view.*;
import android.widget.*;
import static local.murmur.voice.Palette.*;

public final class ThemeEditor extends Activity {
    private int[] colors;
    private int selected;
    private final TextView[] parts = new TextView[LABELS.length];
    private final TextView[] keys = new TextView[6];
    private final SeekBar[] channels = new SeekBar[3];
    private LinearLayout preview;
    private Waveform wave;
    private ImageView mic;
    private TextView detail;

    private int dp(int n) { return Ui.dp(this, n); }

    private LinearLayout row(LinearLayout page, int height) {
        LinearLayout line = new LinearLayout(this);
        line.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, dp(height));
        lp.topMargin = dp(5);
        page.addView(line, lp);
        return line;
    }

    private TextView cell(LinearLayout row, String label, int size) {
        TextView v = Ui.text(this, label, size, 0xFF12352E, Ui.sans(true));
        v.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0, -1, 1);
        lp.setMargins(dp(2),0,dp(2),0);
        row.addView(v, lp);
        return v;
    }

    private void target(View v, int index) {
        v.setOnClickListener(button -> { selected = index; paint(); });
        v.setOnDragListener((button, event) -> {
            if (!(event.getLocalState() instanceof Integer)) return false;
            switch (event.getAction()) {
                case DragEvent.ACTION_DRAG_ENTERED: button.setAlpha(.6f); break;
                case DragEvent.ACTION_DRAG_EXITED:
                case DragEvent.ACTION_DRAG_ENDED: button.setAlpha(1); break;
                case DragEvent.ACTION_DROP:
                    colors[selected = index] = (Integer) event.getLocalState();
                    paint();
                    break;
            }
            return true;
        });
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        colors = state == null ? read(getSharedPreferences("murmur", MODE_PRIVATE)) : state.getIntArray("colors");
        selected = state == null ? PANEL : state.getInt("selected");
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(0xFFF3F7F4);
        scroll.setOnApplyWindowInsetsListener((v,i) -> {
            v.setPadding(i.getSystemWindowInsetLeft(), i.getSystemWindowInsetTop(),
                i.getSystemWindowInsetRight(), i.getSystemWindowInsetBottom());
            return i;
        });
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(dp(12), dp(8), dp(12), dp(20));
        scroll.addView(page);
        setContentView(scroll);
        LinearLayout top = row(page, 46);
        cell(top, "Cancel", 14).setOnClickListener(v -> finish());
        cell(top, "Theme", 19);
        TextView save = cell(top, "Apply", 14);
        save.setBackground(Ui.ripple(Ui.round(0xFF126252, 24, this), 0x33FFFFFF));
        save.setTextColor(Color.WHITE);
        save.setOnClickListener(v -> {
            getSharedPreferences("murmur", MODE_PRIVATE).edit().putString(PREF, encode(colors)).apply();
            finish();
        });
        preview = new LinearLayout(this);
        preview.setOrientation(LinearLayout.VERTICAL);
        preview.setPadding(dp(8),dp(5),dp(8),dp(12));
        page.addView(preview);
        FrameLayout voice = new FrameLayout(this);
        preview.addView(voice, -1, dp(46));
        wave = new Waveform(this);
        wave.surroundMic(dp(44));
        voice.addView(wave, new FrameLayout.LayoutParams(-1, dp(28), Gravity.CENTER));
        mic = Ui.icon(this, R.drawable.ic_mic, Color.BLACK, 44);
        voice.addView(mic, new FrameLayout.LayoutParams(dp(44),dp(44),Gravity.CENTER));
        target(wave, WAVE);
        target(mic, DISC);
        target(preview, PANEL);
        LinearLayout line = row(preview, 44);
        for (int i=0; i<keys.length; i++) {
            keys[i] = cell(line, new String[]{"Q","W","E","R","T","Y"}[i], 17);
            target(keys[i], KEY);
        }
        LinearLayout presets = row(page, 44);
        for (int i=0; i<NAMES.length; i++) {
            final int n=i;
            TextView v = cell(presets, NAMES[i], 13);
            int[] sample = parse(PRESETS[n]);
            v.setBackground(Ui.ripple(Ui.round(sample[PANEL], 12, this), 0x33555555));
            v.setTextColor(sample[ACCENT]);
            v.setOnClickListener(button -> { colors = parse(PRESETS[n]); paint(); });
        }
        cell(row(page, 42), "Drag a color onto a part, or select a part and tap a color.", 12);
        for (String spec : new String[]{"FFFFFF E2E8F0 94A3B8 334155 111827 000000 09332D 1B7A69",
                "B9F77D 44DFBA 62D9FF 457CFF AB94FF FF89BA FF836B FFCA61"}) {
            LinearLayout strip = row(page, 39);
            for (String hex : spec.split(" ")) {
                int c = Color.parseColor("#" + hex);
                TextView chip = cell(strip, "", 12);
                chip.setContentDescription("Color #" + hex);
                GradientDrawable circle = Ui.oval(c);
                circle.setStroke(dp(1), 0x30000000);
                chip.setBackground(circle);
                chip.setOnClickListener(v -> { colors[selected] = c; paint(); });
                chip.setOnLongClickListener(v -> v.startDragAndDrop(ClipData.newPlainText("Color", hex),
                    new View.DragShadowBuilder(v), Integer.valueOf(c), 0));
            }
        }
        LinearLayout group = null;
        for (int i=0; i<parts.length; i++) {
            if (i%3 == 0) group = row(page, 44);
            parts[i] = cell(group, LABELS[i], 13);
            target(parts[i], i);
        }
        detail = cell(row(page, 38), "", 13);
        for (int i=0; i<3; i++) {
            LinearLayout bar = row(page, 42);
            SeekBar slider = channels[i] = new SeekBar(this);
            slider.setMax(255);
            slider.setContentDescription(new String[]{"Red", "Green", "Blue"}[i]);
            bar.addView(Ui.text(this, new String[]{"R", "G", "B"}[i], 14, 0xFF12352E, Ui.sans(true)), dp(24), -2);
            bar.addView(slider, new LinearLayout.LayoutParams(0,-1,1));
            slider.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
                public void onStartTrackingTouch(SeekBar b) {}
                public void onStopTrackingTouch(SeekBar b) {}
                public void onProgressChanged(SeekBar b, int value, boolean user) {
                    if (!user) return;
                    colors[selected] = Color.rgb(channels[0].getProgress(), channels[1].getProgress(), channels[2].getProgress());
                    paint();
                }
            });
        }
        paint();
    }

    @Override protected void onSaveInstanceState(Bundle out) {
        out.putIntArray("colors", colors);
        out.putInt("selected", selected);
        super.onSaveInstanceState(out);
    }

    private void paint() {
        preview.setBackground(Ui.round(colors[PANEL], 20, this));
        wave.setBarColor(colors[WAVE]);
        mic.setBackground(Ui.oval(colors[DISC]));
        mic.setColorFilter(colors[MIC]);
        for (TextView k : keys) {
            k.setBackground(Ui.ripple(Ui.round(colors[KEY], 10, this), colors[PRESS]));
            k.setTextColor(colors[LETTER]);
        }
        for (int i=0; i<parts.length; i++) {
            GradientDrawable bg = Ui.round(colors[i], 10, this);
            if (i == selected) bg.setStroke(dp(3), contrast(colors[i]));
            parts[i].setBackground(bg);
            parts[i].setSelected(i == selected);
            parts[i].setTextColor(contrast(colors[i]));
        }
        int c = colors[selected];
        detail.setText(LABELS[selected] + "   #" + hex(c));
        channels[0].setProgress(Color.red(c));
        channels[1].setProgress(Color.green(c));
        channels[2].setProgress(Color.blue(c));
    }
}
