package local.murmur.voice;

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

    private static final int INK = 0xFFDDF8E8;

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
        // The setup screen can change the language while this keyboard is open.
        prefListener = (shared, key) -> {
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
        panel.setBackgroundResource(R.drawable.bg_panel);
        final int side = dp(14);
        final int topPad = dp(8);
        final int baseBottom = dp(10);
        panel.setPadding(side, topPad, side, baseBottom);
        panel.setOnApplyWindowInsetsListener((view, insets) -> {
            int bottom;
            if (Build.VERSION.SDK_INT >= 30) {
                bottom = insets.getInsets(WindowInsets.Type.systemBars()).bottom;
            } else {
                bottom = insets.getSystemWindowInsetBottom();
            }
            view.setPadding(side, topPad, side, Math.max(baseBottom, bottom + dp(6)));
            return insets;
        });
        root = panel;

        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        status = Ui.text(this, "", 13.5f, INK, Ui.sans(true));
        status.setSingleLine(true);
        status.setEllipsize(android.text.TextUtils.TruncateAt.START);
        header.addView(status, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        timer = Ui.text(this, "0:00", 13, 0xFFFFD9B8, Ui.sans(true));
        timer.setVisibility(View.GONE);
        LinearLayout.LayoutParams timerParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        timerParams.setMarginStart(dp(8));
        header.addView(timer, timerParams);

        openApp = Ui.text(this, "Open Murmur", 12.5f, 0xFF173029, Ui.sans(true));
        openApp.setGravity(Gravity.CENTER);
        openApp.setPadding(dp(11), dp(6), dp(11), dp(6));
        openApp.setBackground(Ui.ripple(Ui.round(0xFFFFB67C, 12, this), 0x33FFFFFF));
        openApp.setClickable(true);
        openApp.setFocusable(true);
        openApp.setVisibility(View.GONE);
        openApp.setOnClickListener(view -> openSetup());
        LinearLayout.LayoutParams openParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        openParams.setMarginStart(dp(8));
        header.addView(openApp, openParams);
        panel.addView(header);

        Waveform waveform = new Waveform(this);
        waveform.setBarColor(0xFFB9F77D);
        LinearLayout.LayoutParams waveParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, dp(34));
        waveParams.topMargin = dp(1);
        panel.addView(waveform, waveParams);
        wave = waveform;

        LinearLayout controls = new LinearLayout(this);
        controls.setOrientation(LinearLayout.HORIZONTAL);
        controls.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout.LayoutParams controlsParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        controlsParams.topMargin = dp(3);
        panel.addView(controls, controlsParams);

        TextView back = key("\u232b", "Delete one character", false, this::backspace);
        controls.addView(back, keyParams(1f, 46));

        mic = new ImageView(this);
        mic.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
        mic.setPadding(dp(17), dp(17), dp(17), dp(17));
        mic.setClickable(true);
        mic.setFocusable(true);
        mic.setElevation(dp(3));
        mic.setOnClickListener(view -> {
            if (listening) stop();
            else if (!busy) start();
        });
        mic.setOnTouchListener((view, event) -> touchMic(view, event));
        LinearLayout.LayoutParams micParams = new LinearLayout.LayoutParams(dp(58), dp(58));
        micParams.setMarginStart(dp(8));
        micParams.setMarginEnd(dp(8));
        controls.addView(mic, micParams);

        TextView space = key("Space", "Insert a space", false, () -> insertText(" "));
        controls.addView(space, keyParams(1.6f, 46));

        LinearLayout edits = new LinearLayout(this);
        edits.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams editsParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        editsParams.topMargin = dp(4);
        panel.addView(edits, editsParams);
        TextView word = key("Delete word", "Delete one word", false, this::deleteWord);
        edits.addView(word, keyParams(1f, 36));
        TextView sentence = key("Delete sentence", "Delete one sentence", false, this::deleteSentence);
        edits.addView(sentence, keyParams(1f, 36));

        String[] symbolsA = {".", ",", "\u0964", "?", "!", ":", ";", "-", "(", ")"};
        String[] symbolsB = {"{", "}", "|", "\"", "'", "@", "#", "/", "*", "="};
        String[] digits = {"0", "1", "2", "3", "4", "5", "6", "7", "8", "9"};
        addKeyRow(panel, symbolsA, 4);
        addKeyRow(panel, symbolsB, 4);
        addKeyRow(panel, digits, 4);

        ready();
        return panel;
    }

    private TextView key(String label, String description, boolean banglaFace, Runnable action) {
        TextView key = new TextView(this);
        key.setText(label);
        key.setTextSize(16);
        key.setTextColor(Ui.color(this, R.color.key_ink));
        key.setTypeface(banglaFace ? Ui.bengali(this) : Ui.sans(true));
        key.setGravity(Gravity.CENTER);
        key.setSingleLine(true);
        key.setMinHeight(0);
        key.setPadding(dp(4), dp(4), dp(4), dp(4));
        key.setBackground(Ui.ripple(Ui.round(Ui.color(this, R.color.key_bg), 11, this), 0x33FFFFFF));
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

    private LinearLayout.LayoutParams keyParams(float weight, int heightDp) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(0, dp(heightDp), weight);
        params.setMarginStart(dp(2));
        params.setMarginEnd(dp(2));
        return params;
    }

    private void addKeyRow(LinearLayout panel, String[] labels, int topDp) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams rowParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        rowParams.topMargin = dp(topDp);
        panel.addView(row, rowParams);
        for (String label : labels) {
            boolean bangla = "\u0964".equals(label);
            TextView key = key(label, "Insert " + label, bangla, () -> insertText(label));
            row.addView(key, keyParams(1f, 36));
        }
    }

    private boolean canEdit() {
        return !blocked && !busy && getCurrentInputConnection() != null;
    }

    private void insertText(String value) {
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
            mic.setBackground(Ui.oval(0xFFB9F77D));
            mic.setImageResource(R.drawable.ic_mic);
            mic.setColorFilter(0xFF0A352F, PorterDuff.Mode.SRC_IN);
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
        boolean keysOn = usable && !busy;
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
        status.setTextColor(INK);
        if (blocked) status.setText("Not available in this field");
        else if (missing) status.setText("Microphone is off");
        else if (listening) status.setText("Listening · tap to stop");
        else if (busy) status.setText("Transcribing…");
        else status.setText("Ready · tap or hold Speak");
    }

    @Override
    public void onStartInput(EditorInfo info, boolean restart) {
        super.onStartInput(info, restart);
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
        if (prefs == null) prefs = getSharedPreferences("murmur", MODE_PRIVATE);
        bengali = prefs.getBoolean("bn", true);
        ready();
    }

    @Override
    public void onUpdateSelection(int oldSelStart, int oldSelEnd, int newSelStart, int newSelEnd,
        int candidatesStart, int candidatesEnd) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd);
        selected = newSelStart != newSelEnd;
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
        cancel();
        super.onFinishInputView(finishing);
    }

    @Override
    public void onFinishInput() {
        cancel();
        super.onFinishInput();
    }

    @Override
    public void onWindowHidden() {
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
