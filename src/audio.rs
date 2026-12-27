//! Low-level Windows audio helpers + the shared-mode WASAPI keep-alive stream.
//!
//! The stream is intentionally tiny and boring:
//! * WASAPI shared mode, 48 kHz stereo IEEE float, 200 ms buffer.
//! * A pre-computed one-second loop of near-silent stereo samples.
//! * Apps/media continue to play normally because we never open exclusive mode
//!   and never touch the system/default volume.
//! * We request a fixed format with WASAPI auto-convert/SRC so other endpoint
//!   formats are handled by Windows.

use crate::settings::SignalProfile;
use windows::core::HSTRING;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, IAudioClient, IAudioRenderClient, IMMDeviceEnumerator,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, MMDeviceEnumerator, WAVEFORMATEX,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
pub const BITS_PER_SAMPLE: u16 = 32;
pub const BUFFER_DURATION_HNS: i64 = 2_000_000; // 200 ms in 100 ns units

const WAVE_FORMAT_IEEE_FLOAT: u16 = 0x0003;

/// Initialise COM for the current worker thread. Safe to call repeatedly.
pub fn ensure_com() {
    // RPC_E_CHANGED_MODE is fine: COM is already usable in another apartment.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// Reusable COM audio enumerator for a single device scan, avoiding repeated
/// `CoCreateInstance(MMDeviceEnumerator)` calls per endpoint.
pub struct AudioProbe {
    enumerator: IMMDeviceEnumerator,
}

impl AudioProbe {
    pub fn new() -> Option<Self> {
        ensure_com();
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()? };
        Some(Self { enumerator })
    }

    /// The current default multimedia render endpoint id, e.g.
    /// `{0.0.0.00000000}.{endpoint-guid}`.
    pub fn default_render_endpoint_id(&self) -> Option<String> {
        unsafe {
            let device = self
                .enumerator
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .ok()?;
            let id = device.GetId().ok()?;
            id.to_string().ok()
        }
    }

    /// Sample rate of an endpoint's mix format. Returns None when probing fails.
    pub fn probe_mix_rate(&self, endpoint_id: &str) -> Option<u32> {
        unsafe {
            let device = self
                .enumerator
                .GetDevice(&HSTRING::from(endpoint_id))
                .ok()?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).ok()?;
            let format = client.GetMixFormat().ok()?;
            if format.is_null() {
                return None;
            }
            let rate = (*format).nSamplesPerSec;
            CoTaskMemFree(Some(format as *const core::ffi::c_void));
            Some(rate)
        }
    }
}

/// One second of interleaved stereo samples for the selected profile.
#[derive(Clone, Debug)]
pub struct Waveform {
    pub profile: SignalProfile,
    pub samples: Vec<f32>,
}

impl Waveform {
    pub fn new(profile: SignalProfile) -> Self {
        let frames = SAMPLE_RATE as usize;
        if profile == SignalProfile::Silence {
            return Self {
                profile,
                samples: vec![0.0; frames * CHANNELS as usize],
            };
        }
        let mut samples = Vec::with_capacity(frames * CHANNELS as usize);
        let two_pi = std::f64::consts::TAU;
        let gain_18k = 10f64.powf(-60.0 / 20.0) as f32;
        let gain_1k_guard = 10f64.powf(-78.0 / 20.0) as f32;
        let gain_1k_compat = 10f64.powf(-66.0 / 20.0) as f32;

        for n in 0..frames {
            let t = n as f64 / SAMPLE_RATE as f64;
            let sample = match profile {
                SignalProfile::Ultrasonic => {
                    gain_18k * (two_pi * 18_000.0 * t).sin() as f32
                        + gain_1k_guard * (two_pi * 1_000.0 * t).sin() as f32
                }
                SignalProfile::AudibleGuard => {
                    gain_18k * (two_pi * 18_000.0 * t).sin() as f32
                        + gain_1k_compat * (two_pi * 1_000.0 * t).sin() as f32
                }
                SignalProfile::Silence => 0.0,
            };
            samples.push(sample);
            samples.push(sample);
        }
        Self { profile, samples }
    }

    #[cfg(test)]
    pub fn peak(&self) -> f32 {
        self.samples
            .iter()
            .fold(0.0f32, |peak, value| peak.max(value.abs()))
    }
}

fn fill_frames(dst: &mut [f32], wave: &[f32], position: &mut usize) {
    if wave.is_empty() || dst.is_empty() {
        return;
    }
    let mut written = 0usize;
    while written < dst.len() {
        let avail = wave.len() - *position;
        let take = (dst.len() - written).min(avail);
        dst[written..written + take].copy_from_slice(&wave[*position..*position + take]);
        written += take;
        *position += take;
        if *position >= wave.len() {
            *position = 0;
        }
    }
}

/// An open, running WASAPI render stream for one endpoint.
pub struct WasapiStream {
    client: IAudioClient,
    render: IAudioRenderClient,
    buffer_frames: u32,
    endpoint_id: String,
    sample_rate: u32,
    channels: u16,
    position: usize,
    wave: Waveform,
    frames_written: u64,
    pub started_at: std::time::Instant,
}

impl WasapiStream {
    pub fn open(endpoint_id: &str, profile: SignalProfile) -> Result<Self, String> {
        ensure_com();
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("CoCreateInstance(MMDeviceEnumerator): {e}"))?;
            let device = enumerator
                .GetDevice(&HSTRING::from(endpoint_id))
                .map_err(|e| format!("GetDevice({endpoint_id}): {e}"))?;
            let client: IAudioClient = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate(IAudioClient): {e}"))?;

