/^import android.view.WindowInsets;$/d
/^import android.graphics.Insets;$/d
/^import android.os.Build;$/d
/^class ResizingLayout$/,/^}$/c\
class ResizingLayout extends LinearLayout {\
    public ResizingLayout(MainActivity activity){\
        super(activity);\
        setBackgroundColor(Color.BLACK);\
    }\
}

/^    public void setFullScreen/,/^    public void showKeyboard/c\
    public void setFullScreen(final boolean fullscreen) {\
        runOnUiThread(new Runnable() {\
            @Override\
            public void run() {\
                View decorView = getWindow().getDecorView();\
                if (fullscreen) {\
                    getWindow().setFlags(LayoutParams.FLAG_LAYOUT_NO_LIMITS, LayoutParams.FLAG_LAYOUT_NO_LIMITS);\
                    int uiOptions = View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY;\
                    decorView.setSystemUiVisibility(uiOptions);\
                } else {\
                    decorView.setSystemUiVisibility(0);\
                }\
            }\
        });\
    }\
\
    public void showKeyboard(final boolean show) {
