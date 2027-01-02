package local.murmur.voice;

import android.content.Context;
import android.view.MotionEvent;
import android.widget.LinearLayout;

/** Intercept only deliberate horizontal motion. Android cancels the pressed key. */
final class SwipePanel extends LinearLayout {
    interface Switch { void change(int direction); }
    private final Switch listener;
    private final int distance;
    private float x, y;
    private boolean eligible;

    SwipePanel(Context context, Switch listener) {
        super(context);
        this.listener = listener;
        distance = Ui.dp(context, 52);
        setOrientation(VERTICAL);
        setLayoutDirection(LAYOUT_DIRECTION_LTR);
    }

    @Override public boolean onInterceptTouchEvent(MotionEvent e) {
        if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
            x = e.getX();
            y = e.getY();
            eligible = true;
        } else if (e.getActionMasked() == MotionEvent.ACTION_MOVE && deliberate(e)) {
            return true;
        } else if (e.getPointerCount() > 1) eligible = false;
        return false;
    }

    private boolean deliberate(MotionEvent e) {
        float dx = Math.abs(e.getX() - x), dy = Math.abs(e.getY() - y);
        if (dy > distance || e.getEventTime() - e.getDownTime() > 600) eligible = false;
        return eligible && dx > Math.max(distance, getWidth() * .18f) && dx > dy * 2;
    }

    @Override public boolean onTouchEvent(MotionEvent e) {
        if (e.getPointerCount() > 1) eligible = false;
        if (e.getActionMasked() == MotionEvent.ACTION_UP && deliberate(e))
            listener.change(e.getX() < x ? 1 : -1);
        return true;
    }
}
