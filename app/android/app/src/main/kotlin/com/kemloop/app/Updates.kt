package com.kemloop.app

import android.Manifest
import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodChannel
import java.io.File
import kotlin.concurrent.thread

/**
 * Installs a new version of the app, already downloaded and checked, for
 * lib/update.dart over the "kemloop/updates" channel (ADR 0013). Android itself
 * refuses a file without the key of the installed app, or one it handed over to (ADR 0023).
 */
class Updates(private val activity: Activity, messenger: BinaryMessenger) {
    private val channel = MethodChannel(messenger, "kemloop/updates")
    private val main = Handler(Looper.getMainLooper())

    init {
        channel.setMethodCallHandler { call, result ->
            when (call.method) {
                "available" -> result.success(declaresPermission())
                "allowed" -> result.success(activity.packageManager.canRequestPackageInstalls())
                "askToAllow" -> {
                    activity.startActivity(
                        Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${activity.packageName}")),
                    )
                    result.success(null)
                }
                "install" -> install(call.arguments as String, result)
                else -> result.notImplemented()
            }
        }
        onFailure = { message -> main.post { channel.invokeMethod("failed", message) } }
    }

    fun close() {
        channel.setMethodCallHandler(null)
        onFailure = null
    }

    /** Builds for app stores do not have the permission: the store updates the app. */
    private fun declaresPermission(): Boolean =
        activity.packageManager
            .getPackageInfo(activity.packageName, PackageManager.GET_PERMISSIONS)
            .requestedPermissions
            ?.contains(Manifest.permission.REQUEST_INSTALL_PACKAGES) == true

    /** Copying the file takes seconds, so it does not run on the main thread. */
    private fun install(path: String, result: MethodChannel.Result) {
        val context = activity.applicationContext
        thread {
            try {
                commit(context, File(path))
                main.post { result.success(null) }
            } catch (e: Exception) {
                main.post { result.error("install", e.message, null) }
            }
        }
    }

    private fun commit(context: Context, file: File) {
        val installer = context.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(context.packageName)
        params.setSize(file.length())
        // An app that updates itself need not ask the user again (Android 12 or later).
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
        }
        val id = installer.createSession(params)
        try {
            installer.openSession(id).use { session ->
                session.openWrite("kemloop.apk", 0, file.length()).use { out ->
                    file.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                // Android adds the outcome to the intent, so it has to be mutable.
                val mutable = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
                val outcome = PendingIntent.getBroadcast(
                    context,
                    id,
                    Intent(context, UpdateReceiver::class.java),
                    PendingIntent.FLAG_UPDATE_CURRENT or mutable,
                )
                session.commit(outcome.intentSender)
            }
        } catch (e: Exception) {
            installer.abandonSession(id)
            throw e
        }
    }

    companion object {
        /** Told why an installation did not finish. After one that did, this process no longer exists. */
        @Volatile
        internal var onFailure: ((String?) -> Unit)? = null
    }
}

/** Not exported, so only Android, through the [PendingIntent] above, reaches it. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_SUCCESS -> Unit
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION")
                val question = intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)
                if (question == null) {
                    Updates.onFailure?.invoke("no question to show")
                } else {
                    context.startActivity(question.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
                }
            }
            else -> Updates.onFailure?.invoke(intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE))
        }
    }
}
