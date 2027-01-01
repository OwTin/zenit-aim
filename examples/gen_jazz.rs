use std::f32::consts::TAU;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

fn write_wav(path: &Path, sample_rate: u32, mono_samples: &[i16]) {
    let mut f = File::create(path).unwrap();
    // Write Stereo 16-bit PCM WAV for universal rodio & Windows WASAPI/winmm compatibility
    let audio_format: u16 = 1; // 1 = PCM
    let channels: u16 = 2;
    let data_len = (mono_samples.len() * 4) as u32;
    let file_len = 36 + data_len;
    f.write_all(b"RIFF").unwrap();
    f.write_all(&file_len.to_le_bytes()).unwrap();
    f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap(); // Subchunk1Size = 16 (PCM)
    f.write_all(&audio_format.to_le_bytes()).unwrap(); // AudioFormat = 1 (PCM)
    f.write_all(&channels.to_le_bytes()).unwrap(); // NumChannels = 2
    f.write_all(&sample_rate.to_le_bytes()).unwrap();
    f.write_all(&(sample_rate * 4).to_le_bytes()).unwrap();
    f.write_all(&4u16.to_le_bytes()).unwrap();
    f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap();
    f.write_all(&data_len.to_le_bytes()).unwrap();
    for &s in mono_samples {
        let bytes = s.to_le_bytes();
        f.write_all(&bytes).unwrap();
        f.write_all(&bytes).unwrap();
    }
}

fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0f32.powf((midi - 69.0) / 12.0)
}

// Warm Rhodes electric piano + soft vibraphone tone
fn rhodes_sample(t: f32, freq: f32) -> f32 {
    let env = (-t * 1.45).exp() * (1.0 - (-t * 45.0).exp());
    let f1 = (TAU * freq * t).sin();
    let f2 = 0.25 * (TAU * freq * 2.0 * t).sin() * (-t * 4.0).exp();
    let f3 = 0.08 * (TAU * freq * 3.0 * t).sin() * (-t * 7.0).exp();
    (f1 + f2 + f3) * env
}

fn bass_sample(t: f32, freq: f32) -> f32 {
    let env = (-t * 2.8).exp() * (1.0 - (-t * 60.0).exp());
    ((TAU * freq * t).sin() + 0.3 * (TAU * freq * 2.0 * t).sin()) * env
}

fn render_track(chords: &[(f32, [f32; 4])], melody: &[f32], beat_sec: f32) -> Vec<i16> {
    let sr = 44100u32;
    let total_beats = chords.len() * 4;
    let dur = total_beats as f32 * beat_sec;
    let n = (dur * sr as f32) as usize;
    let mut buf = vec![0.0f32; n];

    for (bar_idx, &(bass_midi, chord)) in chords.iter().enumerate() {
        let bar_start = bar_idx as f32 * 4.0 * beat_sec;
        // Soft chord hit at beat 0 & gentle comping at beat 2.5
        for &offset_beats in &[0.0f32, 2.5f32] {
            let start_t = bar_start + offset_beats * beat_sec;
            let start_i = (start_t * sr as f32) as usize;
            let len_i = ((2.8 * beat_sec) * sr as f32) as usize;
            let gain = if offset_beats == 0.0 { 0.42 } else { 0.28 };
            for i in 0..len_i {
                if start_i + i >= n { break; }
                let lt = i as f32 / sr as f32;
                let mut sum = 0.0;
                for &m in &chord {
                    sum += rhodes_sample(lt, midi_to_hz(m));
                }
                buf[start_i + i] += sum * gain;
            }
        }

        // Walking bass on beats 0 and 2
        for (b_step, &b_off) in [0.0f32, 2.0f32].iter().enumerate() {
            let start_t = bar_start + b_off * beat_sec;
            let start_i = (start_t * sr as f32) as usize;
            let len_i = ((1.9 * beat_sec) * sr as f32) as usize;
            let note = if b_step == 0 { bass_midi } else { bass_midi + 7.0 };
            for i in 0..len_i {
                if start_i + i >= n { break; }
                let lt = i as f32 / sr as f32;
                buf[start_i + i] += bass_sample(lt, midi_to_hz(note)) * 0.45;
            }
        }

        // Gentle melody note per 2 beats
        for m_step in 0..2 {
            let m_idx = (bar_idx * 2 + m_step) % melody.len();
            let note = melody[m_idx];
            if note > 0.0 {
                let start_t = bar_start + (m_step as f32 * 2.0) * beat_sec;
                let start_i = (start_t * sr as f32) as usize;
                let len_i = ((2.2 * beat_sec) * sr as f32) as usize;
                for i in 0..len_i {
                    if start_i + i >= n { break; }
                    let lt = i as f32 / sr as f32;
                    buf[start_i + i] += rhodes_sample(lt, midi_to_hz(note)) * 0.48;
                }
            }
        }
    }

    // Smooth fade-in/out at loop boundaries (0.15s) to prevent any click
    let fade = (0.15 * sr as f32) as usize;
    for i in 0..fade.min(n) {
        let g = i as f32 / fade as f32;
        buf[i] *= g;
        buf[n - 1 - i] *= g;
    }

    buf.iter()
        .map(|&v| (v.clamp(-0.95, 0.95) * 32767.0) as i16)
        .collect()
}

