package local.murmur.voice;

import android.content.pm.ApplicationInfo;
import android.util.Log;
import android.view.Gravity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;
import net.kidoz.ads.banner.KidozBannerAdCallback;
import net.kidoz.ads.banner.KidozBannerView;
import net.kidoz.sdk.Kidoz;
import net.kidoz.sdk.KidozError;
import net.kidoz.sdk.KidozInitializationListener;

/** Only compiled by kidoz-test/build.sh. Never part of the normal source set. */
public final class SampleSetup extends Setup {
    private static final String TAG = "MurmurSample";
    private LinearLayout slot;
    private KidozBannerView banner;
    private boolean resumed, initializing, failed, attempted;

    @Override protected View createHomeBanner() {
        if ((getApplicationInfo().flags & ApplicationInfo.FLAG_TEST_ONLY) == 0
                || !"com.fahimfahrey.murmur.kidoztest".equals(getPackageName())
                || !getIntent().getBooleanExtra("sample_banner", false)) return null;

        LinearLayout host = new LinearLayout(this);
        host.setGravity(Gravity.CENTER_HORIZONTAL);
        host.setOrientation(LinearLayout.VERTICAL);
        host.addOnAttachStateChangeListener(new View.OnAttachStateChangeListener() {
            public void onViewAttachedToWindow(View view) {
                slot = host;
                host.post(SampleSetup.this::trySample);
            }
            public void onViewDetachedFromWindow(View view) {
                if (slot == host) {
                    clearBanner();
                    slot = null;
                }
            }
        });
        return host;
    }

    @Override protected void onResume() {
        super.onResume();
        resumed = true;
        if (slot != null) slot.post(this::trySample);
    }

    @Override protected void onPause() {
        resumed = false;
        clearBanner();
        super.onPause();
    }

    private boolean visible() {
        return resumed && !isFinishing() && !isDestroyed() && slot != null && slot.isShown();
    }

    private void clearBanner() {
        KidozBannerView old = banner;
        banner = null;
        if (old != null) {
            old.close();
            Log.i(TAG, "Closed");
        }
        if (slot != null) slot.removeAllViews();
    }

    private void trySample() {
        if (!visible() || failed || initializing || banner != null) return;
        if (!Kidoz.isInitialized()) {
            if (attempted) return;
            attempted = initializing = true;
            Log.i(TAG, "Initializing sample");
            // Public constants from Kidoz-SDK/kidoz-mobile-sdk Direct/Android/sample-app.
            Kidoz.initialize(this, "14428", "6yAsKUngaG5yC4X5HsRoatKTso40NMoZ",
                new KidozInitializationListener() {
                    public void onInitSuccess() {
                        runOnUiThread(() -> {
                            initializing = false;
                            trySample();
                        });
                    }
                    public void onInitError(KidozError error) {
                        runOnUiThread(() -> {
                            failed = true;
                            initializing = false;
                            Log.i(TAG, "Sample initialization unavailable");
                        });
                    }
                });
            return;
        }
        // Use only the in-layout API. Never set a floating window position.
        KidozBannerView ad = new KidozBannerView(this);
        banner = ad;
        ad.setAutoShow(false);
        ad.setLayoutWithoutShowing();
        TextView label = Ui.text(this, "Advertisement · test", 12, Ui.color(this, R.color.soft), Ui.sans(true));
        label.setVisibility(View.GONE);
        slot.addView(label);
        slot.addView(ad, -2, -2);
        ad.setBannerCallback(new KidozBannerAdCallback() {
            public void onAdLoaded() {
                runOnUiThread(() -> {
                    if (banner == ad && visible()) ad.show();
                });
            }
            public void onAdShown() {
                runOnUiThread(() -> {
                    if (banner == ad && visible()) label.setVisibility(View.VISIBLE);
                });
            }
            public void onAdClosed() { discard(); }
            public void onAdFailedToLoad(KidozError error) { discard(); }
            public void onAdFailedToShow(KidozError error) { discard(); }
            public void onAdImpression() {}
            private void discard() {
                runOnUiThread(() -> {
                    if (banner == ad) clearBanner();
                });
            }
        });
        Log.i(TAG, "Loading sample");
        ad.load();
    }
}
