package local.murmur.voice;

import android.content.SharedPreferences;
import android.graphics.Color;

final class Palette {
    static final String PREF = "keyboardPalette";
    static final int PANEL=0, KEY=1, LETTER=2, PRESS=3, WAVE=4, MIC=5, DISC=6, ACTION=7, ACCENT=8;
    static final String[] LABELS = {"Panel", "Keys", "Letters", "Pressed", "Waveform",
        "Mic icon", "Mic circle", "Edit keys", "Highlight"};
    static final String[] NAMES = {"Jade", "Paper", "Ocean", "Dusk"};
    static final String[] PRESETS = {
        "0A2B26 1B4A42 E7F6EF 477D70 B9F77D 0A352F B9F77D 24594F B9F77D",
        "E6EAEF FFFFFF 202B39 BBD8ED 146B63 FFFFFF 12645C CFDBE5 13594F",
        "0C1935 22365B F0F7FF 4673AF 68DBFF 08224D 7FD9FE 304975 8FDEFF",
        "301C36 503658 FFF0F4 825B82 FFB8AB 322038 FFC2B8 69466A EEC0F6"
    };
    static int[] parse(String spec) {
        String[] parts = spec.split(" ");
        int[] colors = new int[LABELS.length];
        for (int i=0; i<colors.length; i++) colors[i] = Color.parseColor("#" + parts[i]);
        return colors;
    }
    static int[] read(SharedPreferences prefs) {
        String spec = prefs.getString(PREF, PRESETS[0]);
        return parse(spec != null && spec.matches("[a-fA-F0-9]{6}( [a-fA-F0-9]{6}){8}") ? spec : PRESETS[0]);
    }
    static String hex(int color) {
        return String.format(java.util.Locale.ROOT, "%06X", color & 0xffffff);
    }
    static String encode(int[] colors) {
        String[] parts = new String[colors.length];
        for (int i=0; i<parts.length; i++) parts[i] = hex(colors[i]);
        return String.join(" ", parts);
    }
    static int contrast(int bg) {
        return Color.luminance(bg) > .18 ? Color.BLACK : Color.WHITE;
    }
}