            let format = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_IEEE_FLOAT,
                nChannels: CHANNELS,
                nSamplesPerSec: SAMPLE_RATE,
                nAvgBytesPerSec: SAMPLE_RATE * CHANNELS as u32 * (BITS_PER_SAMPLE as u32 / 8),
                nBlockAlign: CHANNELS * (BITS_PER_SAMPLE / 8),
                wBitsPerSample: BITS_PER_SAMPLE,
                cbSize: 0,
            };

            let flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            client
                .Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    flags,
                    BUFFER_DURATION_HNS,
                    0,
                    &format,
                    None,
                )
                .map_err(|e| format!("IAudioClient::Initialize: {e}"))?;

            let buffer_frames = client
                .GetBufferSize()
                .map_err(|e| format!("GetBufferSize: {e}"))?;
            if buffer_frames == 0 {
                return Err("GetBufferSize returned 0".into());
            }
            let render: IAudioRenderClient = client
                .GetService()
                .map_err(|e| format!("GetService(IAudioRenderClient): {e}"))?;

            let wave = Waveform::new(profile);
            let mut position = 0usize;
            let ptr = render
                .GetBuffer(buffer_frames)
                .map_err(|e| format!("GetBuffer(prefill): {e}"))?;
            if ptr.is_null() {
                return Err("IAudioRenderClient::GetBuffer returned null during prefill".into());
            }
            let dst = std::slice::from_raw_parts_mut(
                ptr as *mut f32,
                buffer_frames as usize * CHANNELS as usize,
            );
            fill_frames(dst, &wave.samples, &mut position);
            render
                .ReleaseBuffer(buffer_frames, 0)
                .map_err(|e| format!("ReleaseBuffer(prefill): {e}"))?;

            client
                .Start()
                .map_err(|e| format!("IAudioClient::Start: {e}"))?;

            Ok(Self {
                client,
                render,
                buffer_frames,
                endpoint_id: endpoint_id.to_string(),
                sample_rate: SAMPLE_RATE,
                channels: CHANNELS,
                position,
                wave,
                frames_written: 0,
                started_at: std::time::Instant::now(),
            })
        }
    }

    /// Fill whatever space the endpoint's mix buffer currently has free.
    /// Returns the number of frames written.
    pub fn write_available(&mut self) -> Result<u32, String> {
        unsafe {
            let padding = self
                .client
                .GetCurrentPadding()
                .map_err(|e| format!("GetCurrentPadding: {e}"))?;
            let available = self.buffer_frames.saturating_sub(padding);
            if available == 0 {
                return Ok(0);
            }
            let ptr = self
                .render
                .GetBuffer(available)
                .map_err(|e| format!("GetBuffer({available}): {e}"))?;
            if ptr.is_null() {
                return Err("GetBuffer returned null".into());
            }
            let dst = std::slice::from_raw_parts_mut(
                ptr as *mut f32,
                available as usize * self.channels as usize,
            );
            fill_frames(dst, &self.wave.samples, &mut self.position);
            self.render
                .ReleaseBuffer(available, 0)
                .map_err(|e| format!("ReleaseBuffer({available}): {e}"))?;
            self.frames_written += available as u64;
            Ok(available)
        }
    }

    pub fn endpoint_id(&self) -> &str {
        &self.endpoint_id
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    pub fn buffer_frames(&self) -> u32 {
        self.buffer_frames
    }

    pub fn frames_written(&self) -> u64 {
        self.frames_written
    }

    pub fn profile(&self) -> SignalProfile {
        self.wave.profile
    }

    pub fn stop(&self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

impl Drop for WasapiStream {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Process CPU time (kernel + user) in seconds using Win32 `GetProcessTimes`.
/// Used only for the small CPU indicator in the UI/heartbeat log.
pub fn process_cpu_seconds() -> Option<f64> {
    unsafe {
        let mut creation = FILETIME::default();
        let mut exit = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        GetProcessTimes(
            GetCurrentProcess(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
        .ok()?;
        let to_u64 = |ft: FILETIME| ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64;
        Some((to_u64(kernel) + to_u64(user)) as f64 / 10_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ultrasonic_wave_is_quiet_and_non_silent() {
        let wave = Waveform::new(SignalProfile::Ultrasonic);
        assert_eq!(wave.samples.len(), SAMPLE_RATE as usize * CHANNELS as usize);
        assert!(wave.peak() > 0.0008);
        assert!(wave.peak() < 0.0012);
        // Stereo interleaved, L == R.
        assert_eq!(wave.samples[0], wave.samples[1]);
    }

    #[test]
    fn silence_wave_is_zero() {
        let wave = Waveform::new(SignalProfile::Silence);
        assert!(wave.peak() == 0.0);
    }

    #[test]
    fn audible_guard_is_a_bit_louder() {
        let a = Waveform::new(SignalProfile::Ultrasonic).peak();
        let b = Waveform::new(SignalProfile::AudibleGuard).peak();
        assert!(b > a);
        assert!(b < 0.01);
    }

    #[test]
    fn fill_frames_wraps_cleanly_across_buffer_boundary() {
        let wave = [1.0, 1.0, 2.0, 2.0, 3.0, 3.0];
        let mut pos = 4;
        let mut dst = [0.0; 8];
        fill_frames(&mut dst, &wave, &mut pos);
        assert_eq!(dst, [3.0, 3.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0]);
        assert_eq!(pos, 0);
    }
}
