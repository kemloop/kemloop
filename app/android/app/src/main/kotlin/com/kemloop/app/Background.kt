package com.kemloop.app

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.ServiceInfo
import android.content.res.Configuration
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.os.PowerManager
import android.os.SystemClock
import android.util.Log
import java.util.Locale
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread

/**
 * Looks for new messages while the app is not on screen, without Flutter and
 * without any outside service (ADR 0019). [WatchService] does it every few
 * minutes; [CheckJob] when Android finds it convenient.
 */
object Background {
    const val INSTANT = "instant"
    const val PERIODIC = "periodic"
    private const val OFF = "off"
    private const val JOB = 1
    private const val TAG = "Kemloop"

    /** Between onStart and onStop of the app: Flutter reads the messages then. */
    @Volatile
    var appOpen = false

    /** Tells Flutter, if it is running, that messages arrived. */
    @Volatile
    var onArrived: (() -> Unit)? = null

    init {
        // The library Flutter also uses: both share its state.
        System.loadLibrary("kemloop_bridge")
    }

    /** See app/rust/src/background.rs. */
    @JvmStatic
    private external fun check(root: String, nodes: String, outside: Boolean): Long

    private fun settings(context: Context): SharedPreferences =
        context.getSharedPreferences("background", Context.MODE_PRIVATE)

    fun mode(context: Context): String = settings(context).getString("mode", OFF) ?: OFF

    /** [context] in the language chosen in the app, which the device's does not change. */
    fun inAppLanguage(context: Context): Context {
        val language = settings(context).getString("language", null) ?: "en"
        val configuration = Configuration(context.resources.configuration)
        configuration.setLocale(Locale.forLanguageTag(language))
        return context.createConfigurationContext(configuration)
    }

    /** Keeps what Flutter asks for, which also holds after a restart, and starts or stops it. */
    fun configure(context: Context, mode: String, root: String, nodes: String, outside: Boolean, language: String) {
        settings(context).edit()
            .putString("mode", mode)
            .putString("root", root)
            .putString("nodes", nodes)
            .putBoolean("outside", outside)
            .putString("language", language)
            .apply()
        apply(context)
        if (mode == INSTANT && WatchService.running != null) Notices.refreshWatching(context)
    }

    fun apply(context: Context) {
        val mode = mode(context)
        val jobs = context.getSystemService(JobScheduler::class.java)
        if (mode == OFF) {
            jobs.cancel(JOB)
        } else if (jobs.getPendingJob(JOB) == null) {
            // Also with the service on: if Android ends it, the job starts it again.
            jobs.schedule(
                JobInfo.Builder(JOB, ComponentName(context, CheckJob::class.java))
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                    .setPeriodic(TimeUnit.MINUTES.toMillis(15))
                    .setPersisted(true)
                    .build(),
            )
        }
        val service = Intent(context, WatchService::class.java)
        if (mode != INSTANT) {
            context.stopService(service)
        } else if (WatchService.running == null) {
            try {
                context.startForegroundService(service)
            } catch (e: IllegalStateException) {
                // Android does not allow it at this moment. The job tries again.
                Log.w(TAG, "the service cannot start now", e)
            }
        }
    }

    /** Looks for messages now, and announces them. Returns whether it could. It can take a minute. */
    @Synchronized
    fun checkNow(context: Context): Boolean {
        val settings = settings(context)
        val root = settings.getString("root", null)
        if (root == null || mode(context) == OFF || appOpen) return true
        // Also null while Android keeps this app off the network to save battery.
        if (context.getSystemService(ConnectivityManager::class.java).activeNetwork == null) return false
        val found = check(root, settings.getString("nodes", "") ?: "", settings.getBoolean("outside", false))
        if (found < 0) return false
        val new = (found shr 32).toInt()
        val unread = (found and 0xffffffffL).toInt()
        if (new > 0) {
            onArrived?.invoke()
            // The user may have opened the app meanwhile.
            if (!appOpen && unread > 0) Notices.messages(context, unread)
        }
        return true
    }
}

/** What Android shows. Neither who wrote nor what: other apps and devices can read notifications. */
object Notices {
    private const val MESSAGES = "messages"
    private const val WATCHING = "watching"
    private const val MESSAGES_ID = 1
    const val WATCHING_ID = 2

    private fun manager(context: Context): NotificationManager {
        val manager = context.getSystemService(NotificationManager::class.java)
        val words = Background.inAppLanguage(context)
        // Creating them again only updates their names, for example in another language.
        manager.createNotificationChannel(
            NotificationChannel(
                MESSAGES,
                words.getString(R.string.channel_messages),
                NotificationManager.IMPORTANCE_HIGH,
            ),
        )
        manager.createNotificationChannel(
            NotificationChannel(
                WATCHING,
                words.getString(R.string.channel_watching),
                NotificationManager.IMPORTANCE_LOW,
            ).apply { setShowBadge(false) },
        )
        return manager
    }

