//! The capture sound: an SLR shutter's "ka-chk", synthesised once into an in-memory WAV (no asset
//! to ship or decode). Two strikes 88 ms apart, the mirror flipping up as the shutter fires and
//! then returning:
//!   - each strike is a short cluster of impacts (a hit and two bounces), since a real mechanism
//!     never lands just once;
//!   - every impact excites a bright snap, the camera body's mid-range "clack" and a short
//!     metallic resonance, all from filtered noise rather than pure tones, plus a falling thump;
//!   - a faint low-mid whirr between the strikes is the mirror travelling, and a few early
//!     reflections, low-passed, set it in a small room. The mix is high-passed at 90 Hz and
//!     normalised to a -11.5 dBFS peak, which puts its RMS at -35.5 dBFS: 3 dB under the
//!     previous shutter.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};

const RATE: u32 = 48_000;
const LEN_S: f32 = 0.2;
const PEAK: f32 = 0.266; // -11.5 dBFS
const RETURN_AT: f32 = 0.088;

static WAV: OnceLock<Vec<u8>> = OnceLock::new();

/// RBJ biquad: band-pass (constant 0 dB peak), high-pass or low-pass.
struct Bq {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Bq {
    fn new(kind: u8, f: f32, q: f32) -> Bq {
        let w = TAU * f / RATE as f32;
        let (sn, cs) = w.sin_cos();
        let al = sn / (2.0 * q);
        let a0 = 1.0 + al;
        let b = match kind {
            b'b' => [al, 0.0, -al],
            b'h' => [(1.0 + cs) / 2.0, -(1.0 + cs), (1.0 + cs) / 2.0],
            _ => [(1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0],
        };
        Bq { b: [b[0] / a0, b[1] / a0, b[2] / a0], a: [-2.0 * cs / a0, (1.0 - al) / a0], x: [0.0; 2], y: [0.0; 2] }
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// One shutter strike: a cluster of impacts, each exciting snap, body and metal.
struct Strike {
    gain: f32,
    impacts: [(f32, f32); 3], // (delay s, amplitude)
    snap: Bq,
    body: Bq,
    metal: Bq,
    mix: [f32; 3], // snap, body, metal
    thump: (f32, f32, f32, f32), // (start Hz, end Hz, tau s, amplitude)
    phase: f32,
}

impl Strike {
    fn new(gain: f32, body_hz: f32, metal_hz: f32, thump: (f32, f32, f32, f32)) -> Strike {
        Strike {
            gain,
            impacts: [(0.0, 1.0), (0.0019, 0.5), (0.0047, 0.22)],
            snap: Bq::new(b'h', 3800.0, 0.7),
            body: Bq::new(b'b', body_hz, 1.6),
            metal: Bq::new(b'b', metal_hz, 16.0),
            mix: [0.3, 1.6, 4.5],
            thump,
            phase: 0.0,
        }
    }
    fn sample(&mut self, t: f32, noise: f32) -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        let env: f32 = self
            .impacts
            .iter()
            .map(|&(d, a)| {
                let u = t - d;
                if u < 0.0 { 0.0 } else { a * (u / 0.00015).min(1.0) * (-u / 0.0011).exp() }
            })
            .sum();
        let ex = noise * env;
        let [ms, mb, mm] = self.mix;
        let crack = ms * self.snap.run(ex) + mb * self.body.run(ex) + mm * self.metal.run(ex);
        let (f0, f1, tau, a) = self.thump;
        let f = f1 + (f0 - f1) * (-t / 0.005).exp();
        self.phase += TAU * f / RATE as f32;
        let thump = a * self.phase.sin() * (-t / tau).exp() * (t / 0.0008).min(1.0);
        self.gain * (crack + thump)
    }
}

fn samples() -> Vec<i16> {
    let n = (RATE as f32 * LEN_S) as usize;
    let mut seed: u32 = 0x2545_f491;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    // Mirror up and shutter fire: tighter and brighter. Mirror return: lower and fuller.
    let mut up = Strike::new(1.0, 1500.0, 2450.0, (160.0, 100.0, 0.008, 0.10));
    let mut down = Strike::new(1.1, 1100.0, 1850.0, (130.0, 85.0, 0.011, 0.13));
    let mut whirr = Bq::new(b'b', 650.0, 0.9);
    let mut dc = Bq::new(b'h', 90.0, 0.707);

    let dry: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let (n1, n2, n3) = (noise(), noise(), noise());
            let mut x = up.sample(t, n1) + down.sample(t - RETURN_AT, n2);
            let (s0, s1) = (0.006, RETURN_AT - 0.004);
            if t > s0 && t < s1 {
                x += 0.035 * whirr.run(n3) * (PI * (t - s0) / (s1 - s0)).sin();
            }
            dc.run(x)
        })
        .collect();

    // A small room: a few early reflections, darker than the direct sound.
    let mut room = Bq::new(b'l', 4200.0, 0.707);
    let taps = [(0.0053, 0.20), (0.0097, 0.14), (0.0141, 0.09), (0.0230, 0.05)];
    let fade = (RATE as f32 * 0.012) as usize;
    let wet: Vec<f32> = (0..n)
        .map(|i| {
            let r: f32 = taps
                .iter()
                .map(|&(d, g)| {
                    let k = (d * RATE as f32) as usize;
                    if i >= k { dry[i - k] * g } else { 0.0 }
                })
                .sum();
            let tail = if i + fade > n { (n - i) as f32 / fade as f32 } else { 1.0 };
            (dry[i] + room.run(r)) * tail
        })
        .collect();

    let peak = wet.iter().fold(0.0f32, |m, x| m.max(x.abs())).max(1e-6);
    wet.iter().map(|x| (x * PEAK / peak * 32767.0) as i16).collect()
}

fn encode(pcm: &[i16]) -> Vec<u8> {
    let data = (pcm.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&RATE.to_le_bytes());
    v.extend_from_slice(&(RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data.to_le_bytes());
    for s in pcm {
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}

fn wav() -> &'static [u8] {
    WAV.get_or_init(|| encode(&samples()))
}

/// Plays the shutter on its own short-lived thread, so the capture path never waits on the audio
/// device. A new capture during playback restarts it (PlaySound plays one sound per process).
pub fn shutter() {
    std::thread::spawn(|| unsafe {
        let _ = PlaySoundW(PCWSTR(wav().as_ptr() as *const u16), None, SND_MEMORY | SND_NODEFAULT | SND_SYNC);
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn shutter_is_finite_and_at_level() {
        let pcm = super::samples();
        let peak = pcm.iter().map(|s| (*s as i32).abs()).max().unwrap();
        assert!((8600..=8840).contains(&peak), "peak {peak}");
        assert!(pcm.last().unwrap().abs() < 50);
        if let Ok(p) = std::env::var("SCREENCUT_WAV_OUT") {
            std::fs::write(p, super::encode(&pcm)).unwrap();
        }
    }
}
