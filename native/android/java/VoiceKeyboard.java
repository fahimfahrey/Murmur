package local.murmur.voice;

import static local.murmur.voice.Palette.*;
import static local.murmur.voice.SizeEditor.*;

import android.Manifest;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.PorterDuff;
import android.inputmethodservice.InputMethodService;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.InputType;
import android.view.Gravity;
import android.view.HapticFeedbackConstants;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.FrameLayout;
import android.widget.TextView;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** The Murmur voice keyboard. Speak, then insert the words into the field. */
public final class VoiceKeyboard extends InputMethodService {
    static { System.loadLibrary("voice"); }
    private static native boolean begin(android.content.res.AssetManager assets, boolean bn);
    private static native byte[] feed(short[] audio, boolean end);
    private static native void resetStream();
    private final ExecutorService captureThread = Executors.newSingleThreadExecutor();

    private int[] colors, sizes;
    private int insetLeft, insetRight, insetBottom;

    private final ExecutorService queue = Executors.newSingleThreadExecutor();
    private final Handler main = new Handler(Looper.getMainLooper());
    private volatile int session = 0;
    private volatile boolean listening = false;
    private volatile boolean busy = false;
    private volatile long startedAt = 0;
    private boolean bengali = true;
    private boolean blocked = true;
    private int active = -1;
    private int cursor = -1;
    private boolean selected;
    private boolean sent;
    private final java.util.ArrayDeque<Integer> expected = new java.util.ArrayDeque<>();

    private SharedPreferences prefs;
    private SharedPreferences.OnSharedPreferenceChangeListener prefListener;
    private LinearLayout root;
    private volatile Waveform wave;
    private TextView status;
    private TextView timer;
    private TextView openApp;
    private ImageView mic;
    private final List<View> tapKeys = new ArrayList<>();

    private final Runnable timerTick = new Runnable() {
        @Override
        public void run() {
            if (!listening || timer == null) return;
            long seconds = Math.max(0, (SystemClock.elapsedRealtime() - startedAt) / 1000);
            timer.setText(String.format(Locale.US, "%d:%02d", seconds / 60, seconds % 60));
            main.postDelayed(this, 250);
        }
    };

    private int dp(float value) {
        return Ui.dp(this, value);
    }

    private static float level(short[] pcm, int from, int count) {
        if (count <= 0) return 0f;
        double sum = 0;
        for (int i = from; i < from + count; i++) {
            double sample = pcm[i] / 32768.0;
            sum += sample * sample;
        }
        return (float) Math.min(1f, Math.sqrt(sum / count) * 6.0);
    }

    private void scale(View view, float amount) {
        view.animate().scaleX(amount).scaleY(amount).setDuration(90).start();
    }

    @Override
    public void onCreate() {
        super.onCreate();
        prefs = getSharedPreferences("murmur", MODE_PRIVATE);
        bengali = prefs.getBoolean("bn", true);
        colors = Palette.read(prefs);
        sizes = readSizes(prefs);
        // The setup screen can change the language while this keyboard is open.
        prefListener = (shared, key) -> {
            if (Palette.PREF.equals(key) || PREF_SIZE.equals(key)) {
                main.post(() -> {
                    colors = Palette.read(shared);
                    sizes = readSizes(shared);
                    if (deck != null) {
                        stylePanel();
                        drawKeys();
                    }
                });
                return;
            }
            if (!"bn".equals(key)) return;
            main.post(() -> {
                bengali = shared.getBoolean("bn", true);
                if (root != null) ready();
            });
        };
        prefs.registerOnSharedPreferenceChangeListener(prefListener);
    }

