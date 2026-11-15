package com.entropic.sample

import android.app.Activity
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.widget.TextView

class SampleGameActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val label = applicationInfo.loadLabel(packageManager).toString()
        val view = TextView(this).apply {
            text = "$label\n\nSample game is running.\nPress Back to return."
            textSize = 22f
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(12, 10, 22))
        }
        setContentView(view)
    }
}
