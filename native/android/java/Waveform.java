package local.murmur.voice;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.util.AttributeSet;
import android.view.View;

/** The Murmur mark as bars. Still when idle; moves with the voice while hearing. */
public final class Waveform extends View {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private int bars = 17;
    private boolean active;
    private long started;
    private volatile float level;
    private float shown;

    public Waveform(Context context) {
        this(context, null);
    }

    public Waveform(Context context, AttributeSet attrs) {
        super(context, attrs);
        paint.setStyle(Paint.Style.FILL);
        paint.setColor(0xFFB9F77D);
    }

    public void setBarColor(int color) {
        paint.setColor(color);
        invalidate();
    }

    public void setActive(boolean on) {
        if (active == on) return;
        active = on;
        started = System.nanoTime();
        if (on) postInvalidateOnAnimation(); else invalidate();
    }

    /** Called from the capture thread; stored only. */
    public void setLevel(float value) {
        level = Math.max(0f, Math.min(1f, value));
    }

    @Override
    protected void onSizeChanged(int width, int height, int oldWidth, int oldHeight) {
        float step = Ui.dp(getContext(), 10);
        bars = Math.max(9, Math.min(33, Math.round(width / step)));
        super.onSizeChanged(width, height, oldWidth, oldHeight);
    }

    private float idleBar(int i) {
        float mid = (bars - 1) / 2f;
        float away = Math.abs(i - mid) / Math.max(1f, mid);
        float wave = 0.5f + 0.5f * (float) Math.abs(Math.sin(i * 0.78 + 0.4));
        return Math.max(0.1f, (0.22f + 0.78f * wave) * (1f - 0.55f * away));
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float width = getWidth();
        float height = getHeight();
        if (width <= 0 || height <= 0) return;
        float gap = width / bars;
        float barWidth = Math.max(Ui.dp(getContext(), 2.4f), Math.min(Ui.dp(getContext(), 4f), gap * 0.42f));
        float radius = barWidth / 2f;
        float middle = height / 2f;
        if (active) {
            shown += (level - shown) * 0.22f;
            float time = (System.nanoTime() - started) / 1_000_000_000f;
            for (int i = 0; i < bars; i++) {
                float wave = (float) Math.abs(Math.sin(time * 7.3 + i * 0.92));
                float slow = (float) Math.abs(Math.sin(time * 2.7 + i * 1.63));
                float amount = 0.08f + shown * (0.42f + 0.58f * wave) + 0.16f * slow;
                float barHeight = Math.max(Ui.dp(getContext(), 3), Math.min(height - 2, amount * height));
                float x = i * gap + (gap - barWidth) / 2f;
                canvas.drawRoundRect(x, middle - barHeight / 2f, x + barWidth, middle + barHeight / 2f, radius, radius, paint);
            }
            postInvalidateOnAnimation();
        } else {
            shown = 0f;
            for (int i = 0; i < bars; i++) {
                float barHeight = Math.max(Ui.dp(getContext(), 3), idleBar(i) * height * 0.82f);
                float x = i * gap + (gap - barWidth) / 2f;
                canvas.drawRoundRect(x, middle - barHeight / 2f, x + barWidth, middle + barHeight / 2f, radius, radius, paint);
            }
        }
    }
}
