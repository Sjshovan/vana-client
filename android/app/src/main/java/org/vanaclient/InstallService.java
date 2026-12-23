package org.vanaclient;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.os.IBinder;
import android.util.Log;

/** Keep the existing native installer in the foreground when the player switches apps. */
public final class InstallService extends Service {
    private static final String CHANNEL = "game_files";
    private static final String TAG = "VanaInstall";

    static void update(Context context, boolean active) {
        Intent intent = new Intent(context, InstallService.class);
        if (!active) {
            context.stopService(intent);
            return;
        }
        try {
            context.startForegroundService(intent);
        } catch (IllegalStateException | SecurityException e) {
            Log.w(TAG, "Background installation unavailable", e);
        }
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel(CHANNEL, "Game files", NotificationManager.IMPORTANCE_LOW));
        PendingIntent resume = PendingIntent.getActivity(this, 0,
                new Intent(this, VanaClientNativeActivity.class), PendingIntent.FLAG_IMMUTABLE);
        Notification notice = new Notification.Builder(this, CHANNEL)
                .setSmallIcon(R.drawable.ic_session)
                .setContentTitle(getApplicationInfo().loadLabel(getPackageManager()))
                .setContentText("Installing game files. Tap to see progress.")
                .setContentIntent(resume)
                .setOnlyAlertOnce(true)
                .setOngoing(true)
                .build();
        try {
            startForeground(2, notice);
        } catch (IllegalStateException | SecurityException e) {
            Log.w(TAG, "Cannot keep installation in the foreground", e);
            stopSelf();
        }
        // There is no worker to resume if Android kills the process.
        return START_NOT_STICKY;
    }

    @Override
    public void onTimeout(int startId, int fgsType) {
        stopSelf();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
