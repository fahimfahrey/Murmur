package local.murmur.voice;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/** Setup, home and dictation practice. */
public class Setup extends Activity {
    private static final String BANGLA = "\u09ac\u09be\u0982\u09b2\u09be";

    private SharedPreferences prefs;
    private final SharedPreferences.OnSharedPreferenceChangeListener languageChanged = (store, key) -> {
        if ("bn".equals(key)) {
            drawLanguage();
            refresh();
        }
    };
    private boolean granted;
    private boolean keyboardOn;
    private boolean deniedForGood;

    private final View[] steps = new View[3];
    private final ImageView[] markers = new ImageView[3];
    private final View[] lines = new View[2];
    private final int[] icons = {R.drawable.ic_mic, R.drawable.ic_keyboard, R.drawable.ic_globe};
    private Ui.Pill pickerAction;
    private Ui.Pill micAction;
    private TextView micBody;
    private TextView tryBody;
    private TextView progress;
    private TextView langEn;
    private TextView langBn;
    private EditText test;
    private LinearLayout rail, home;
    private ScrollView scroll;
    private TextView homeStatus;
    private Ui.Pill languageAction, selectKeyboard;
    private boolean practicing;
    private LinearLayout page;
    private View banner;
    private static final String HOME = "setup_finished";

    // Optional home-only footer after the page content. Disabled allocates no view.
    protected View createHomeBanner() { return null; }

    private int dp(float value) {
        return Ui.dp(this, value);
    }

    private static LinearLayout.LayoutParams lp(int width, int height) {
        return new LinearLayout.LayoutParams(width, height);
    }

