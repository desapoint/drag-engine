package com.desapoint.dragengine;

import android.app.NativeActivity;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.os.Build;
import android.util.Log;

/** NativeActivity host only. All interface and gameplay rendering is Rust. */
public final class DragActivity extends NativeActivity {
    static { System.loadLibrary("drag_runtime"); }
    private static native void nativeFocus(boolean active);
    private static native void nativeCutout(int left,int top,int right,int bottom);
    private void sendCutout(int left,int top,int right,int bottom) {
        nativeCutout(left,top,right,bottom);
        // Actual OS insets consumed by Rust. This diagnostic lets the native
        // emulator test use the same geometry without guessing from pixels.
        Log.i("DragActivity","DragCutoutInsets="+left+","+top+","+right+","+bottom);
    }
    private void reportCutout(WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 28 && insets != null) {
            android.view.DisplayCutout cutout=insets.getDisplayCutout();
            if (cutout!=null) {
                sendCutout(cutout.getSafeInsetLeft(),cutout.getSafeInsetTop(),
                    cutout.getSafeInsetRight(),cutout.getSafeInsetBottom());return;
            }
        }
        sendCutout(0,0,0,0);
    }
    private boolean resumed, focused;
    // API 30 objects are only linked in the guarded modern path.
    private Object barsController, barsListener;
    private int controlledBars;
    private void reportFocus() { nativeFocus(resumed && focused); }
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams params = getWindow().getAttributes();
            params.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(params);
        }
        if (Build.VERSION.SDK_INT >= 30) getWindow().setDecorFitsSystemWindows(false);
        if (Build.VERSION.SDK_INT >= 28) {
            final View decor=getWindow().getDecorView();
            // Native APK packaging uses javac with Android's explicit boot
            // classpath, not D8 lambda desugaring. Keep callbacks Java 7-compatible.
            decor.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
                @Override public WindowInsets onApplyWindowInsets(View v,WindowInsets insets) {
                    reportCutout(insets);return v.onApplyWindowInsets(insets);
                }
            });
            decor.requestApplyInsets();
            decor.post(new Runnable() {
                @Override public void run() {reportCutout(decor.getRootWindowInsets());}
            });
        }
        immersive();
    }
    private void immersive() {
        // Background can draw through cutout; Rust applies cutout-safe control geometry.
        // Modern Android needs an explicit insets-controller request after focus.
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                bindControllableBars(controller);
                applyImmersive(controller,WindowInsets.Type.systemBars());
                return;
            }
        }
        getWindow().getDecorView().setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN |
            View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION |
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
    }
    private void applyImmersive(WindowInsetsController controller,int types) {
        controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        controller.hide(types);
    }
    private void bindControllableBars(WindowInsetsController controller) {
        if (barsController==controller) return;
        unbindControllableBars();
        WindowInsetsController.OnControllableInsetsChangedListener listener=new WindowInsetsController.OnControllableInsetsChangedListener() {
            @Override public void onControllableInsetsChanged(WindowInsetsController current,int types) {
                int bars=types&WindowInsets.Type.systemBars();
                int gained=bars&~controlledBars;
                controlledBars=bars;
                WindowInsets insets=getWindow().getDecorView().getRootWindowInsets();
                boolean visible=insets!=null&&(insets.isVisible(WindowInsets.Type.statusBars())||insets.isVisible(WindowInsets.Type.navigationBars()));
                Log.d("DragActivity","Insets control types="+types+" gained="+gained+" resumed="+resumed+" focused="+focused+" visible="+visible);
                // Reassert only on system-bar control changes while foregrounded,
                // not on visibility changes from the user's transient edge swipe.
                if (resumed&&focused&&gained!=0) applyImmersive(current,gained);
            }
        };
        barsController=controller;barsListener=listener;
        controller.addOnControllableInsetsChangedListener(listener);
    }
    private void unbindControllableBars() {
        if (Build.VERSION.SDK_INT>=30&&barsController!=null&&barsListener!=null) {
            ((WindowInsetsController) barsController).removeOnControllableInsetsChangedListener((WindowInsetsController.OnControllableInsetsChangedListener) barsListener);
        }
        barsController=null;barsListener=null;controlledBars=0;
    }
    @Override public void onDestroy() { unbindControllableBars(); super.onDestroy(); }
    @Override public void onBackPressed() { moveTaskToBack(true); }
    @Override public void onResume() { super.onResume(); resumed = true; immersive(); reportFocus(); }
    @Override public void onPause() { resumed = false; reportFocus(); super.onPause(); }
    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus); focused = focus;
        if (focus) {
            immersive();
            // The decor/insets controller may settle just after a focus event.
            // One foreground-checked reapply, never a periodic hide loop.
            if (Build.VERSION.SDK_INT>=30) getWindow().getDecorView().post(new Runnable() {
                @Override public void run(){if(resumed&&focused) immersive();}
            });
        }
        reportFocus();
    }
}
