package local.murmur.voice;

import android.app.Activity;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.view.*;
import android.widget.*;
import static local.murmur.voice.Palette.*;

public final class SizeEditor extends Activity {
    static final String PREF_SIZE = "keySizes";
    static final int HEIGHT=0, WIDTH=1, MIC_W=2, MIC_H=3, ICON=4, BAR=5, FONT=6, GAP=7;
    private static final String[] LABEL = {"Row height", "Keyboard width", "Mic width", "Mic height",
        "Mic symbol", "Wave height", "Letter size", "Key spacing"};
    private static final int[] MIN = {34, 76, 44, 44, 16, 14, 13, 0};
    private static final int[] MAX = {64, 100, 96, 84, 36, 54, 24, 4};
    private static final int[] DEFAULT = {48, 100, 50, 50, 24, 32, 17, 2};

    static int[] readSizes(SharedPreferences prefs) {
        int[] values = DEFAULT.clone();
        String[] parts = prefs.getString(PREF_SIZE, "").split(",");
        if (parts.length == values.length) {
            try {
                for (int i=0; i<values.length; i++)
                    values[i] = Math.max(MIN[i], Math.min(MAX[i], Integer.parseInt(parts[i])));
            } catch (NumberFormatException bad) { return DEFAULT.clone(); }
        }
        return values;
    }

    private int[] values;
    private final SeekBar[] sliders = new SeekBar[LABEL.length];
    private final TextView[] captions = new TextView[LABEL.length];
    private LinearLayout sample, letters;
    private ImageView microphone;
    private Waveform waveform;
    private int dp(int n) { return Ui.dp(this, n); }

    private TextView button(LinearLayout bar, String label, Runnable action) {
        TextView item = Ui.text(this, label, 15, 0xFF12352E, Ui.sans(true));
        item.setGravity(Gravity.CENTER);
        item.setOnClickListener(v -> action.run());
        bar.addView(item, new LinearLayout.LayoutParams(0,dp(46),1));
        return item;
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        SharedPreferences prefs = getSharedPreferences("murmur", MODE_PRIVATE);
        values = state == null ? readSizes(prefs) : state.getIntArray("values");
        int[] palette = Palette.read(prefs);
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setGravity(Gravity.CENTER_HORIZONTAL);
        page.setBackgroundColor(0xFFF3F7F4);
        page.setOnApplyWindowInsetsListener((v,i) -> {
            v.setPadding(i.getSystemWindowInsetLeft()+dp(12), i.getSystemWindowInsetTop()+dp(6),
                i.getSystemWindowInsetRight()+dp(12), i.getSystemWindowInsetBottom());
            return i;
        });
        setContentView(page);
        LinearLayout actions = new LinearLayout(this);
        page.addView(actions,-1,-2);
        button(actions,"Cancel",this::finish);
        button(actions,"Reset",() -> {
            values = DEFAULT.clone();
            for (int i=0; i<values.length; i++) sliders[i].setProgress(values[i]);
            render();
        });
        TextView apply = button(actions,"Apply",() -> {
            String[] parts = new String[values.length];
            for (int i=0; i<values.length; i++) parts[i] = String.valueOf(values[i]);
            prefs.edit().putString(PREF_SIZE,String.join(",",parts)).apply();
            finish();
        });
        apply.setBackground(Ui.round(0xFF126252,24,this));
        apply.setTextColor(0xFFFFFFFF);
        sample = new LinearLayout(this);
        sample.setOrientation(LinearLayout.VERTICAL);
        sample.setBackground(Ui.round(palette[PANEL],18,this));
        page.addView(sample,-1,-2);
        FrameLayout voice = new FrameLayout(this);
        sample.addView(voice,-1,-2);
        waveform = new Waveform(this);
        waveform.setBarColor(palette[WAVE]);
        voice.addView(waveform,new FrameLayout.LayoutParams(-1,dp(30),Gravity.CENTER));
        microphone = Ui.icon(this,R.drawable.ic_mic,palette[MIC],50);
        microphone.setScaleType(ImageView.ScaleType.FIT_CENTER);
        microphone.setBackground(Ui.oval(palette[DISC]));
        voice.addView(microphone, new FrameLayout.LayoutParams(dp(50),dp(50),Gravity.CENTER));
        letters = new LinearLayout(this);
        sample.addView(letters,-1,-2);
        for (char c : "qwertyuiop".toCharArray()) {
            TextView key = Ui.text(this,String.valueOf(c),17,palette[LETTER],Ui.sans(true));
            key.setGravity(Gravity.CENTER);
            key.setBackground(Ui.round(palette[KEY],9,this));
            letters.addView(key,new LinearLayout.LayoutParams(0,-1,1));
        }
        ScrollView scroll = new ScrollView(this);
        page.addView(scroll,-1,-1);
        LinearLayout settings = new LinearLayout(this);
        settings.setOrientation(LinearLayout.VERTICAL);
        settings.setPadding(dp(6),dp(12),dp(6),dp(20));
        scroll.addView(settings);
        settings.addView(Ui.text(this,"Keyboard size",20,0xFF12352E,Ui.sans(true)));
        settings.addView(Ui.text(this,"Sizes adapt to fit smaller screens and landscape.",13,0xFF506A62,Ui.sans(false)));
        for (int i=0; i<values.length; i++) {
            final int index = i;
            TextView title = captions[i] = Ui.text(this,"",14,0xFF12352E,Ui.sans(true));
            title.setPadding(0,dp(10),0,0);
            settings.addView(title);
            SeekBar slider = sliders[i] = new SeekBar(this);
            slider.setContentDescription(LABEL[i]);
            slider.setMin(MIN[i]);
            slider.setMax(MAX[i]);
            slider.setProgress(values[i]);
            slider.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
                public void onStartTrackingTouch(SeekBar s) {}
                public void onStopTrackingTouch(SeekBar s) {}
                public void onProgressChanged(SeekBar s,int value,boolean user) {
                    if (user) { values[index] = value; render(); }
                }
            });
            settings.addView(slider,-1,dp(44));
        }
        render();
    }

    private void render() {
        int width = getResources().getConfiguration().screenWidthDp;
        sample.getLayoutParams().width = dp((width-24)*values[WIDTH]/100);
        sample.setPadding(dp(5),dp(6),dp(5),dp(8));
        waveform.surroundMic(dp(values[MIC_W]));
        waveform.getLayoutParams().height = dp(values[BAR]);
        microphone.getLayoutParams().width = dp(values[MIC_W]);
        microphone.getLayoutParams().height = dp(values[MIC_H]);
        int x = dp((values[MIC_W]-values[ICON])/2), y = dp((values[MIC_H]-values[ICON])/2);
        microphone.setPadding(x,y,x,y);
        letters.getLayoutParams().height = dp(values[HEIGHT]);
        for (int i=0;i<letters.getChildCount();i++) {
            TextView key = (TextView) letters.getChildAt(i);
            key.setTextSize(values[FONT]);
            LinearLayout.LayoutParams lp = (LinearLayout.LayoutParams) key.getLayoutParams();
            lp.leftMargin = lp.rightMargin = dp(values[GAP]);
        }
        sample.requestLayout();
        for (int i=0;i<values.length;i++)
            captions[i].setText(LABEL[i]+"   "+values[i]+(i==WIDTH ? "%" : i==FONT ? " sp" : " dp"));
    }

    @Override protected void onSaveInstanceState(Bundle state) {
        state.putIntArray("values",values);
        super.onSaveInstanceState(state);
    }
}
