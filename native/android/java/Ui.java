package local.murmur.voice;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.PorterDuff;
import android.view.Gravity;
import android.view.View;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

/** Small shared pieces: sizes, type, shapes and pill buttons. */
final class Ui {
    private Ui() {}

    static int dp(Context c, float value) {
        return Math.round(value * c.getResources().getDisplayMetrics().density);
    }

    static int color(Context c, int id) {
        return c.getResources().getColor(id, c.getTheme());
    }

    /** Android maps the serif family to Noto Serif Bengali for Bangla text. */
    private static Typeface bangla;
    static synchronized Typeface bengali(Context context) {
        if (bangla == null) bangla = Typeface.createFromAsset(context.getAssets(), "NotoSerifBengali.ttf");
        return bangla;
    }

    static Typeface serif() {
        return Typeface.create("serif", Typeface.NORMAL);
    }

    static Typeface sans(boolean strong) {
        return Typeface.create("sans-serif", strong ? Typeface.BOLD : Typeface.NORMAL);
    }

    static GradientDrawable round(int fill, float radius, Context c) {
        GradientDrawable shape = new GradientDrawable();
        shape.setColor(fill);
        shape.setCornerRadius(dp(c, radius));
        return shape;
    }

    static GradientDrawable roundStroke(int fill, float radius, int line, Context c) {
        GradientDrawable shape = round(fill, radius, c);
        shape.setStroke(Math.max(1, dp(c, 1)), line);
        return shape;
    }

    static GradientDrawable oval(int fill) {
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.OVAL);
        shape.setColor(fill);
        return shape;
    }

    static Drawable ripple(Drawable content, int press) {
        return new RippleDrawable(ColorStateList.valueOf(press), content, null);
    }

    static ImageView icon(Context c, int resource, int tint, int sizeDp) {
        ImageView view = new ImageView(c);
        view.setImageResource(resource);
        view.setColorFilter(tint, PorterDuff.Mode.SRC_IN);
        view.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
        LinearLayout.LayoutParams size = new LinearLayout.LayoutParams(dp(c, sizeDp), dp(c, sizeDp));
        view.setLayoutParams(size);
        return view;
    }

    static TextView text(Context c, CharSequence value, float sp, int color, Typeface face) {
        TextView view = new TextView(c);
        view.setText(value);
        view.setTextSize(sp);
        view.setTextColor(color);
        view.setTypeface(face);
        view.setLineSpacing(0, 1.15f);
        return view;
    }

    /** A rounded button with an icon and a label. */
    static final class Pill {
        final LinearLayout view;
        final ImageView icon;
        final TextView label;

        private Pill(LinearLayout view, ImageView icon, TextView label) {
            this.view = view;
            this.icon = icon;
            this.label = label;
        }

        void look(int fill, int ink, boolean stroke, int line, int press, Context c) {
            GradientDrawable shape = stroke
                ? roundStroke(fill, 15, line, c)
                : round(fill, 15, c);
            view.setBackground(ripple(shape, press));
            label.setTextColor(ink);
            icon.setColorFilter(ink, PorterDuff.Mode.SRC_IN);
        }

        void label(CharSequence value) {
            label.setText(value);
        }

        void icon(int resource) {
            icon.setImageResource(resource);
        }

        void on(boolean enabled) {
            view.setEnabled(enabled);
            view.setAlpha(enabled ? 1f : 0.55f);
        }

        void primary(Context c, CharSequence text, int iconRes) {
            label(text);
            icon(iconRes);
            look(color(c, R.color.jade), 0xFFFFFFFF, false, 0, 0x33FFFFFF, c);
            on(true);
        }

        void secondary(Context c, CharSequence text, int iconRes) {
            label(text);
            icon(iconRes);
            look(color(c, R.color.surface), color(c, R.color.ink), true,
                color(c, R.color.line), 0x1F0A352F, c);
            on(true);
        }
    }

    static Pill pill(Context c, CharSequence text, int iconRes, boolean primary, View.OnClickListener click) {
        LinearLayout row = new LinearLayout(c);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER);
        row.setMinimumHeight(dp(c, 50));
        row.setPadding(dp(c, 18), dp(c, 10), dp(c, 18), dp(c, 10));
        row.setClickable(true);
        row.setFocusable(true);
        row.setOnClickListener(click);

        ImageView icon = new ImageView(c);
        icon.setImageResource(iconRes);
        icon.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
        int size = dp(c, 18);
        LinearLayout.LayoutParams iconParams = new LinearLayout.LayoutParams(size, size);
        iconParams.setMarginEnd(dp(c, 8));
        row.addView(icon, iconParams);

        TextView label = new TextView(c);
        label.setText(text);
        label.setTextSize(15);
        label.setTypeface(sans(true));
        label.setGravity(Gravity.CENTER);
        row.addView(label);

        Pill pill = new Pill(row, icon, label);
        if (primary) {
            pill.look(color(c, R.color.jade), 0xFFFFFFFF, false, 0, 0x33FFFFFF, c);
        } else {
            pill.look(color(c, R.color.surface), color(c, R.color.ink), true,
                color(c, R.color.line), 0x1F0A352F, c);
        }
        return pill;
    }

    static void done(Pill pill, Context c, String text) {
        pill.label(text);
        pill.icon(R.drawable.ic_check);
        pill.look(color(c, R.color.ok_bg), color(c, R.color.ok), false, 0, 0, c);
        pill.view.setEnabled(false);
        pill.view.setAlpha(1f);
    }
}