    private fun builder(context: Context, channel: String): Notification.Builder {
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName)
        return Notification.Builder(context, channel)
            .setSmallIcon(R.drawable.ic_notification)
            .setVisibility(Notification.VISIBILITY_PUBLIC)
            .setContentIntent(
                open?.let { PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_IMMUTABLE) },
            )
    }

    /** Without the user's permission Android shows nothing, and nothing fails. */
    fun messages(context: Context, unread: Int) {
        val text = Background.inAppLanguage(context).resources.getQuantityString(R.plurals.new_messages, unread, unread)
        val notice = builder(context, MESSAGES)
            .setContentTitle(text)
            .setCategory(Notification.CATEGORY_MESSAGE)
            .setNumber(unread)
            .setAutoCancel(true)
            .build()
        manager(context).notify(MESSAGES_ID, notice)
    }

    fun clearMessages(context: Context) = manager(context).cancel(MESSAGES_ID)

    /** Writes the fixed one again, in the language of now. */
    fun refreshWatching(context: Context) =
        manager(context).notify(WATCHING_ID, watching(context))

    /** Android requires one while [WatchService] runs. */
    fun watching(context: Context): Notification {
        manager(context)
        return builder(context, WATCHING)
            .setContentTitle(Background.inAppLanguage(context).getString(R.string.watching))
            .setCategory(Notification.CATEGORY_SERVICE)
            .setOngoing(true)
            .build()
    }
}

/** Stays running while the app is closed and looks for messages every few minutes. */
class WatchService : Service() {
    private lateinit var worker: HandlerThread
    private lateinit var handler: Handler
    private lateinit var wake: PowerManager.WakeLock
    private var failures = 0
    private val check = Runnable { checkAndSchedule() }

    /** A connection that comes back is a good moment to look. It is also called once at the start. */
    private val network = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(network: Network) {
            failures = 0
            checkSoon()
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        worker = HandlerThread("kemloop-watch").apply { start() }
        handler = Handler(worker.looper)
        wake = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "kemloop:check")
            .apply { setReferenceCounted(false) }
        running = this
        getSystemService(ConnectivityManager::class.java).registerDefaultNetworkCallback(network, handler)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val notice = Notices.watching(this)
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                startForeground(Notices.WATCHING_ID, notice, ServiceInfo.FOREGROUND_SERVICE_TYPE_REMOTE_MESSAGING)
            } else {
                startForeground(Notices.WATCHING_ID, notice)
            }
        } catch (e: IllegalStateException) {
            // Started again by Android when it does not allow it. The job tries later.
            stopSelf()
            return START_NOT_STICKY
        }
        checkSoon()
        return START_STICKY
    }

    /** Keeps the device awake until the check ends, and never longer than [LONGEST]. */
    fun checkSoon() {
        wake.acquire(LONGEST)
        handler.removeCallbacks(check)
        handler.post(check)
    }

    private fun checkAndSchedule() {
        wake.acquire(LONGEST)
        try {
            failures = if (Background.checkNow(this)) 0 else failures + 1
        } finally {
            schedule()
            wake.release()
        }
    }

    /** Less often while it does not work, to save battery: 2, 4, 8 and then 15 minutes. */
    private fun schedule() {
        val wait = minOf(EVERY shl minOf(failures, 3), MOST)
        // With the device awake this is on time. Asleep, only the alarm works.
        handler.removeCallbacks(check)
        handler.postDelayed(check, wait)
        val alarms = getSystemService(AlarmManager::class.java)
        val at = SystemClock.elapsedRealtime() + wait
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()) {
            exact(alarms, at)
        } else {
            alarms.setAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, at, alarm())
        }
    }

    /** Android allows it to apps that the user let work without battery limits. */
    @SuppressLint("MissingPermission")
    private fun exact(alarms: AlarmManager, at: Long) =
        alarms.setExactAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, at, alarm())

    private fun alarm(): PendingIntent = PendingIntent.getBroadcast(
        this,
        0,
        Intent(this, WakeReceiver::class.java),
        PendingIntent.FLAG_IMMUTABLE,
    )

    override fun onDestroy() {
        running = null
        getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(network)
        getSystemService(AlarmManager::class.java).cancel(alarm())
        handler.removeCallbacksAndMessages(null)
        // A check that is going on ends by itself.
        worker.quitSafely()
        super.onDestroy()
    }

    companion object {
        private val EVERY = TimeUnit.MINUTES.toMillis(2)
        private val MOST = TimeUnit.MINUTES.toMillis(15)
        private val LONGEST = TimeUnit.MINUTES.toMillis(1)

        @Volatile
        var running: WatchService? = null
            private set
    }
}

/** The alarm of [WatchService], and the moments when Android ended it: a restart and an update. */
class WakeReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        // An alarm of a service that is gone also starts it again.
        WatchService.running?.checkSoon() ?: Background.apply(context)
    }
}

/** At most every 15 minutes, when Android decides. */
class CheckJob : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        Background.apply(this)
        thread {
            try {
                Background.checkNow(this)
            } finally {
                jobFinished(params, false)
            }
        }
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean = false
}
