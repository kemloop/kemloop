package com.kemloop.app

import android.content.Intent
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

/**
 * Hands contact links (https://kemloop.com/add#...) and wallet links
 * (https://kemloop.com/pay#...) that opened the app to Flutter over the
 * "kemloop/links" channel: the link that started the app is read once with
 * "initialLink", later ones arrive as "link" calls.
 */
class MainActivity : FlutterActivity() {
    private var channel: MethodChannel? = null
    private var initialLink: String? = null
    private var updates: Updates? = null
    private var notifications: Notifications? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        initialLink = kemloopLink(intent)
        updates = Updates(this, flutterEngine.dartExecutor.binaryMessenger)
        notifications = Notifications(this, flutterEngine.dartExecutor.binaryMessenger)
        channel = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "kemloop/links").apply {
            setMethodCallHandler { call, result ->
                if (call.method == "initialLink") {
                    result.success(initialLink)
                    initialLink = null
                } else {
                    result.notImplemented()
                }
            }
        }
    }

    override fun cleanUpFlutterEngine(flutterEngine: FlutterEngine) {
        updates?.close()
        updates = null
        notifications?.close()
        notifications = null
        super.cleanUpFlutterEngine(flutterEngine)
    }

    override fun onStart() {
        super.onStart()
        Background.appOpen = true
        Notices.clearMessages(this)
    }

    override fun onStop() {
        Background.appOpen = false
        super.onStop()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        notifications?.answered(requestCode, grantResults)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        kemloopLink(intent)?.let { channel?.invokeMethod("link", it) }
    }

    private fun kemloopLink(intent: Intent?): String? {
        val data = intent?.data ?: return null
        if (intent.action != Intent.ACTION_VIEW || data.host != "kemloop.com") return null
        return data.toString()
    }
}