    @Override
    public View onCreateInputView() {
        prefs = getSharedPreferences("murmur", MODE_PRIVATE);
        bengali = prefs.getBoolean("bn", true);
        missingPermission();

        LinearLayout panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setBackground(Ui.round(colors[PANEL], 22, this));
        final boolean compact = getResources().getConfiguration().screenHeightDp < 450;
        panel.setOnApplyWindowInsetsListener((view, insets) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                int mask = WindowInsets.Type.navigationBars() | WindowInsets.Type.displayCutout();
                android.graphics.Insets bars = insets.getInsetsIgnoringVisibility(mask);
                // Android may consume navigation insets before dispatch to the IME.
                android.graphics.Insets display = getSystemService(android.view.WindowManager.class)
                    .getCurrentWindowMetrics().getWindowInsets().getInsetsIgnoringVisibility(mask);
                insetLeft = Math.max(bars.left, display.left);
                insetRight = Math.max(bars.right, display.right);
                insetBottom = Math.max(bars.bottom, display.bottom);
            } else {
                insetBottom = insets.getSystemWindowInsetBottom();
            }
            padPanel();
            return insets;
        });
        root = panel;

        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER);
        status = Ui.text(this, "", 13.5f, contrast(colors[PANEL]), Ui.sans(true));
        status.setGravity(Gravity.CENTER);
        status.setSingleLine(true);
        status.setEllipsize(android.text.TextUtils.TruncateAt.START);
        header.addView(status, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        timer = Ui.text(this, "0:00", 13, 0xFFFFD9B8, Ui.sans(true));
        timer.setVisibility(View.GONE);
        openApp = Ui.text(this, "Open Murmur", 12.5f, 0xFF173029, Ui.sans(true));
        openApp.setGravity(Gravity.CENTER);
        openApp.setPadding(dp(11), dp(6), dp(11), dp(6));
        openApp.setBackground(Ui.ripple(Ui.round(0xFFFFB67C, 12, this), colors[PRESS]));
        openApp.setClickable(true);
        openApp.setFocusable(true);
        openApp.setVisibility(View.GONE);
        openApp.setOnClickListener(view -> openSetup());
        panel.addView(header);
        if (compact) status.setVisibility(View.GONE);
        header.addView(timer);
        header.addView(openApp);

        Waveform waveform = new Waveform(this);
        waveform.setBarColor(0xFFB9F77D);
        FrameLayout controls = new FrameLayout(this);
        LinearLayout.LayoutParams controlsParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        controlsParams.topMargin = dp(3);
        panel.addView(controls, controlsParams);

        controls.addView(waveform, new FrameLayout.LayoutParams(-1, dp(32), Gravity.CENTER));
        wave = waveform;
        mic = new ImageView(this);
        mic.setScaleType(ImageView.ScaleType.FIT_CENTER);
        mic.setPadding(dp(8), dp(8), dp(8), dp(8));
        mic.setClickable(true);
        mic.setFocusable(true);
        mic.setElevation(dp(3));
        mic.setOnClickListener(view -> {
            if (listening) stop();
            else if (!busy) start();
        });
        mic.setOnTouchListener((view, event) -> touchMic(view, event));
        controls.addView(mic, new FrameLayout.LayoutParams(dp(50), dp(50), Gravity.CENTER));

        deck = new SwipePanel(this, direction -> switchTo(mode == 0 ? letters : 0, direction));
        panel.addView(deck);
        letters = Math.max(1, Math.min(3, prefs.getInt("letters", 1)));
        mode = prefs.getBoolean("symbols", true) ? 0 : letters;
        stylePanel();
        drawKeys();
        return panel;
    }

    private void padPanel() {
        int width = getResources().getConfiguration().screenWidthDp;
        int margin = dp(5 + Math.min(Math.max(0, width - 288), width * (100 - sizes[WIDTH]) / 100) / 2);
        root.setPadding(insetLeft + margin, dp(getResources().getConfiguration().screenHeightDp < 450 ? 2 : 8),
            insetRight + margin, Math.max(dp(10), insetBottom + dp(6)));
    }

    private void stylePanel() {
        padPanel();
        int height = getResources().getConfiguration().screenHeightDp;
        int w = sizes[MIC_W], h = Math.min(sizes[MIC_H], height < 450 ? 40 : height < 600 ? 56 : 84);
        int icon = Math.min(sizes[ICON], h - 6);
        mic.getLayoutParams().width = dp(w);
        mic.getLayoutParams().height = dp(h);
        int x = dp((w-icon)/2), y = dp((h-icon)/2);
        mic.setPadding(x,y,x,y);
        wave.surroundMic(dp(w));
        wave.getLayoutParams().height = dp(Math.min(sizes[BAR], h));
        root.requestLayout();
        root.setBackground(Ui.round(colors[PANEL], 22, this));
        wave.setBarColor(colors[WAVE]);
        timer.setTextColor(contrast(colors[PANEL]));
    }

    private static native String avro(String raw);
    private static final String[] NAMES = {"123", "English", "Avro", "Probhat"};
    private static final String[][] PROBHAT = {
        {"১২৩৪৫৬৭৮৯০", "দূীরটএুিওপেো", "াসডতগহজকল;'", "য়শচআবনম,।্"},
        {"!@#৳%^ঞৎ()", "ধঊঈড়ঠঐউইঔফৈৌ", "অষঢথঘঃঝখং:\"", "যঢ়ছঋভণঙৃঁ?"}
    };
    private SwipePanel deck;
    private int mode, letters;
    private boolean shift, locked;
    private long lastShift;
    private ImageView shiftKey;
    private final List<TextView> characters = new ArrayList<>();
    private String raw = "";

    private void finishWord() {
        if (raw.isEmpty()) return;
        raw = "";
        InputConnection ic = getCurrentInputConnection();
        if (ic != null) ic.finishComposingText();
    }

    private void compose(String next) {
        InputConnection ic = getCurrentInputConnection();
        if (!canEdit() || ic == null) return;
        String text = next.isEmpty() ? "" : avro(next);
        if (text == null) return;
        raw = next;
        if (next.isEmpty()) ic.commitText("", 1);
        else if (!ic.setComposingText(text, 1)) {
            raw = "";
            ic.commitText(text, 1);
        }
    }

    private void type(String value) {
        if (!canEdit()) return;
        if (mode == 2 && !value.equals(" ")) {
            if (raw.length() >= 128) finishWord();
            compose(raw + value);
        } else insertText(value);
        lastShift = 0;
        if (shift && !locked) {
            shift = false;
            refreshLabels();
        }
    }

    private void switchTo(int next, int direction) {
        if (busy || mode == next) return;
        finishWord();
        shift = locked = false;
        lastShift = 0;
        mode = next;
        if (mode != 0) letters = mode;
        prefs.edit().putInt("letters", letters).putBoolean("symbols", mode == 0).apply();
        drawKeys();
        deck.setTranslationX(dp(22) * direction);
        deck.setAlpha(.65f);
        deck.animate().translationX(0).alpha(1).setDuration(130).start();
    }

    private LinearLayout row(int height) {
        LinearLayout row = new LinearLayout(this);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, dp(height));
        params.topMargin = dp(3);
        deck.addView(row, params);
        return row;
    }

    private void icon(LinearLayout row, int image, String name, float weight, Runnable action) {
        ImageView button = new ImageView(this);
        button.setImageResource(image);
        button.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
        if (image == R.drawable.key_shift) shiftKey = button;
        button.setContentDescription(name);
        button.setTooltipText(name);
        button.setFocusable(true);
        int bg = colors[ACTION];
        button.setColorFilter(colors[LETTER]);
        button.setBackground(Ui.ripple(Ui.round(bg, 10, this), colors[PRESS]));
        button.setOnClickListener(v -> {
            v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
            action.run();
        });
        tapKeys.add(button);
        row.addView(button, keyParams(weight));
    }

    private String[] layout() {
        if (mode == 0) return new String[]{".,।?!:;-()", "{}|\"'@#/*=", "0123456789", "[]+_%&$<>~"};
        if (mode == 3) return PROBHAT[shift ? 1 : 0];
        return new String[]{shift ? "!@#$%^&*()" : "1234567890", "qwertyuiop",
            mode == 2 ? "asdfghjkl:" : "asdfghjkl", mode == 2 ? "zxcvbnm`,." : "zxcvbnm,."};
    }

    private void refreshLabels() {
        int slot = 0;
        for (String line : layout()) {
            String labels = shift ? line.toUpperCase(Locale.ROOT) : line;
            for (int i = 0; i < labels.length(); i++) {
                TextView k = characters.get(slot++);
                String ch = labels.substring(i, i + 1);
                k.setTag(ch);
                String hint = "";
                if (mode == 3 && slot == 1) hint = shift ? ", hold for tilde" : ", hold for joiner";
                if (mode == 3 && slot == 10) hint = shift ? ", hold for double danda" : ", hold for non-joiner";
                k.setContentDescription(ch + hint);
                k.setTypeface(ch.charAt(0) >= 0x0964 ? Ui.bengali(this) : Ui.sans(true));
                int kind = Character.getType(ch.charAt(0));
                k.setText(kind == Character.COMBINING_SPACING_MARK || kind == Character.NON_SPACING_MARK ? "◌" + ch : ch);
            }
        }
        if (shiftKey != null) {
            shiftKey.setContentDescription(locked ? "Caps lock" : "Shift");
            shiftKey.setSelected(shift);
            shiftKey.setColorFilter(shift ? contrast(locked ? 0xFFFFB67C : colors[ACCENT]) : colors[LETTER]);
            int bg = locked ? 0xFFFFB67C : shift ? colors[ACCENT] : colors[ACTION];
            shiftKey.setBackground(Ui.ripple(Ui.round(bg, 10, this), colors[PRESS]));
        }
    }

    private void drawKeys() {
        deck.removeAllViews();
        tapKeys.clear();
        int height = getResources().getConfiguration().screenHeightDp;
        int h = Math.min(sizes[HEIGHT], Math.max(28, (height - 110 - sizes[MIC_H]) / 9));
        LinearLayout tabs = row(Math.min(38, h));
        for (int i = 0; i < NAMES.length; i++) {
            final int index = i;
            TextView tab = key(NAMES[i], i == 0 ? "Numbers and symbols" : NAMES[i], false,
                () -> switchTo(index, Integer.compare(index, mode)));
            tab.setTextSize(13);
            tab.setSelected(i == mode);
            tab.setBackground(Ui.ripple(Ui.round(i == mode ? colors[ACCENT] : 0, 18, this), colors[PRESS]));
            tab.setTextColor(i == mode ? contrast(colors[ACCENT]) : contrast(colors[PANEL]));
            tabs.addView(tab, keyParams(1));
        }
        characters.clear();
        shiftKey = null;
        for (String line : layout()) {
            LinearLayout keys = row(h);
            for (int i = 0; i < line.length(); i++) {
                int slot = characters.size();
                TextView k = key("", "", false, () -> type((String) characters.get(slot).getTag()));
                k.setPadding(0,0,0,0);
                k.setTextSize(sizes[FONT]);
                k.setAutoSizeTextTypeUniformWithConfiguration(11, sizes[FONT], 1, android.util.TypedValue.COMPLEX_UNIT_SP);
                if (mode == 3) {
                    // Probhat's desktop grave and backslash keys are on the outer
                    // ends of the number row on phones, including their Shift forms.
                    if (slot == 0 || slot == 9) {
                        k.setOnLongClickListener(view -> {
                            if (!canEdit()) return false;
                            type(slot == 0 ? (shift ? "~" : "\u200D") : (shift ? "॥" : "\u200C"));
                            return true;
                        });
                    }
                }
                characters.add(k);
                keys.addView(k, keyParams(1));
            }
        }
        LinearLayout actions = row(h);
        if (mode != 0) icon(actions, R.drawable.key_shift, locked ? "Caps lock" : "Shift", 1, () -> {
            long now = SystemClock.uptimeMillis();
            locked = shift && !locked && now - lastShift < 400;
            shift = locked || !shift;
            lastShift = now;
            refreshLabels();
        });
        icon(actions, R.drawable.key_word, "Delete word", 1, () -> { finishWord(); deleteWord(); });
        icon(actions, R.drawable.key_sentence, "Delete sentence", 1, () -> { finishWord(); deleteSentence(); });
        icon(actions, R.drawable.key_space, "Space", 1.9f, () -> type(" "));
        icon(actions, R.drawable.key_erase, "Backspace", 1, this::backspace);
        icon(actions, R.drawable.key_search, "Search", 1, () -> {
            finishWord();
            EditorInfo info = getCurrentInputEditorInfo();
            if (canEdit() && info != null && (info.imeOptions & EditorInfo.IME_MASK_ACTION) == EditorInfo.IME_ACTION_SEARCH)
                getCurrentInputConnection().performEditorAction(EditorInfo.IME_ACTION_SEARCH);
            else android.widget.Toast.makeText(this, "This field has no search action", android.widget.Toast.LENGTH_SHORT).show();
        });
        icon(actions, R.drawable.key_enter, "Enter", 1, () -> {
            finishWord();
            if (!canEdit()) return;
            if ((getCurrentInputEditorInfo().inputType & InputType.TYPE_TEXT_FLAG_MULTI_LINE) != 0)
                insertText("\n");
            else sendDownUpKeyEvents(KeyEvent.KEYCODE_ENTER);
        });
        refreshLabels();
        ready();
    }

    private TextView key(String label, String description, boolean banglaFace, Runnable action) {
        TextView key = new TextView(this);
        key.setText(label);
        key.setTextSize(16);
        key.setTextColor(colors[LETTER]);
        key.setTypeface(banglaFace ? Ui.bengali(this) : Ui.sans(true));
        key.setGravity(Gravity.CENTER);
        key.setSingleLine(true);
        key.setMinHeight(0);
        key.setPadding(dp(4), dp(4), dp(4), dp(4));
        key.setBackground(Ui.ripple(Ui.round(colors[KEY], 11, this), colors[PRESS]));
        key.setClickable(true);
        key.setFocusable(true);
        key.setContentDescription(description);
        key.setOnClickListener(view -> {
            if (!view.isEnabled()) return;
            view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
            action.run();
        });
        tapKeys.add(key);
        return key;
    }

    private LinearLayout.LayoutParams keyParams(float weight) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(0, -1, weight);
        int gap = dp(Math.min(sizes[GAP], getResources().getConfiguration().screenWidthDp < 360 ? 2 : 4));
        params.setMarginStart(gap);
        params.setMarginEnd(gap);
        return params;
    }

    private boolean canEdit() {
        return !blocked && !busy && getCurrentInputConnection() != null;
    }

    private void insertText(String value) {
        finishWord();
        if (!canEdit()) return;
        InputConnection target = getCurrentInputConnection();
        if (target != null) target.commitText(value, 1);
    }

    private void deleteBefore(InputConnection target, int count) {
        if (count <= 0) return;
        CharSequence selection = target.getSelectedText(0);
        if (selection != null && selection.length() > 0) {
            target.commitText("", 1);
            return;
        }
        if (target.deleteSurroundingText(count, 0)) return;
        target.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_DEL));
        target.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_DEL));
    }

    /** Delete one character, keeping trailing Bangla marks attached. */
    private void backspace() {
        if (!raw.isEmpty()) { compose(raw.substring(0, raw.length() - 1)); return; }
        if (!canEdit()) return;
        InputConnection target = getCurrentInputConnection();
        if (target == null) return;
        CharSequence before = target.getTextBeforeCursor(32, 0);
        String text = before == null ? "" : before.toString();
        if (text.isEmpty()) {
            deleteBefore(target, 1);
            return;
        }
        int end = text.length();
        android.icu.text.BreakIterator clusters = android.icu.text.BreakIterator.getCharacterInstance(Locale.ROOT);
        clusters.setText(text);
        int start = clusters.preceding(end);
        if (start < 0) return;
        deleteBefore(target, end - start);
    }

    private void deleteWord() {
        if (!canEdit()) return;
        InputConnection target = getCurrentInputConnection();
        if (target == null) return;
        CharSequence before = target.getTextBeforeCursor(256, 0);
        String text = before == null ? "" : before.toString();
        if (text.isEmpty()) {
            deleteBefore(target, 1);
            return;
        }
        int end = text.length();
        int i = end;
        while (i > 0 && Character.isWhitespace(text.charAt(i - 1))) i--;
        while (i > 0 && !Character.isWhitespace(text.charAt(i - 1))) i--;
        int count = end - i;
        deleteBefore(target, count <= 0 ? 1 : count);
    }

    private static boolean sentenceEnd(char c) {
        return c == '.' || c == '!' || c == '?' || c == '\n' || c == '\u0964';
    }

    /** Delete the last sentence, including its end mark. */
    private void deleteSentence() {
        if (!canEdit()) return;
        InputConnection target = getCurrentInputConnection();
        if (target == null) return;
        CharSequence before = target.getTextBeforeCursor(512, 0);
        String text = before == null ? "" : before.toString();
        if (text.isEmpty()) {
            deleteBefore(target, 1);
            return;
        }
        int end = text.length();
        int limit = end;
        while (limit > 0 && Character.isWhitespace(text.charAt(limit - 1))) limit--;
        if (limit > 0 && sentenceEnd(text.charAt(limit - 1))) limit--;
        while (limit > 0 && !sentenceEnd(text.charAt(limit - 1))) limit--;
        int count = end - limit;
        deleteBefore(target, count <= 0 ? 1 : count);
    }

    private boolean missingPermission() {
        return checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED;
    }

    private void openSetup() {
        cancel();
        Intent intent = new Intent(this, Setup.class);
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        startActivity(intent);
    }

    private boolean touchMic(View view, MotionEvent event) {
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                active = -1;
                if (!view.isEnabled()) return true;
                scale(view, 0.93f);
                if (listening) {
                    stop();
                } else if (!busy) {
                    start();
                    if (listening) {
                        active = session;
                        view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
                    }
                }
                return true;
            case MotionEvent.ACTION_UP:
                scale(view, 1f);
                if (active == session && listening
                    && event.getEventTime() - event.getDownTime() >= 300) {
                    stop();
                }
                active = -1;
                return true;
            case MotionEvent.ACTION_CANCEL:
                if (active == session) cancel();
                active = -1;
                scale(view, 1f);
                return true;
            default:
                return true;
        }
    }

    private void paintMic() {
        if (mic == null) return;
        boolean missing = missingPermission();
        if (listening) {
            mic.setBackground(Ui.oval(0xFFFFB67C));
            mic.setImageResource(R.drawable.ic_stop);
            mic.setColorFilter(0xFF173029, PorterDuff.Mode.SRC_IN);
            mic.setContentDescription("Stop and insert");
        } else if (busy) {
            mic.setBackground(Ui.oval(0xFF4E7A6B));
            mic.setImageResource(R.drawable.ic_mic);
            mic.setColorFilter(0xFFB5CEC4, PorterDuff.Mode.SRC_IN);
            mic.setContentDescription("Transcribing");
        } else if (!blocked && !missing) {
            mic.setBackground(Ui.oval(colors[DISC]));
            mic.setImageResource(R.drawable.ic_mic);
            mic.setColorFilter(colors[MIC], PorterDuff.Mode.SRC_IN);
            mic.setContentDescription("Speak");
        } else {
            mic.setBackground(Ui.oval(0xFF2A4C45));
            mic.setImageResource(R.drawable.ic_mic);
            mic.setColorFilter(0xFF7E9C92, PorterDuff.Mode.SRC_IN);
            mic.setContentDescription("Dictation unavailable");
        }
    }

    private void ready() {
        if (root == null || status == null) return;
        boolean missing = missingPermission();
        boolean usable = !blocked && !missing;
        boolean keysOn = !blocked && !busy;
        for (View key : tapKeys) {
            key.setEnabled(keysOn);
            key.setAlpha(keysOn ? 1f : 0.45f);
        }
        mic.setEnabled(usable && (!busy || listening));
        mic.setAlpha(usable && (!busy || listening) ? 1f : 0.55f);
        openApp.setVisibility(missing && !blocked ? View.VISIBLE : View.GONE);
        timer.setVisibility(listening ? View.VISIBLE : View.GONE);
        if (listening) {
            timer.setText(String.format(Locale.US, "%d:%02d",
                Math.max(0, (SystemClock.elapsedRealtime() - startedAt) / 1000) / 60,
                Math.max(0, (SystemClock.elapsedRealtime() - startedAt) / 1000) % 60));
        }
        if (wave != null) wave.setActive(listening);
        paintMic();
        status.setTypeface(Ui.sans(true));
        status.setTextColor(contrast(colors[PANEL]));
        if (blocked) status.setText("Not available in this field");
        else if (missing) status.setText("Microphone is off");
        else if (listening) status.setText("Listening · tap to stop");
        else if (busy) status.setText("Transcribing…");
        else status.setText("Ready · tap or hold the mic");
    }

    @Override
    public void onStartInput(EditorInfo info, boolean restart) {
        super.onStartInput(info, restart);
        raw = "";
        if (shift) { shift = locked = false; refreshLabels(); }
        cancel();
        cursor = info.initialSelStart;
        selected = info.initialSelStart != info.initialSelEnd;
        expected.clear();
        int cls = info.inputType & InputType.TYPE_MASK_CLASS;
        int var = info.inputType & InputType.TYPE_MASK_VARIATION;
        blocked = cls != InputType.TYPE_CLASS_TEXT
            || var == InputType.TYPE_TEXT_VARIATION_PASSWORD
            || var == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
            || var == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD;
        if (prefs == null) prefs = getSharedPreferences("murmur", MODE_PRIVATE);
        bengali = prefs.getBoolean("bn", true);
        ready();
    }

    @Override
    public void onStartInputView(EditorInfo info, boolean restart) {
        super.onStartInputView(info, restart);
        if (root != null) root.requestApplyInsets();
        if (prefs == null) prefs = getSharedPreferences("murmur", MODE_PRIVATE);
        bengali = prefs.getBoolean("bn", true);
        ready();
    }

    @Override
    public void onUpdateSelection(int oldSelStart, int oldSelEnd, int newSelStart, int newSelEnd,
        int candidatesStart, int candidatesEnd) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd);
        selected = newSelStart != newSelEnd;
        if (!raw.isEmpty() && (selected || newSelEnd != candidatesEnd)) finishWord();
        if (!selected && expected.contains(newSelStart)) {
            // Some editors coalesce consecutive selection notifications.
            while (expected.removeFirst() != newSelStart) {}
            return;
        }
        cursor = newSelStart;
        if (busy && (oldSelStart != newSelStart || oldSelEnd != newSelEnd)) {
            cancel();
            if (status != null) {
                status.setTextColor(0xFFFFD0A8);
                status.setText("Cursor moved · dictation canceled");
            }
        }
    }

    private void cancel() {
        session++;
        expected.clear();
        listening = false;
        busy = false;
        active = -1;
        main.removeCallbacks(timerTick);
        if (wave != null) {
            wave.setActive(false);
            wave.setLevel(0f);
        }
        ready();
    }

    @Override
    public void onFinishInputView(boolean finishing) {
        finishWord();
        cancel();
        super.onFinishInputView(finishing);
    }

    @Override
    public void onFinishInput() {
        finishWord();
        cancel();
        super.onFinishInput();
    }

    @Override
    public void onWindowHidden() {
        finishWord();
        cancel();
        super.onWindowHidden();
    }

    @Override
    public void onDestroy() {
        cancel();
        if (prefs != null && prefListener != null) {
            prefs.unregisterOnSharedPreferenceChangeListener(prefListener);
        }
        captureThread.shutdownNow();
        queue.shutdownNow();
        super.onDestroy();
    }

    private void stop() {
        if (!listening) return;
        listening = false;
        main.removeCallbacks(timerTick);
        if (wave != null) wave.setActive(false);
        ready();
    }

    private void start() {
        finishWord();
        if (blocked || busy || !isInputViewShown()) return;
        if (missingPermission()) {
            ready();
            return;
        }
        InputConnection target = getCurrentInputConnection();
        if (target == null) return;
        if (selected) {
            status.setText("Place the cursor without selecting text");
            return;
        }
        sent = false;
        expected.clear();
        int id = ++session;
        boolean bn = bengali;
        busy = true;
        listening = true;
        startedAt = SystemClock.elapsedRealtime();
        ready();
        main.post(timerTick);
        boolean multiline = (getCurrentInputEditorInfo().inputType & InputType.TYPE_TEXT_FLAG_MULTI_LINE) != 0;
        // Capture never waits for decoding. Queue at most four seconds of audio.
        java.util.concurrent.ArrayBlockingQueue<short[]> chunks = new java.util.concurrent.ArrayBlockingQueue<>(20);
        java.util.concurrent.atomic.AtomicBoolean failed = new java.util.concurrent.atomic.AtomicBoolean();
        java.util.concurrent.atomic.AtomicBoolean finished = new java.util.concurrent.atomic.AtomicBoolean();
        captureThread.execute(() -> {
            try {
                capture(chunks, id);
            } catch (RuntimeException error) {
                failed.set(true);
            } finally {
                finished.set(true);
                main.post(() -> { if (id == session) stop(); });
            }
        });
        queue.execute(() -> {
            String result = null;
            try {
                if (id != session) return;
                if (!begin(getAssets(), bn)) throw new IllegalStateException();
                int samples = 0;

                while (id == session && (!finished.get() || !chunks.isEmpty())) {
                    short[] chunk = chunks.poll(60, java.util.concurrent.TimeUnit.MILLISECONDS);
                    if (chunk == null) continue;
                    samples += chunk.length;
                    byte[] bytes = feed(chunk, false);
                    if (bytes == null) throw new IllegalStateException();
                    if (bytes.length > 0) {
                        String delta = new String(bytes, StandardCharsets.UTF_8);
                        main.post(() -> {
                            if (id != session || !busy) return;
                            if (blocked || selected || target != getCurrentInputConnection() || !isInputViewShown()) {
                                cancel();
                                return;
                            }
                            String piece = multiline ? delta : delta.replace('\n',' ').replace('\t',' ');
                            if (cursor >= 0) {
                                cursor += piece.length();
                                expected.addLast(cursor);
                            }
                            if (!target.commitText(piece, 1)) {
                                cancel();
                                status.setText("This field did not accept text");
                            } else {
                                sent = true;
                            }
                        });
                    }
                }
                if (id != session) return;
                if (!failed.get()) {
                    byte[] bytes = feed(new short[0], true);
                    if (bytes != null) result = samples < 1600 ? "" : new String(bytes, StandardCharsets.UTF_8);
                }
            } catch (InterruptedException interrupted) {
                Thread.currentThread().interrupt();
                return;
            } catch (RuntimeException error) {
                result = null;
            } finally {
                resetStream();
            }
            final String text = result == null || multiline ? result : result.replace('\n',' ').replace('\t',' ');
            main.post(() -> {
                if (id != session) return;
                stop();
                busy = false;
                expected.clear();
                listening = false;
                ready();
                if (blocked || target != getCurrentInputConnection() || !isInputViewShown()) return;
                if (text == null) {
                    status.setTextColor(0xFFFFD0A8);
                    status.setText("Check the microphone and try again");
                } else if (text.isEmpty() && !sent) {
                    status.setTextColor(0xFFFFD0A8);
                    status.setText("No words detected. Try again.");
                } else if (!target.commitText(text + (text.endsWith("\n") ? "" : " "), 1)) {
                    status.setTextColor(0xFFFFD0A8);
                    status.setText("This field did not accept text");
                }
            });
        });
    }

    private void capture(java.util.concurrent.ArrayBlockingQueue<short[]> chunks, int id) {
        short[] pcm = new short[3200];
        int min = AudioRecord.getMinBufferSize(16000, AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT);
        if (min <= 0) throw new IllegalStateException();
        AudioRecord recorder = new AudioRecord(MediaRecorder.AudioSource.VOICE_RECOGNITION, 16000,
            AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT, Math.max(min, 8192));
        int count = 0;
        try {
            if (id != session || !listening) return;
            recorder.startRecording();
            int total = 0;
            while (id == session && listening && total < 16000 * 60) {
                int want = Math.min(640, pcm.length - count);
                int n = recorder.read(pcm, count, want);
                if (n <= 0) throw new IllegalStateException();
                Waveform current = wave;
                if (current != null) current.setLevel(level(pcm, count, n));
                count += n;
                total += n;
                if (count == pcm.length) {
                    if (!chunks.offer(pcm)) throw new IllegalStateException();
                    pcm = new short[3200];
                    count = 0;
                }
            }
            if (count != 0 && id == session && !chunks.offer(java.util.Arrays.copyOf(pcm, count)))
                throw new IllegalStateException();
        } finally {
            recorder.release();
        }
    }
}
