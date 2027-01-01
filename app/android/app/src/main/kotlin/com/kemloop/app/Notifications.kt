package com.kemloop.app

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.NotificationManager
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel

/** The Android side of lib/notifications.dart, over the "kemloop/notifications" channel. */
class Notifications(private val activity: Activity, messenger: BinaryMessenger) {
    private val channel = MethodChannel(messenger, "kemloop/notifications")
    private val main = Handler(Looper.getMainLooper())
    private var asking: MethodChannel.Result? = null

    init {
        channel.setMethodCallHandler(::handle)
        Background.onArrived = { main.post { channel.invokeMethod("arrived", null) } }
    }

    private fun handle(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "configure" -> {
                Background.configure(
                    activity.applicationContext,
                    call.argument<String>("mode")!!,
                    call.argument<String>("root")!!,
                    call.argument<String>("nodes")!!,
                    call.argument<Boolean>("outside")!!,
                    call.argument<String>("language")!!,
                )
                result.success(null)
            }
            "show" -> {
                Notices.messages(activity, call.argument<Int>("unread")!!)
                result.success(null)
            }
            "allowed" -> result.success(allowed())
            "ask" -> ask(result)
            "openSettings" -> {
                activity.startActivity(
                    Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                        .putExtra(Settings.EXTRA_APP_PACKAGE, activity.packageName),
                )
                result.success(null)
            }
            "unlimited" -> result.success(unlimited())
            "askUnlimited" -> {
                if (!unlimited()) askUnlimited()
                result.success(null)
            }
            else -> result.notImplemented()
        }
    }

    private fun allowed(): Boolean =
        activity.getSystemService(NotificationManager::class.java).areNotificationsEnabled()

    /** Before Android 13 there is no question: the user can only turn them off in Android's settings. */
    private fun ask(result: MethodChannel.Result) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU || allowed()) {
            result.success(allowed())
            return
        }
        asking?.success(false)
        asking = result
        activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQUEST)
    }

    fun answered(request: Int, grants: IntArray) {
        if (request != REQUEST) return
        asking?.success(grants.firstOrNull() == PackageManager.PERMISSION_GRANTED)
        asking = null
    }

    /** Whether Android lets the app use the network while the phone sleeps. */
    private fun unlimited(): Boolean =
        activity.getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(activity.packageName)

    /** Allowed to messaging apps that cannot use Google's push service (ADR 0019). */
    @SuppressLint("BatteryLife")
    private fun askUnlimited() {
        try {
            activity.startActivity(
                Intent(
                    Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                    Uri.parse("package:${activity.packageName}"),
                ),
            )
        } catch (e: ActivityNotFoundException) {
            // Some phones do not have the question; the list of apps is the same setting.
            activity.startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
        }
    }

    fun close() {
        channel.setMethodCallHandler(null)
        Background.onArrived = null
        asking = null
    }

    private companion object {
        const val REQUEST = 1
    }
}
