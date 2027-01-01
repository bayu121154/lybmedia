#[tauri::command]
pub fn visualizer_levels() -> Result<Vec<f32>, String> {
    imp::levels()
}

#[cfg(not(windows))]
mod imp {
    pub fn levels() -> Result<Vec<f32>, String> {
        Err("Visualizer hanya tersedia di Windows".into())
    }
}

#[cfg(windows)]
mod imp {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use rustfft::{num_complex::Complex, FftPlanner};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    const SIZE: usize = 2048;
    const BARS: usize = 48;

    struct Shared {
        samples: Vec<f32>,
        rate: u32,
        last_data: Instant,
        last_poll: Instant,
        running: bool,
        error: Option<String>,
    }

    static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

    fn with<T>(f: impl FnOnce(&mut Shared) -> T) -> T {
        let mut slot = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        f(slot.get_or_insert_with(|| Shared {
            samples: Vec::new(),
            rate: 48000,
            last_data: Instant::now(),
            last_poll: Instant::now(),
            running: false,
            error: None,
        }))
    }

    // Loopback WASAPI: merekam suara yang keluar dari perangkat output default
    fn capture() -> Result<(), String> {
        let device = cpal::default_host().default_output_device().ok_or("Perangkat audio tidak ditemukan")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        if config.sample_format() != cpal::SampleFormat::F32 {
            return Err("Format audio perangkat belum didukung".into());
        }
        let channels = config.channels() as usize;
        with(|s| s.rate = config.sample_rate().0);
        let stream = device
            .build_input_stream(
                &config.into(),
                move |data: &[f32], _| {
                    with(|s| {
                        s.samples.extend(data.chunks(channels).map(|c| c.iter().sum::<f32>() / channels as f32));
                        let extra = s.samples.len().saturating_sub(SIZE);
                        s.samples.drain(..extra);
                        s.last_data = Instant::now();
                    })
                },
                |e| log::warn!("visualizer: {e}"),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        while with(|s| s.last_poll.elapsed() < Duration::from_secs(1)) {
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    pub fn levels() -> Result<Vec<f32>, String> {
        let (samples, rate) = with(|s| {
            s.last_poll = Instant::now();
            if let Some(e) = s.error.take() {
                return Err(e);
            }
            if !s.running {
                s.running = true;
                std::thread::spawn(|| {
                    let result = capture();
                    with(|s| {
                        s.running = false;
                        s.error = result.err();
                    });
                });
            }
            let fresh = s.last_data.elapsed() < Duration::from_millis(200);
            Ok((if fresh { s.samples.clone() } else { Vec::new() }, s.rate))
        })?;

        if samples.len() < SIZE {
            return Ok(vec![0.0; BARS]);
        }
        let mut buf: Vec<Complex<f32>> = samples
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let hann = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SIZE as f32).cos();
                Complex::new(v * hann, 0.0)
            })
            .collect();
        FftPlanner::new().plan_fft_forward(SIZE).process(&mut buf);

        // Pita frekuensi logaritmik 40 Hz - 16 kHz
        let bin = |i: usize| (40.0 * 400f32.powf(i as f32 / BARS as f32) * SIZE as f32 / rate as f32) as usize;
        Ok((0..BARS)
            .map(|i| {
                let lo = bin(i).clamp(1, SIZE / 2 - 1);
                let hi = bin(i + 1).clamp(lo + 1, SIZE / 2);
                let peak = buf[lo..hi].iter().map(|c| c.norm()).fold(0.0, f32::max);
                let db = 20.0 * (peak * 4.0 / SIZE as f32).max(1e-6).log10();
                ((db + 70.0) / 70.0).clamp(0.0, 1.0)
            })
            .collect())
    }
}
