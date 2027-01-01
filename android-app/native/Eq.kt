package __PACKAGE__

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.audio.BaseAudioProcessor
import java.nio.ByteBuffer
import kotlin.math.*

// Equalizer 10 band
object Eq : BaseAudioProcessor() {
  private val freqs = floatArrayOf(60f, 170f, 310f, 600f, 1000f, 3000f, 6000f, 12000f, 14000f, 16000f)
  @Volatile private var gains = FloatArray(10)
  @Volatile private var dirty = true
  private var coefs = listOf<FloatArray>()
  private var history = arrayOf<Array<FloatArray>>()
  private var pre = 1f

  fun set(values: FloatArray) { gains = values; dirty = true }

  override fun onConfigure(inputAudioFormat: AudioProcessor.AudioFormat): AudioProcessor.AudioFormat {
    if (inputAudioFormat.encoding != C.ENCODING_PCM_16BIT) throw AudioProcessor.UnhandledAudioFormatException(inputAudioFormat)
    return inputAudioFormat
  }

  override fun onFlush() {
    history = Array(inputAudioFormat.channelCount) { Array(10) { FloatArray(2) } }
    dirty = true
  }

  private fun build() {
    dirty = false
    val g = gains
    val rate = inputAudioFormat.sampleRate
    pre = 10f.pow(-max(0f, g.maxOrNull() ?: 0f) / 40f)
    coefs = freqs.indices.filter { freqs[it] < rate * 0.45f }.map {
      val a = 10f.pow(g[it] / 40f)
      val w = (2 * PI * freqs[it] / rate).toFloat()
      val alpha = sin(w) / 2.4f
      val a0 = 1 + alpha / a
      val mid = -2 * cos(w) / a0
      floatArrayOf((1 + alpha * a) / a0, mid, (1 - alpha * a) / a0, mid, (1 - alpha / a) / a0)
    }
  }

  override fun queueInput(inputBuffer: ByteBuffer) {
    val out = replaceOutputBuffer(inputBuffer.remaining())
    if (dirty) build()
    var channel = 0
    while (inputBuffer.remaining() >= 2) {
      var x = inputBuffer.short * pre
      for (b in coefs.indices) {
        val c = coefs[b]
        val z = history[channel][b]
        val y = c[0] * x + z[0]
        z[0] = c[1] * x - c[3] * y + z[1]
        z[1] = c[2] * x - c[4] * y
        x = y
      }
      out.putShort(x.coerceIn(-32768f, 32767f).toInt().toShort())
      channel = (channel + 1) % history.size
    }
    out.flip()
  }
}
