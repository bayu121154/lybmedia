package __PACKAGE__

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import java.io.ByteArrayOutputStream
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.audio.AudioSink
import androidx.media3.exoplayer.audio.DefaultAudioSink
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import org.json.JSONArray

// Pemutar yang tetap jalan di latar belakang, sekaligus membuat notifikasi
class PlayService : MediaSessionService() {
  private var session: MediaSession? = null
  private val main = Handler(Looper.getMainLooper())
  private val prefs by lazy { getSharedPreferences("lyb", Context.MODE_PRIVATE) }
  private val check = Runnable { updateArt() }
  private val themeListener = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
    if (key == "theme") { main.removeCallbacks(check); main.post(check) }
  }

  private fun vinyl(color: Int): ByteArray {
    val bitmap = Bitmap.createBitmap(512, 512, Bitmap.Config.ARGB_8888)
    val canvas = Canvas(bitmap)
    val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    canvas.drawColor(color)
    paint.color = 0xFF0E0E0E.toInt()
    canvas.drawCircle(256f, 256f, 220f, paint)
    paint.style = Paint.Style.STROKE
    paint.strokeWidth = 2f
    paint.color = 0xFF2A2A2A.toInt()
    for (r in 100..210 step 10) canvas.drawCircle(256f, 256f, r.toFloat(), paint)
    paint.style = Paint.Style.FILL
    paint.color = color
    canvas.drawCircle(256f, 256f, 80f, paint)
    paint.color = 0xFF0E0E0E.toInt()
    canvas.drawCircle(256f, 256f, 14f, paint)
    val out = ByteArrayOutputStream()
    bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
    return out.toByteArray()
  }

  // Lagu tanpa cover diberi gambar vinyl sesuai warna tema
  private fun updateArt() {
    val p = session?.player ?: return
    if (p.playbackState != Player.STATE_READY) return
    val color = when (prefs.getString("theme", "kaca")) {
      "vinyl" -> 0xFFE08A4E.toInt()
      "minimal" -> 0xFFF4A7A0.toInt()
      else -> 0xFF8B5CF6.toInt()
    }
    for (i in 0 until p.mediaItemCount) {
      val item = p.getMediaItemAt(i)
      val mark = item.mediaMetadata.extras?.takeIf { it.containsKey("vinyl") }?.getInt("vinyl")
      if (i != p.currentMediaItemIndex) {
        if (mark != null) {
          val plain = item.mediaMetadata.buildUpon().setArtworkData(null, null).setExtras(null).build()
          p.replaceMediaItem(i, item.buildUpon().setMediaMetadata(plain).build())
        }
      } else if (mark != color && (mark != null || p.mediaMetadata.artworkData == null)) {
        val data = item.mediaMetadata.buildUpon()
          .setArtworkData(vinyl(color), MediaMetadata.PICTURE_TYPE_FRONT_COVER)
          .setExtras(Bundle().apply { putInt("vinyl", color) })
          .build()
        p.replaceMediaItem(i, item.buildUpon().setMediaMetadata(data).build())
      }
    }
  }

  override fun onCreate() {
    super.onCreate()
    val saved = JSONArray(getSharedPreferences("lyb", Context.MODE_PRIVATE).getString("eq", "[]"))
    if (saved.length() == 10) Eq.set(FloatArray(10) { saved.getDouble(it).toFloat() })
    val factory = object : DefaultRenderersFactory(this) {
      override fun buildAudioSink(context: Context, enableFloatOutput: Boolean, enableAudioTrackPlaybackParams: Boolean): AudioSink =
        DefaultAudioSink.Builder(context).setAudioProcessors(arrayOf<AudioProcessor>(Eq)).build()
    }
    val attributes = AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MUSIC).build()
    val player = ExoPlayer.Builder(this, factory)
      .setAudioAttributes(attributes, true)
      .setHandleAudioBecomingNoisy(true)
      .setWakeMode(C.WAKE_MODE_LOCAL)
      .build()
    val open = PendingIntent.getActivity(this, 0, packageManager.getLaunchIntentForPackage(packageName)!!, PendingIntent.FLAG_IMMUTABLE)
    player.addListener(object : Player.Listener {
      override fun onEvents(player: Player, events: Player.Events) {
        main.removeCallbacks(check)
        main.postDelayed(check, 400)
      }
    })
    prefs.registerOnSharedPreferenceChangeListener(themeListener)
    session = MediaSession.Builder(this, player)
      .setSessionActivity(open)
      .setCallback(object : MediaSession.Callback {
        override fun onAddMediaItems(mediaSession: MediaSession, controller: MediaSession.ControllerInfo, mediaItems: MutableList<MediaItem>): ListenableFuture<MutableList<MediaItem>> =
          Futures.immediateFuture(mediaItems.map { it.buildUpon().setUri(it.requestMetadata.mediaUri).build() }.toMutableList())
      })
      .build()
  }

  override fun onGetSession(controllerInfo: MediaSession.ControllerInfo) = session

  override fun onTaskRemoved(rootIntent: Intent?) {
    val player = session?.player
    if (player == null || !player.playWhenReady || player.mediaItemCount == 0) stopSelf()
  }

  override fun onDestroy() {
    main.removeCallbacks(check)
    prefs.unregisterOnSharedPreferenceChangeListener(themeListener)
    session?.run { player.release(); release() }
    session = null
    super.onDestroy()
  }
}
