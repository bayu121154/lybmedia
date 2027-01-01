package __PACKAGE__

import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.media.AudioManager
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import android.provider.OpenableColumns
import android.util.Base64
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import kotlin.concurrent.thread
import org.json.JSONArray
import org.json.JSONObject

class MainActivity : TauriActivity() {
  private var player: MediaController? = null
  @Volatile private var snapshot = "{}"
  @Volatile private var art = ""
  private var artKey = ""
  private var ticks = 0
  private var lastBack = 0L
  private val main = Handler(Looper.getMainLooper())
  private val prefs by lazy { getSharedPreferences("lyb", Context.MODE_PRIVATE) }
  private val tick = object : Runnable {
    override fun run() { update(); main.postDelayed(this, 250) }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
    super.onCreate(savedInstanceState)
    volumeControlStream = AudioManager.STREAM_MUSIC
    val content = findViewById<View>(android.R.id.content)
    content.setBackgroundColor(Color.parseColor("#0b0c10"))
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.ime())
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
    addOnNewIntentListener { openFile(it) }
    val future = MediaController.Builder(this, SessionToken(this, ComponentName(this, PlayService::class.java))).buildAsync()
    future.addListener({
      player = future.get()
      restore()
      if (savedInstanceState == null && intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY == 0) openFile(intent)
      tick.run()
    }, ContextCompat.getMainExecutor(this))
  }

  override fun onDestroy() {
    main.removeCallbacks(tick)
    player?.release()
    super.onDestroy()
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Bridge(), "Native")
    // Dipasang belakangan supaya didahulukan dari handler bawaan
    webView.post {
      onBackPressedDispatcher.addCallback(this@MainActivity, object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {
          if (webView.canGoBack()) {
            webView.goBack()
            return
          }
          val now = SystemClock.elapsedRealtime()
          if (lastBack != 0L && now - lastBack < 2000) {
            lastBack = 0L
            moveTaskToBack(true)
          } else {
            lastBack = now
            Toast.makeText(this@MainActivity, "Tekan sekali lagi untuk keluar", Toast.LENGTH_SHORT).show()
          }
        }
      })
    }
  }

  private fun item(uri: String, title: String, artist: String) = MediaItem.Builder()
    .setMediaId(uri)
    .setUri(uri)
    .setRequestMetadata(MediaItem.RequestMetadata.Builder().setMediaUri(Uri.parse(uri)).build())
    .setMediaMetadata(MediaMetadata.Builder().setTitle(title).setArtist(artist).build())
    .build()

  private fun clean(title: String): String {
    val extension = Regex("\\.(mp3|m4a|aac|flac|wav|ogg|opus)$", RegexOption.IGNORE_CASE)
    if (!extension.containsMatchIn(title)) return title
    return title.replace(extension, "").replace(Regex("^(0\\d|\\d{1,2}\\s*[._-])[\\s._-]*"), "")
  }
  private fun restore() {
    val c = player ?: return
    val list = JSONArray(prefs.getString("list", "[]"))
    if (c.mediaItemCount > 0 || list.length() == 0) return
    val items = (0 until list.length()).map {
      val o = list.getJSONObject(it)
      item(o.getString("uri"), clean(o.getString("title")), o.getString("artist"))
    }
    c.setMediaItems(items, prefs.getInt("index", 0).coerceIn(0, items.size - 1), prefs.getLong("position", 0))
    c.prepare()
  }

  private fun saveList(c: MediaController) {
    val kept = contentResolver.persistedUriPermissions.map { it.uri.toString() }.toSet()
    val list = JSONArray()
    for (i in 0 until c.mediaItemCount) {
      val m = c.getMediaItemAt(i)
      if (m.mediaId !in kept) continue
      list.put(JSONObject()
        .put("uri", m.mediaId)
        .put("title", m.mediaMetadata.title?.toString() ?: "")
        .put("artist", m.mediaMetadata.artist?.toString() ?: ""))
    }
    prefs.edit().putString("list", list.toString()).apply()
  }

  private fun describe(uri: Uri): MediaItem {
    var title = contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
      ?.use { if (it.moveToFirst()) it.getString(0) else null } ?: "Lagu"
    var artist = ""
    val reader = MediaMetadataRetriever()
    try {
      reader.setDataSource(this, uri)
      reader.extractMetadata(MediaMetadataRetriever.METADATA_KEY_TITLE)?.let { title = it }
      artist = reader.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ARTIST) ?: ""
    } catch (e: Exception) {
    } finally {
      reader.release()
    }
    return item(uri.toString(), clean(title), artist)
  }

  override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
    super.onActivityResult(requestCode, resultCode, data)
    if (requestCode != 7001 || resultCode != Activity.RESULT_OK || data == null) return
    val clip = data.clipData
    val uris = if (clip != null) (0 until clip.itemCount).map { clip.getItemAt(it).uri } else listOfNotNull(data.data)
    thread {
      val items = uris.map {
        try { contentResolver.takePersistableUriPermission(it, Intent.FLAG_GRANT_READ_URI_PERMISSION) } catch (e: Exception) {}
        describe(it)
      }
      act {
        val first = it.mediaItemCount == 0
        it.addMediaItems(items)
        it.prepare()
        if (first) it.play()
        saveList(it)
      }
    }
  }

  // File yang dibuka lewat "Buka dengan"
  private fun openFile(intent: Intent) {
    val uri = intent.data ?: return
    if (intent.action != Intent.ACTION_VIEW) return
    thread {
      try {
        val song = describe(uri)
        act { c ->
          var index = (0 until c.mediaItemCount).firstOrNull { c.getMediaItemAt(it).mediaId == song.mediaId }
          if (index == null) {
            c.addMediaItem(song)
            index = c.mediaItemCount - 1
          }
          c.seekTo(index, 0L)
          c.prepare()
          c.play()
          saveList(c)
        }
      } catch (e: Exception) {}
    }
  }
  private fun act(block: (MediaController) -> Unit) {
    main.post { player?.let { block(it); update() } }
  }

  private fun update() {
    val c = player ?: return
    val data = c.mediaMetadata.artworkData
    val key = "${c.currentMediaItemIndex}:${data?.size ?: 0}"
    if (key != artKey) {
      artKey = key
      art = if (data == null || c.mediaMetadata.extras?.containsKey("vinyl") == true) "" else "data:image/jpeg;base64," + Base64.encodeToString(data, Base64.NO_WRAP)
    }
    val empty = c.mediaItemCount == 0
    snapshot = JSONObject()
      .put("tracks", JSONArray((0 until c.mediaItemCount).map { c.getMediaItemAt(it).mediaMetadata.title?.toString() ?: "Lagu" }))
      .put("index", if (empty) -1 else c.currentMediaItemIndex)
      .put("title", if (empty) "" else c.mediaMetadata.title?.toString() ?: "")
      .put("artist", if (empty) "" else c.mediaMetadata.artist?.toString() ?: "")
      .put("playing", c.isPlaying)
      .put("position", c.currentPosition / 1000.0)
      .put("duration", if (c.duration == C.TIME_UNSET) 0.0 else c.duration / 1000.0)
      .put("shuffle", c.shuffleModeEnabled)
      .put("repeat", c.repeatMode)
      .put("cover", key)
      .put("error", if (c.playerError == null) "" else "Gagal memutar file")
      .toString()
    ticks++
    if (ticks % 8 == 0 && !empty) prefs.edit().putInt("index", c.currentMediaItemIndex).putLong("position", c.currentPosition).apply()
  }

  inner class Bridge {
    @JavascriptInterface fun theme(name: String) { prefs.edit().putString("theme", name).apply() }
    @JavascriptInterface fun link(url: String) {
      runOnUiThread {
        try { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) } catch (e: Exception) {}
      }
    }
    @JavascriptInterface fun state() = snapshot
    @JavascriptInterface fun cover() = art
    @JavascriptInterface fun pick() {
      runOnUiThread {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT)
          .addCategory(Intent.CATEGORY_OPENABLE)
          .setType("audio/*")
          .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
        startActivityForResult(intent, 7001)
      }
    }
    @JavascriptInterface fun toggle() = act {
      if (it.isPlaying) it.pause()
      else {
        if (it.playbackState == Player.STATE_ENDED) it.seekTo(0, 0L)
        it.prepare()
        it.play()
      }
    }
    @JavascriptInterface fun next() = act { if (it.hasNextMediaItem()) it.seekToNextMediaItem() else it.seekTo(0, 0L) }
    @JavascriptInterface fun previous() = act { it.seekToPrevious() }
    @JavascriptInterface fun seek(seconds: Double) = act { it.seekTo((seconds * 1000).toLong()) }
    @JavascriptInterface fun jump(index: Int) = act { it.seekTo(index, 0L); it.prepare(); it.play() }
    @JavascriptInterface fun remove(index: Int) = act { it.removeMediaItem(index); saveList(it) }
    @JavascriptInterface fun shuffle() = act { it.shuffleModeEnabled = !it.shuffleModeEnabled }
    @JavascriptInterface fun repeat() = act {
      it.repeatMode = when (it.repeatMode) {
        Player.REPEAT_MODE_OFF -> Player.REPEAT_MODE_ALL
        Player.REPEAT_MODE_ALL -> Player.REPEAT_MODE_ONE
        else -> Player.REPEAT_MODE_OFF
      }
    }
    @JavascriptInterface fun eq(json: String) {
      val values = JSONArray(json)
      Eq.set(FloatArray(10) { values.getDouble(it).toFloat() })
      prefs.edit().putString("eq", json).apply()
    }
  }
}
