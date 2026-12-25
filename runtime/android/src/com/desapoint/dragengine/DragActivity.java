package com.desapoint.dragengine;

import android.app.NativeActivity;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.os.Build;

/** NativeActivity host only. All interface and gameplay rendering is Rust. */
public final class DragActivity extends NativeActivity {
    static { System.loadLibrary("drag_runtime"); }
    private static native void nativeFocus(boolean active);
    private boolean resumed, focused;
    private void reportFocus() { nativeFocus(resumed && focused); }
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams params = getWindow().getAttributes();
            params.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_NEVER;
            getWindow().setAttributes(params);
        }
        immersive();
    }
    private void immersive() {
        // Do not draw into physical cutouts. Transient bars remain system-managed.
        // Modern Android needs an explicit insets-controller request after focus.
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(WindowInsets.Type.systemBars());
                return;
            }
        }
        getWindow().getDecorView().setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION |
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
    }
    @Override public void onBackPressed() { moveTaskToBack(true); }
    @Override public void onResume() { super.onResume(); resumed = true; immersive(); reportFocus(); }
    @Override public void onPause() { resumed = false; reportFocus(); super.onPause(); }
    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus); focused = focus;
        if (focus) immersive();
        reportFocus();
    }
}
