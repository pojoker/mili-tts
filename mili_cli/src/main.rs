use std::env;
use std::fs;
use std::io::Write;
use std::time::Instant;

use chibi_tts::model::{Model, Options};
use zh_frontend::symbols::symbol_id;
use zh_frontend::{MiliYomiZh, ZhFrontend};

const DEFAULT_MAX_CHARS: usize = 100;

fn write_wav_pcm16(path: &str, samples: &[f32], sample_rate: u32) -> Result<(), String> {
    let num_samples = samples.len();
    let data_bytes = (num_samples * 2) as u32;
    let file_bytes = 36 + data_bytes;

    let mut out = Vec::with_capacity((44 + data_bytes) as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&file_bytes.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let v = (clamped * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }

    let mut f = fs::File::create(path).map_err(|e| format!("create {path}: {e}"))?;
    f.write_all(&out).map_err(|e| format!("write {path}: {e}"))?;
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let mut yomi_path: Option<String> = None;
    let mut voice_path: Option<String> = None;
    let mut text: Option<String> = None;
    let mut out_wav: Option<String> = None;
    let mut speed: f32 = 1.0;
    let mut seed: u32 = 42;
    let mut pause_sec: f32 = 0.0;
    let mut max_chars: usize = DEFAULT_MAX_CHARS;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--yomi" => { i += 1; yomi_path = Some(args[i].clone()); }
            "--voice" => { i += 1; voice_path = Some(args[i].clone()); }
            "--text" => { i += 1; text = Some(args[i].clone()); }
            "--text-file" => { i += 1; text = Some(fs::read_to_string(&args[i]).map_err(|e| e.to_string())?); }
            "--out" => { i += 1; out_wav = Some(args[i].clone()); }
            "--speed" => { i += 1; speed = args[i].parse().map_err(|_| "invalid speed")?; }
            "--seed" => { i += 1; seed = args[i].parse().map_err(|_| "invalid seed")?; }
            "--pause" => { i += 1; pause_sec = args[i].parse().map_err(|_| "invalid pause")?; }
            "--max-chars" => { i += 1; max_chars = args[i].parse().map_err(|_| "invalid max-chars")?; }
            other => return Err(format!("unknown arg: {other}")),
        }
        i += 1;
    }

    let voice_path = voice_path.ok_or("missing --voice")?;
    let text = text.ok_or("missing --text or --text-file")?;
    let out_wav = out_wav.ok_or("missing --out")?;

    let t_load = Instant::now();
    let frontend = ZhFrontend::new();
    let yomi = match &yomi_path {
        Some(p) => {
            let bytes = fs::read(p).map_err(|e| format!("read yomi {p}: {e}"))?;
            Some(MiliYomiZh::from_bytes(&bytes).map_err(|e| format!("load yomi: {e}"))?)
        }
        None => None,
    };

    let voice_bytes: &'static [u8] = Box::leak(
        fs::read(&voice_path)
            .map_err(|e| format!("read voice {voice_path}: {e}"))?
            .into_boxed_slice(),
    );
    let gguf = chibi_core::gguf::read(voice_bytes).map_err(|e| format!("gguf read: {e}"))?;
    let model = Model::new(&gguf).map_err(|e| format!("model init: {e}"))?;
    let sr = model.config.sample_rate as u32;
    let load_ms = t_load.elapsed().as_secs_f64() * 1000.0;

    let t_front = Instant::now();
    let sentences = match &yomi {
        Some(y) => frontend.frontend_sentences_with_neural(&text, max_chars, y),
        None => frontend.frontend_sentences(&text, max_chars),
    };
    let front_ms = t_front.elapsed().as_secs_f64() * 1000.0;

    println!("Loaded in {load_ms:.1} ms | Frontend+Yomi in {front_ms:.1} ms | Sentences: {} (max_chars={max_chars}, pause={pause_sec}s)", sentences.len());
    for (idx, sent) in sentences.iter().enumerate() {
        let commas = sent.symbols.iter().filter(|s| s.as_str() == ",").count();
        let b2 = sent.symbols.iter().filter(|s| s.as_str() == "#2").count();
        println!("  [{:02}] (len={}, ','={}, '#2'={}) {}", idx + 1, sent.pinyin.len(), commas, b2, sent.pinyin.join(" "));
    }

    let t_synth = Instant::now();
    let mut full_audio: Vec<f32> = Vec::new();
    let pause_samples = (sr as f32 * pause_sec) as usize;
    let options = Options { voice: 0, speed, pitch_shift: 0.0, pitch_range: 1.0, seed };

    for (idx, sent) in sentences.iter().enumerate() {
        let ids: Vec<usize> = sent
            .symbols
            .iter()
            .map(|s| symbol_id(s).map(usize::from).ok_or_else(|| format!("unknown symbol: {s}")))
            .collect::<Result<Vec<_>, _>>()?;
        let tones: Vec<usize> = sent.tones.iter().map(|&t| usize::from(t)).collect();
        let out = model
            .synthesize::<String>(&ids, &tones, &options, None, None, Ok)
            .map_err(|e| format!("synth sentence {}: {e}", idx + 1))?;
        full_audio.extend_from_slice(&out.audio);
        if idx + 1 < sentences.len() && pause_samples > 0 {
            full_audio.extend(std::iter::repeat(0.0f32).take(pause_samples));
        }
    }
    let synth_s = t_synth.elapsed().as_secs_f64();
    let total_s = (front_ms / 1000.0) + synth_s;
    let audio_dur = full_audio.len() as f64 / sr as f64;

    write_wav_pcm16(&out_wav, &full_audio, sr)?;
    println!(
        "DONE: sr={sr}Hz, duration={audio_dur:.2}s, synth={synth_s:.3}s (total_with_frontend={total_s:.3}s, RTF={:.4}, {:.1}x realtime) -> {out_wav}",
        total_s / audio_dur,
        audio_dur / total_s
    );
    Ok(())
}