    private void add(LinearLayout parent, View view, float topDp) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(topDp);
        parent.addView(view, params);
    }

    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        prefs = getSharedPreferences("murmur", MODE_PRIVATE);

        practicing = state != null && state.getBoolean("practicing");
        scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setClipToPadding(true);
        scroll.setBackgroundColor(Ui.color(this, R.color.canvas));
        scroll.setOnApplyWindowInsetsListener((view, insets) -> {
            int top;
            int bottom;
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars());
                top = bars.top;
                bottom = Math.max(bars.bottom, insets.getInsets(WindowInsets.Type.ime()).bottom);
                if (insets.isVisible(WindowInsets.Type.ime()) && test != null && test.hasFocus()) {
                    scroll.post(() -> {
                        android.graphics.Rect box = new android.graphics.Rect();
                        test.getDrawingRect(box);
                        scroll.offsetDescendantRectToMyCoords(test, box);
                        int visible = scroll.getHeight() - scroll.getPaddingBottom();
                        if (box.bottom > scroll.getScrollY() + visible) {
                            scroll.scrollTo(0, box.bottom - visible);
                        }
                    });
                }
            } else {
                top = insets.getSystemWindowInsetTop();
                bottom = insets.getSystemWindowInsetBottom();
            }
            view.setPadding(0, top, 0, bottom + dp(28));
            return insets;
        });

        page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(dp(18), dp(10), dp(18), 0);
        scroll.addView(page, new ScrollView.LayoutParams(
            ScrollView.LayoutParams.MATCH_PARENT, ScrollView.LayoutParams.WRAP_CONTENT));
        setContentView(scroll);

        LinearLayout brand = new LinearLayout(this);
        brand.setGravity(Gravity.CENTER_VERTICAL);
        Waveform mark = new Waveform(this);
        mark.setBarColor(Ui.color(this,R.color.jade));
        brand.addView(mark, new LinearLayout.LayoutParams(0,dp(44), 3));
        TextView name = Ui.text(this,"Murmur",25,Ui.color(this,R.color.ink),Ui.sans(true));
        name.setPadding(dp(12),0,0,0);
        brand.addView(name);
        brand.addView(new View(this), new LinearLayout.LayoutParams(0, 1, 1));
        TextView sizing = Ui.text(this, "Size", 14, Ui.color(this, R.color.jade_deep), Ui.sans(true));
        sizing.setGravity(Gravity.CENTER);
        sizing.setBackground(Ui.ripple(Ui.round(0xFFE1F1EA, 20, this), 0x22000000));
        sizing.setOnClickListener(v -> startActivity(new android.content.Intent(this, SizeEditor.class)));
        brand.addView(sizing, lp(dp(56), dp(44)));
        brand.addView(new View(this), lp(dp(5), 1));
        TextView colors = Ui.text(this, "Theme", 14, Ui.color(this, R.color.jade_deep), Ui.sans(true));
        colors.setGravity(Gravity.CENTER);
        colors.setBackground(Ui.ripple(Ui.round(0xFFE1F1EA, 20, this), 0x22000000));
        colors.setOnClickListener(v -> startActivity(new android.content.Intent(this, ThemeEditor.class)));
        brand.addView(colors, lp(dp(64), dp(44)));
        add(page,brand,12);
        progress=Ui.text(this,"",14,Ui.color(this,R.color.soft),Ui.sans(true));
        progress.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        add(page,progress,28);
        rail=new LinearLayout(this);
        rail.setGravity(Gravity.CENTER_VERTICAL);
        for(int i=0;i<3;i++){
            if(i>0){
                lines[i-1]=new View(this);
                rail.addView(lines[i-1],new LinearLayout.LayoutParams(0,dp(2),1));
            }
            ImageView icon=Ui.icon(this,icons[i],Ui.color(this,R.color.jade),22);
            markers[i]=icon;
            icon.setPadding(dp(11),dp(11),dp(11),dp(11));
            rail.addView(icon,lp(dp(44),dp(44)));
        }
        add(page,rail,12);
        buildSteps(page);
        buildHome(page);
        TextView footer=Ui.text(this,"Works offline  ·  Audio is never saved",13,Ui.color(this,R.color.soft),Ui.sans(false));
        footer.setGravity(Gravity.CENTER);
        add(page,footer,24);
        TextView privacy = Ui.text(this, "Privacy policy", 14, Ui.color(this, R.color.jade_deep), Ui.sans(true));
        privacy.setMinHeight(dp(48));
        privacy.setGravity(Gravity.CENTER);
        privacy.setOnClickListener(v -> {
            try (java.io.InputStream stream = getAssets().open("privacy.txt");
                 java.util.Scanner scanner = new java.util.Scanner(stream, "UTF-8")) {
                new android.app.AlertDialog.Builder(this)
                    .setTitle("Privacy policy")
                    .setMessage(scanner.useDelimiter("\\A").next())
                    .setPositiveButton("Close", null).show();
            } catch (java.io.IOException error) {
                android.widget.Toast.makeText(this, "Contact fahimfahrey@gmail.com", android.widget.Toast.LENGTH_LONG).show();
            }
        });
        add(page, privacy, 2);
        refresh();
    }

    private static final class Card {
        LinearLayout view;
        LinearLayout actions;
    }

    private Card card(int step, int iconRes, String title, String bodyText) {
        Card card = new Card();
        card.view = new LinearLayout(this);
        card.view.setOrientation(LinearLayout.VERTICAL);
        steps[step-1]=card.view;
        TextView heading=Ui.text(this,title,26,Ui.color(this,R.color.ink),Ui.sans(true));
        if(Build.VERSION.SDK_INT>=28)heading.setAccessibilityHeading(true);
        add(card.view,heading,12);
        TextView body = Ui.text(this, bodyText, 13.5f, Ui.color(this, R.color.soft), Ui.sans(false));
        add(card.view, body, 10);

        card.actions = new LinearLayout(this);
        card.actions.setOrientation(LinearLayout.VERTICAL);
        add(card.view, card.actions, 12);
        return card;
    }

    private void action(Card card, View view) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(8);
        card.actions.addView(view, params);
    }

    private void buildSteps(LinearLayout page) {
        Card mic = card(1, R.drawable.ic_mic, "Allow the microphone",
            "Murmur needs the microphone to hear you.");
        micBody = (TextView) mic.view.getChildAt(1);
        micAction = Ui.pill(this, "Allow microphone", R.drawable.ic_mic, true, view -> askMicrophone());
        action(mic, micAction.view);
        add(page, mic.view, 14);

        Card keyboard = card(2, R.drawable.ic_keyboard, "Enable the keyboard",
            "Murmur processes keystrokes, selections and nearby text on this device to type and edit. Text goes into the app you choose. Enable Murmur in keyboard settings, then return here.");
        Ui.Pill keyboardAction = Ui.pill(this, "Open keyboard settings", R.drawable.ic_keyboard, true,
            view -> startActivity(new Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)));
        action(keyboard, keyboardAction.view);
        add(page, keyboard.view, 14);

        Card speak = card(3, R.drawable.ic_globe, "Try dictation",
            "Tap Try below, choose Murmur from the keyboard bar, then tap or hold Speak.");
        tryBody = (TextView) speak.view.getChildAt(1);

        LinearLayout track = new LinearLayout(this);
        track.setOrientation(LinearLayout.HORIZONTAL);
        track.setBackgroundResource(R.drawable.bg_lang_track);
        track.setPadding(dp(4), dp(4), dp(4), dp(4));
        langEn = languageTab("English", false);
        langBn = languageTab(BANGLA, true);
        langBn.setOnClickListener(view -> chooseLanguage(false));
        langEn.setOnClickListener(view -> chooseLanguage(true));
        LinearLayout.LayoutParams half = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        track.addView(langEn, half);
        LinearLayout.LayoutParams half2 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        track.addView(langBn, half2);
        add(speak.view, track, 12);

        pickerAction = Ui.pill(this, "Choose Murmur keyboard", R.drawable.ic_keyboard, true, view -> pickKeyboard());
        action(speak, pickerAction.view);

        TextView label = Ui.text(this, "Try it here", 12, Ui.color(this, R.color.faint), Ui.sans(true));
        add(speak.view, label, 14);

        test = new EditText(this);
        test.setHint("Tap here to start");
        test.setHintTextColor(Ui.color(this, R.color.faint));
        test.setTextColor(Ui.color(this, R.color.ink));
        test.setTextSize(16);
        test.setTypeface(Ui.bengali(this));
        test.setBackgroundResource(R.drawable.bg_field);
        test.setPadding(dp(14), dp(13), dp(14), dp(13));
        test.setMinHeight(dp(96));
        test.setGravity(Gravity.TOP | Gravity.START);
        test.setInputType(InputType.TYPE_CLASS_TEXT
            | InputType.TYPE_TEXT_FLAG_MULTI_LINE
            | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        test.setImeOptions(EditorInfo.IME_FLAG_NO_EXTRACT_UI);
        LinearLayout.LayoutParams testParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        testParams.topMargin = dp(7);
        speak.view.addView(test, testParams);
        add(speak.view, Ui.pill(this, "Go to home", R.drawable.ic_check, false, v -> {
            test.clearFocus();
            InputMethodManager imm = getSystemService(InputMethodManager.class);
            if (imm != null) imm.hideSoftInputFromWindow(test.getWindowToken(), 0);
            prefs.edit().putBoolean(HOME, true).apply();
            practicing = false;
            refresh();
            scroll.scrollTo(0, 0);
        }).view, 14);
        add(page, speak.view, 14);
        test.setSaveEnabled(false);
        test.setOnFocusChangeListener((v,focused) -> { if (focused) drawSteps(); });
        test.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence s,int start,int count,int after){}
            public void onTextChanged(CharSequence s,int start,int before,int count){}
            public void afterTextChanged(android.text.Editable s){ drawSteps(); }
        });
        drawLanguage();
    }

    private void buildHome(LinearLayout page) {
        home = new LinearLayout(this);
        home.setOrientation(LinearLayout.VERTICAL);
        home.setVisibility(View.GONE);
        add(page, home, 16);

        homeStatus = Ui.text(this, "", 16, Ui.color(this, R.color.jade_deep), Ui.sans(true));
        homeStatus.setBackgroundResource(R.drawable.bg_card);
        homeStatus.setPadding(dp(18), dp(16), dp(18), dp(16));
        add(home, homeStatus, 0);
        selectKeyboard = Ui.pill(this, "Choose Murmur keyboard", R.drawable.ic_keyboard, true, v -> {
            InputMethodManager imm = getSystemService(InputMethodManager.class);
            if (imm != null) imm.showInputMethodPicker();
        });
        add(home, selectKeyboard.view, 12);
        add(home, Ui.pill(this, "Practice dictation", R.drawable.ic_mic, true, v -> {
            practicing = true;
            refresh();
            scroll.scrollTo(0, 0);
        }).view, 12);
        languageAction = Ui.pill(this, "", R.drawable.ic_globe, false,
            v -> chooseLanguage(bengali()));
        add(home, languageAction.view, 8);

        add(home, Ui.text(this, "Keyboard tips", 18, Ui.color(this, R.color.ink), Ui.sans(true)), 24);
        add(home, Ui.text(this, "Hold the mic while speaking, then release to finish. "
            + "Swipe sideways to switch between letters and symbols. "
            + "Changing the typing layout leaves your voice language unchanged.",
            14, Ui.color(this, R.color.soft), Ui.sans(false)), 6);
    }

    @Override protected void onSaveInstanceState(Bundle out) {
        out.putBoolean("practicing", practicing);
        super.onSaveInstanceState(out);
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        // The system keyboard picker can close without resuming the activity.
        if (focused && home != null) refresh();
    }

    private TextView languageTab(String label, boolean bangla) {
        TextView tab = new TextView(this);
        tab.setText(label);
        tab.setTextSize(14.5f);
        tab.setTypeface(bangla ? Ui.bengali(this) : Ui.sans(true));
        tab.setGravity(Gravity.CENTER);
        tab.setPadding(dp(8), dp(10), dp(8), dp(10));
        tab.setMinHeight(dp(48));
        tab.setClickable(true);
        tab.setFocusable(true);
        return tab;
    }

    private boolean bengali() {
        return prefs.getBoolean("bn", true);
    }

    private void chooseLanguage(boolean english) {
        prefs.edit().putBoolean("bn", !english).apply();
    }

    private void drawLanguage() {
        boolean bn = bengali();
        styleTab(langEn, !bn);
        styleTab(langBn, bn);
    }

    private void styleTab(TextView tab, boolean on) {
        if (on) {
            tab.setBackground(Ui.round(Ui.color(this, R.color.surface), 11, this));
            tab.setTextColor(Ui.color(this, R.color.ink));
            tab.setElevation(dp(1));
        } else {
            tab.setBackground(null);
            tab.setTextColor(Ui.color(this, R.color.soft));
            tab.setElevation(0);
        }
        tab.setSelected(on);
    }

    @Override
    protected void onResume() {
        super.onResume();
        prefs.registerOnSharedPreferenceChangeListener(languageChanged);
        drawLanguage();
        refresh();
    }

    @Override
    public void onRequestPermissionsResult(int id, String[] names, int[] results) {
        super.onRequestPermissionsResult(id, names, results);
        refresh();
    }

    private void askMicrophone() {
        if (deniedForGood) {
            openAppSettings();
            return;
        }
        prefs.edit().putBoolean("asked_mic", true).apply();
        requestPermissions(new String[] {Manifest.permission.RECORD_AUDIO}, 1);
    }

    private void openAppSettings() {
        Intent intent = new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
            Uri.parse("package:" + getPackageName()));
        startActivity(intent);
    }

    private void pickKeyboard() {
        InputMethodManager imm = getSystemService(InputMethodManager.class);
        if (imm == null) return;
        if (test != null) {
            test.requestFocus();
            imm.showSoftInput(test, InputMethodManager.SHOW_IMPLICIT);
            test.postDelayed(() -> imm.showInputMethodPicker(), 400);
        } else {
            imm.showInputMethodPicker();
        }
    }

    @Override
    protected void onPause() {
        prefs.unregisterOnSharedPreferenceChangeListener(languageChanged);
        super.onPause();
    }

    private void refresh() {
        granted = checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED;
        deniedForGood = !granted
            && prefs.getBoolean("asked_mic", false)
            && !shouldShowRequestPermissionRationale(Manifest.permission.RECORD_AUDIO);

        InputMethodManager imm = getSystemService(InputMethodManager.class);
        keyboardOn = false;
        if (imm != null) {
            for (InputMethodInfo info : imm.getEnabledInputMethodList()) {
                if (getPackageName().equals(info.getPackageName())) {
                    keyboardOn = true;
                    break;
                }
            }
        }

        micBody.setText(deniedForGood ? "Open Permissions, choose Microphone and allow access while using Murmur."
            : "Murmur uses the microphone when you start dictation. Speech is converted to text on this device. Audio is never saved or sent to a server.");
        micAction.primary(this, deniedForGood ? "Open app settings" : "Allow microphone",
            deniedForGood ? R.drawable.ic_open : R.drawable.ic_mic);
        drawSteps();
    }

    private void drawSteps(){
        String selected=Settings.Secure.getString(getContentResolver(),Settings.Secure.DEFAULT_INPUT_METHOD);
        boolean active = selected != null && selected.startsWith(getPackageName()+"/");
        pickerAction.view.setVisibility(active ? View.GONE : View.VISIBLE);
        int step = !granted ? 0 : !keyboardOn ? 1 : 2;
        boolean showHome = step == 2 && !practicing && prefs.getBoolean(HOME, false);
        rail.setVisibility(showHome ? View.GONE : View.VISIBLE);
        if (showHome) {
            for (View card : steps) card.setVisibility(View.GONE);
            progress.setText("Home");
            homeStatus.setText((active ? "Murmur selected" : "Murmur enabled · select to type")
                + "\nMicrophone allowed\nVoice language · " + (bengali() ? "Bangla" : "English"));
            selectKeyboard.view.setVisibility(active ? View.GONE : View.VISIBLE);
            languageAction.label(bengali() ? "Switch voice to English" : "Switch voice to Bangla");
            if (home.getVisibility() != View.VISIBLE) {
                home.setVisibility(View.VISIBLE);
                banner = createHomeBanner();
                if (banner != null) add(page, banner, 32);
            }
            return;
        }
        if (banner != null) {
            page.removeView(banner);
            banner = null;
        }
        home.setVisibility(View.GONE);
        boolean done = step==2 && test.length()>0;
        progress.setText(done ? "Ready to dictate" : "Step "+(step+1)+" of 3");
        String[] labels={"Microphone","Keyboard","Try dictation"};
        for(int i=0;i<3;i++){
            boolean complete = i<step || done;
            steps[i].setVisibility(i==step ? View.VISIBLE : View.GONE);
            markers[i].setImageResource(complete ? R.drawable.ic_check : icons[i]);
            markers[i].setColorFilter(i==step && !done ? 0xffffffff : Ui.color(this,complete ? R.color.jade : R.color.soft));
            markers[i].setBackground(Ui.round(Ui.color(this,complete ? R.color.jade_soft : i==step ? R.color.jade : R.color.line),22,this));
            markers[i].setContentDescription(labels[i]+(complete ? ", complete" : i==step ? ", current" : ", next"));
            if(i<2)lines[i].setBackgroundColor(Ui.color(this,complete ? R.color.jade : R.color.line));
        }
        tryBody.setText(done ? "Keep Murmur selected to dictate in other apps. Use the system keyboard picker to switch back."
            : (active ? "Tap the field, then tap or hold the mic." : "Choose Murmur, then tap or hold the mic.")
                + " Say “command new line” to start a line. Record up to 60 seconds.");
    }
}
