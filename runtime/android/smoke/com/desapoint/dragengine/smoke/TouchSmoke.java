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
    private int width, height, left, top, rightInset, bottomInset, contentWidth, contentHeight;
    private boolean wide, shiftMode;
    private long down;
    @Override public void onCreate(Bundle b) {
        super.onCreate(b);
        wide = b != null && "true".equals(b.getString("wide"));
        shiftMode = b != null && "true".equals(b.getString("shift"));
        if(b!=null){
            left=Integer.parseInt(b.getString("safe_left","0"));
            top=Integer.parseInt(b.getString("safe_top","0"));
            rightInset=Integer.parseInt(b.getString("safe_right","0"));
            bottomInset=Integer.parseInt(b.getString("safe_bottom","0"));
        }
        start();
    }
    private void waitMs(long ms) { SystemClock.sleep(ms); }
    private void snap(String name) throws Exception {
        if(shiftMode) name="shift-"+name;
        Bitmap b = ui.takeScreenshot();
        if (b == null) throw new IllegalStateException("No native framebuffer");
        try {
            try(FileOutputStream out=new FileOutputStream(new File(getTargetContext().getFilesDir(),name+".png"))) {
                if (!b.compress(Bitmap.CompressFormat.PNG,100,out)) throw new IllegalStateException("Screenshot write failed");
            }
            // Keep the actual failure frame for the hosted artifact.
            measureViewport(b);
        } finally { b.recycle(); }
    }
    private void measureViewport(Bitmap b){
        width=b.getWidth(); height=b.getHeight();
        // The drawable covers the physical framebuffer. Cutout insets were
        // reported by the actual game Activity through nativeCutout, not
        // inferred from black columns (there must no longer be such pillars).
        contentWidth=width-left-rightInset;contentHeight=height-top-bottomInset;
        if(contentWidth<width/2||contentHeight<height/2)throw new IllegalStateException("Invalid actual cutout geometry");
        wide=contentWidth/(float)contentHeight>=1.90f;
        // Sample multiple rows at both physical edges; a genuine notch can
        // obscure a few rows, not a full-height dead strip.
        if(!paintedColumn(b,2)||!paintedColumn(b,width-3))
            throw new IllegalStateException("Unpainted full-height physical edge");
    }
    private boolean paintedColumn(Bitmap b,int x){
        int hits=0;
        for(int i=1;i<10;i++){
            int y=Math.round(height*i/10f);
            int rgb=b.getPixel(x,y);
            if(Math.max((rgb>>16)&255,Math.max((rgb>>8)&255,rgb&255))>=7)hits++;
        }
        return hits>=3;
    }
    private float fitScale() { return Math.min(contentWidth/1920f,contentHeight/1080f); }
    private float[] fit(float x,float y) { float s=fitScale(); return new float[]{left+(contentWidth-1920*s)/2+x*s,top+(contentHeight-1080*s)/2+y*s}; }
    private float[] session(float x,float y) {
        float s=fitScale(),xs=wide?Math.min(contentWidth/1920f,s*1.5f):s;
        return new float[]{left+(contentWidth-1920*xs)/2+x*xs,top+(contentHeight-1080*s)/2+y*s};
    }
    private float controlScale(){return Math.min(contentWidth/1920f,contentHeight/850f);}
    private float[] race(float x,float y) { float s=controlScale();return new float[]{left+(contentWidth-1920*s)/2+x*s,height-bottomInset-1080*s+y*s}; }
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
    private float[] hud(float x,float y) { float s=controlScale();return new float[]{left+(contentWidth-1920*s)/2+x*s,top+y*s}; }
    private boolean[] gearMask(){
        Bitmap b=ui.takeScreenshot();
        if(b==null)throw new IllegalStateException("Missing framebuffer while waiting gear");
        try{
            measureViewport(b);
            // Sample the green gear glyph in fixed dashboard design units;
            // compare masks, not wall-clock delay or guessed FPS.
            // Dashboard is in the uniform full-frame world projection;
            // only actual touch controls and HUD are cutout-safe.
            float sn=Math.max(width/1920f,height/1080f);
            float cx=width/2f,cy=height-1080*sn+956*sn;
            boolean[] mask=new boolean[56*60];int k=0;
            for(int dy=-30;dy<30;dy++)for(int dx=-28;dx<28;dx++){
                int rgb=b.getPixel(Math.round(cx+dx*sn),Math.round(cy+dy*sn));
                int r=(rgb>>16)&255,g=(rgb>>8)&255,bl=rgb&255;
                mask[k++]=r>128&&g>155&&bl>80&&g>=r&&r>bl+20&&g>bl+30;
            }
            return mask;
        }finally{b.recycle();}
    }
    private int diff(boolean[] a,boolean[] b){int n=0;for(int i=0;i<a.length;i++)if(a[i]!=b[i])n++;return n;}
    private int count(boolean[] a){int n=0;for(boolean v:a)if(v)n++;return n;}
    private boolean[] waitGearChange(boolean[] original,long timeout,String description){
        long deadline=SystemClock.uptimeMillis()+timeout;
        boolean[] previous=null;
        while(SystemClock.uptimeMillis()<deadline){
            waitMs(500);boolean[] now=gearMask();
            if(count(now)>100&&diff(original,now)>120){
                if(previous!=null&&diff(previous,now)<50)return now;
                previous=now;
            }else previous=null;
        }
        throw new IllegalStateException("Timed out waiting for rendered "+description);
    }
    // A successful UiAutomation injection does not prove Android delivered the
    // tap to the game's navigation; the OS status bar can intercept it.
    // Verify the actual highlighted Map tab before sending any race commands.
    private void waitForMapSelected() throws Exception {
        long deadline=SystemClock.uptimeMillis()+10000;
        while(SystemClock.uptimeMillis()<deadline) {
            Bitmap b=ui.takeScreenshot();
            if(b==null)throw new IllegalStateException("Missing framebuffer while waiting for Map");
            try {
                measureViewport(b);
                int hits=0;
                float mapX=wide?655:1250;
                for(int dx=-12;dx<=12;dx+=6)for(int dy=58;dy<=70;dy+=4) {
                    float[] p=session(mapX+dx,dy);
                    int rgb=b.getPixel(Math.round(p[0]),Math.round(p[1]));
                    int r=(rgb>>16)&255,g=(rgb>>8)&255,bl=rgb&255;
                    if(r>=35&&r<=70&&g>=55&&g<=90&&bl>=45&&bl<=80&&g>=r+12&&g>=bl+4)hits++;
                }
                if(hits>=10)return;
            } finally {b.recycle();}
            waitMs(500);
        }
        snap("08-touch-map"); // Retain the actual failure state, not a fabricated Map image.
        throw new IllegalStateException("Map navigation did not visibly activate; input may be blocked by Android system UI");
    }
    private void tap(float[] p) {
        down=SystemClock.uptimeMillis();event(MotionEvent.ACTION_DOWN,p);waitMs(80);event(MotionEvent.ACTION_UP,p);waitMs(1000);
    }
    // The tab highlight alone is insufficient: check distinct actual panel
    // content, below the navigation, after real native touch events.
    private long garagePanelSignature() {
        Bitmap b=ui.takeScreenshot();
        if(b==null)throw new IllegalStateException("Missing garage framebuffer");
        try {
            measureViewport(b);
            long hash=0xcbf29ce484222325L;
            for(int y=193;y<338;y+=2)for(int x=68;x<708;x+=2){
                float[] p=session(x,y);
                hash=(hash^b.getPixel(Math.round(p[0]),Math.round(p[1])))*0x100000001b3L;
            }
            return hash;
        } finally {b.recycle();}
    }
    private void garageTab(int tab){
        if(wide&&tab>=7){tap(session(1320,125));tap(session(1320,171+(tab-7)*34));}
        else tap(session(68+(wide?157:103)*tab+(wide?76.5f:50),125));
    }
    private void verifyGarageTabs() throws Exception {
        java.util.HashSet<Long> signatures=new java.util.HashSet<>();
        for(int tab:new int[]{0,1,2,4,5,6,7,8,9,10,3}){
            garageTab(tab);waitMs(200);snap("07-garage-tab-"+tab);
            if(!signatures.add(garagePanelSignature()))
                throw new IllegalStateException("Garage tab "+tab+" did not render a distinct workspace");
        }
        garageTab(0);snap("07-garage-return");
    }
    @Override public void onStart(){
        Bundle result=new Bundle();
        try{
            ui=getUiAutomation();
            waitMs(2500);snap("05-touch-title");
            if(width<=height)throw new IllegalStateException("Unexpected portrait Activity");
            tap(fit(350,690));snap("06-touch-create");
            if(shiftMode){tap(session(200,665));snap("06-assist-selected");}
            tap(session(210,884));snap("06-starter-unselected");
            tap(session(250,wide?262:318));snap("06-starter-selected");
            tap(session(1690,1010));snap("06-starter-confirm");
            tap(session(1145,672));waitMs(2000);snap("07-touch-garage");
            if(!shiftMode)verifyGarageTabs();
            // Use the lower interior of the real navigation button, clear of
            // the transient status bar, and confirm the actual selected state.
            tap(session(wide?655:1250,70));waitForMapSelected();snap("08-touch-map");
            tap(session(448,572));waitMs(2500);snap("09-touch-race");
            tap(fit(950,660));waitMs(300);snap("10-touch-staged");
            float[] gas=race(175,815),gear=race(1700,880),shortSwipe=race(1700,850),shift=race(1700,792);
            if(shiftMode) {
                // Actual assisted launch progresses by green light while
                // pedal held; the player keeps independent manual gears.
                boolean[] neutral=gearMask();
                down=SystemClock.uptimeMillis();event(MotionEvent.ACTION_DOWN,gas);
                boolean[] first=waitGearChange(neutral,30000,"neutral to first gear");
                waitMs(1000);snap("12-gear1-held");
                event(MotionEvent.ACTION_POINTER_DOWN|(1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),gas,gear);waitMs(100);
                event(MotionEvent.ACTION_MOVE,gas,shortSwipe);waitMs(100);
                event(MotionEvent.ACTION_MOVE,gas,shift);waitMs(300);
                event(MotionEvent.ACTION_MOVE,gas,race(1700,740));waitMs(500);
                waitGearChange(first,10000,"first to second gear");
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
