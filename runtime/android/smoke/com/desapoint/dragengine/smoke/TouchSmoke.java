package com.desapoint.dragengine.smoke;

import android.app.Activity;
import android.app.Instrumentation;
import android.app.UiAutomation;
import android.os.Bundle;
import android.os.SystemClock;
import android.graphics.Bitmap;
import android.view.InputDevice;
import android.view.MotionEvent;
import java.io.File;
import java.io.FileOutputStream;

/** Injects real Android multitouch MotionEvents into the native game. */
public final class TouchSmoke extends Instrumentation {
    private UiAutomation ui;
    private int width, height, left, contentWidth;
    private boolean wide, shiftMode;
    private long down;
    @Override public void onCreate(Bundle b) {
        super.onCreate(b);
        wide = b != null && "true".equals(b.getString("wide"));
        shiftMode = b != null && "true".equals(b.getString("shift"));
        start();
    }
    private void waitMs(long ms) { SystemClock.sleep(ms); }
    private void snap(String name) throws Exception {
        if(shiftMode) name="shift-"+name;
        Bitmap b = ui.takeScreenshot();
        if (b == null) throw new IllegalStateException("No native framebuffer");
        width=b.getWidth(); height=b.getHeight();
        // The camera cutout is outside the native drawable surface.
        // Determine actual rendered viewport rather than assuming the
        // screenshot's full physical width is available to the game.
        left=0;int right=width;
        while(left<width/3 && !paintedColumn(b,left))left++;
        while(right>width*2/3 && !paintedColumn(b,right-1))right--;
        contentWidth=right-left;
        if(contentWidth<width/2)throw new IllegalStateException("No rendered game viewport");

        try(FileOutputStream out=new FileOutputStream(new File(getTargetContext().getFilesDir(),name+".png"))) {
            if (!b.compress(Bitmap.CompressFormat.PNG,100,out)) throw new IllegalStateException("Screenshot write failed");
        }
        b.recycle();
    }
    private boolean paintedColumn(Bitmap b,int x){
        int hits=0;
        for(int y=height/10;y<height;y+=Math.max(1,height/10)){
            int rgb=b.getPixel(x,y);
            if(((rgb>>16)&255)+((rgb>>8)&255)+(rgb&255)>24)hits++;
        }
        return hits>=3;
    }
    private float fitScale() { return Math.min(contentWidth/1920f,height/1080f); }
    private float[] fit(float x,float y) { float s=fitScale(); return new float[]{left+(contentWidth-1920*s)/2+x*s,(height-1080*s)/2+y*s}; }
    private float[] session(float x,float y) { return wide ? new float[]{left+x*contentWidth/1920f,y*height/1080f}:fit(x,y); }
    private float[] race(float x,float y) { float s=Math.min(contentWidth/1920f,height/850f);return new float[]{left+(contentWidth-1920*s)/2+x*s,height-1080*s+y*s}; }
    private void event(int action,float[] ... pts) {
        MotionEvent.PointerProperties[] prop=new MotionEvent.PointerProperties[pts.length];
        MotionEvent.PointerCoords[] coord=new MotionEvent.PointerCoords[pts.length];
        for(int i=0;i<pts.length;i++){
            prop[i]=new MotionEvent.PointerProperties();prop[i].id=i;prop[i].toolType=MotionEvent.TOOL_TYPE_FINGER;
            coord[i]=new MotionEvent.PointerCoords();coord[i].x=pts[i][0];coord[i].y=pts[i][1];coord[i].pressure=1;coord[i].size=0.1f;
        }
        MotionEvent e=MotionEvent.obtain(down,SystemClock.uptimeMillis(),action,pts.length,prop,coord,0,0,1,1,0,0,InputDevice.SOURCE_TOUCHSCREEN,0);
        try { if(!ui.injectInputEvent(e,true)) throw new IllegalStateException("Android rejected touch event "+action); }
        finally {e.recycle();}
    }
    private float[] hud(float x,float y) { float s=Math.min(contentWidth/1920f,height/850f);return new float[]{left+(contentWidth-1920*s)/2+x*s,y*s}; }
    private void tap(float[] p) {
        down=SystemClock.uptimeMillis();event(MotionEvent.ACTION_DOWN,p);waitMs(80);event(MotionEvent.ACTION_UP,p);waitMs(1000);
    }
    @Override public void onStart(){
        Bundle result=new Bundle();
        try{
            ui=getUiAutomation();
            waitMs(2500);snap("05-touch-title");
            if(width<=height)throw new IllegalStateException("Unexpected portrait Activity");
            tap(fit(350,690));snap("06-touch-create");
            if(shiftMode){tap(fit(200,665));snap("06-assist-selected");}
            tap(fit(210,884));waitMs(2000);snap("07-touch-garage");
            tap(session(wide?655:1250,49));waitMs(2500);snap("08-touch-map");
            tap(session(448,572));waitMs(2500);snap("09-touch-race");
            tap(fit(950,660));waitMs(300);snap("10-touch-staged");
            float[] gas=race(175,815),gear=race(1700,880),shortSwipe=race(1700,850),shift=race(1700,792);
            if(shiftMode) {
                // Actual assisted launch progresses by green light while
                // pedal held; the player keeps independent manual gears.
                down=SystemClock.uptimeMillis();event(MotionEvent.ACTION_DOWN,gas);
                waitMs(6500);snap("12-gear1-held");
                event(MotionEvent.ACTION_POINTER_DOWN|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),gas,gear);waitMs(100);
                event(MotionEvent.ACTION_MOVE,gas,shortSwipe);waitMs(100);
                event(MotionEvent.ACTION_MOVE,gas,shift);waitMs(300);
                event(MotionEvent.ACTION_MOVE,gas,race(1700,740));waitMs(950);
                snap("13-gear2-held");
                event(MotionEvent.ACTION_POINTER_UP|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),gas,shift);waitMs(150);
                event(MotionEvent.ACTION_UP,gas);waitMs(500);snap("14-throttle-release");
                tap(hud(62,38));waitMs(1000);
            } else {
            down=SystemClock.uptimeMillis();event(MotionEvent.ACTION_DOWN,gas);waitMs(180);event(MotionEvent.ACTION_UP,gas);waitMs(150);
            down=SystemClock.uptimeMillis();
            event(MotionEvent.ACTION_DOWN,gas);waitMs(100);
            event(MotionEvent.ACTION_POINTER_DOWN|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),gas,gear);waitMs(150);
            event(MotionEvent.ACTION_MOVE,gas,shortSwipe);waitMs(150);
            event(MotionEvent.ACTION_MOVE,gas,shift);waitMs(200);
            // Continue holding and moving after threshold: still only one shift.
            event(MotionEvent.ACTION_MOVE,gas,race(1700,740));waitMs(150);
            event(MotionEvent.ACTION_POINTER_UP|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),gas,shift);
            waitMs(100);event(MotionEvent.ACTION_UP,gas);waitMs(500);
            snap("11-touch-released");
            tap(hud(62,38));waitMs(1000);
            }
            result.putString("stream",shiftMode?"Native Android assisted launch and manual in-race upward swipe delivered.\n":"Native Android simultaneous gas/up swipe delivered.\n");
            finish(Activity.RESULT_OK,result);
        }catch(Throwable e){
            result.putString("stream",android.util.Log.getStackTraceString(e));
            finish(Activity.RESULT_CANCELED,result);
        }
    }
}