fn main() {
    fs::create_dir_all("assets").unwrap();

    // Track 1: Fly Me to the Moon inspired (Am7 -> Dm7 -> G7 -> Cmaj7 -> Fmaj7 -> Bm7b5 -> E7 -> Am7)
    let t1_chords = [
        (45.0, [57.0, 60.0, 64.0, 67.0]), // Am7
        (50.0, [53.0, 57.0, 60.0, 64.0]), // Dm7
        (43.0, [55.0, 59.0, 62.0, 65.0]), // G7
        (48.0, [52.0, 55.0, 59.0, 64.0]), // Cmaj7
        (41.0, [53.0, 57.0, 60.0, 64.0]), // Fmaj7
        (47.0, [53.0, 57.0, 59.0, 62.0]), // Bm7b5
        (40.0, [52.0, 56.0, 59.0, 62.0]), // E7
        (45.0, [57.0, 60.0, 64.0, 67.0]), // Am7
    ];
    let t1_mel = [72.0, 71.0, 69.0, 67.0, 65.0, 67.0, 69.0, 72.0, 71.0, 69.0, 67.0, 65.0, 64.0, 62.0, 64.0, 69.0];
    write_wav(Path::new("assets/jazz1.wav"), 44100, &render_track(&t1_chords, &t1_mel, 0.56));

    // Track 2: Bossa Nocturna
    let t2_chords = [
        (41.0, [53.0, 57.0, 60.0, 64.0]),
        (43.0, [55.0, 59.0, 62.0, 64.0]),
        (40.0, [52.0, 55.0, 59.0, 62.0]),
        (45.0, [57.0, 60.0, 64.0, 67.0]),
        (50.0, [53.0, 57.0, 60.0, 64.0]),
        (43.0, [55.0, 59.0, 62.0, 65.0]),
        (48.0, [52.0, 55.0, 59.0, 64.0]),
        (48.0, [52.0, 55.0, 59.0, 64.0]),
    ];
    let t2_mel = [69.0, 72.0, 74.0, 71.0, 67.0, 71.0, 72.0, 69.0, 65.0, 69.0, 71.0, 67.0, 64.0, 67.0, 71.0, 72.0];
    write_wav(Path::new("assets/jazz2.wav"), 44100, &render_track(&t2_chords, &t2_mel, 0.60));

    // Track 3: Terciopelo Azul
    let t3_chords = [
        (50.0, [53.0, 57.0, 60.0, 64.0]),
        (43.0, [55.0, 59.0, 64.0, 65.0]),
        (48.0, [52.0, 55.0, 59.0, 62.0]),
        (45.0, [55.0, 61.0, 64.0, 67.0]),
    ];
    let t3_mel = [74.0, 72.0, 71.0, 69.0, 67.0, 71.0, 72.0, 69.0];
    write_wav(Path::new("assets/jazz3.wav"), 44100, &render_track(&t3_chords, &t3_mel, 0.65));

    // Track 4: Brisa de Medianoche
    let t4_chords = [
        (48.0, [52.0, 55.0, 59.0, 64.0]),
        (45.0, [55.0, 61.0, 64.0, 67.0]),
        (50.0, [53.0, 57.0, 60.0, 64.0]),
        (43.0, [55.0, 59.0, 62.0, 65.0]),
    ];
    let t4_mel = [76.0, 74.0, 72.0, 69.0, 72.0, 71.0, 69.0, 67.0];
    write_wav(Path::new("assets/jazz4.wav"), 44100, &render_track(&t4_chords, &t4_mel, 0.62));

    // 4 crisp, clearly audible hit-marker / tracking feedback sounds (~120ms each)
    let sr = 44100usize;
    let h_len = (0.12 * sr as f32) as usize;

    // 1. Click (crisp mechanical tick)
    let hit1: Vec<i16> = (0..h_len)
        .map(|i| {
            let t = i as f32 / sr as f32;
            let v = (TAU * 1200.0 * t).sin() * (-t * 32.0).exp() * 0.92;
            (v * 32767.0) as i16
        })
        .collect();
    write_wav(Path::new("assets/hit1.wav"), 44100, &hit1);

    // 2. Cristal (bright KovaaK's-style bell ding)
    let hit2: Vec<i16> = (0..h_len)
        .map(|i| {
            let t = i as f32 / sr as f32;
            let v = ((TAU * 1950.0 * t).sin() + 0.5 * (TAU * 2925.0 * t).sin()) * (-t * 24.0).exp() * 0.78;
            (v * 32767.0) as i16
        })
        .collect();
    write_wav(Path::new("assets/hit2.wav"), 44100, &hit2);

    // 3. Laser (crisp sci-fi chirp)
    let hit3: Vec<i16> = (0..h_len)
        .map(|i| {
            let t = i as f32 / sr as f32;
            let f = 1600.0 - t * 8000.0;
            let v = (TAU * f * t).sin() * (-t * 26.0).exp() * 0.85;
            (v * 32767.0) as i16
        })
        .collect();
    write_wav(Path::new("assets/hit3.wav"), 44100, &hit3);

    // 4. Bip (clean punchy pop)
    let hit4: Vec<i16> = (0..h_len)
        .map(|i| {
            let t = i as f32 / sr as f32;
            let v = (TAU * 880.0 * t).sin() * (-t * 28.0).exp() * 0.90;
            (v * 32767.0) as i16
        })
        .collect();
    write_wav(Path::new("assets/hit4.wav"), 44100, &hit4);

    println!("Generated 4 jazz tracks + 4 hit sounds in assets/");
}
