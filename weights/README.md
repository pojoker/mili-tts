---
license: apache-2.0
language:
  - zh
tags:
  - text-to-speech
  - tts
  - mandarin
  - chinese
  - gguf
  - on-device
  - rust
  - chibi-tts
pipeline_tag: text-to-speech
---

# mili-tts

Pure Apache-2.0 on-device Mandarin Chinese text-to-speech weights (`zh-l1-1`, 24 kHz) and neural polyphone/prosody frontend weights (`mili-yomi-zh` v2), wire-compatible with [simulacra-inc/chibi-runtime](https://github.com/simulacra-inc/chibi-runtime) and [kevinzhow/mili-tts](https://github.com/kevinzhow/mili-tts).

All weights, base checkpoints, and replay data in this repository are licensed under the Apache License 2.0 for commercial and non-commercial use.

## Repository layout

```text
kevinzhow/mili-tts/
├── mili-tts-zh/
│   ├── mili-tts-zh-suqing-q8_0.gguf     # 4.82 MiB, dedicated single-voice female
│   ├── mili-tts-zh-suqing-q4_1.gguf     # 2.96 MiB, dedicated single-voice female
│   ├── mili-tts-zh-suqing-f16.gguf      # 8.81 MiB, reference F16 female
│   ├── mili-tts-zh-linxi-q8_0.gguf      # 4.82 MiB, dedicated single-voice female
│   ├── mili-tts-zh-linxi-q4_1.gguf      # 2.96 MiB, dedicated single-voice female
│   ├── mili-tts-zh-linxi-f16.gguf       # 8.81 MiB, reference F16 female
│   ├── mili-tts-zh-luchuan-q8_0.gguf    # 4.82 MiB, dedicated single-voice male
│   ├── mili-tts-zh-luchuan-q4_1.gguf    # 2.96 MiB, dedicated single-voice male
│   ├── mili-tts-zh-luchuan-f16.gguf     # 8.81 MiB, reference F16 male
│   ├── mili-tts-zh-duo-q8_0.gguf        # 4.82 MiB, legacy v1 bundled suqing + luchuan
│   ├── mili-tts-zh-duo-q4_1.gguf        # 2.96 MiB, legacy v1 bundled suqing + luchuan
│   └── mili-tts-zh-duo-f16.gguf         # 8.81 MiB, legacy v1 bundled suqing + luchuan
├── mili-yomi-zh/
│   ├── mili-yomi-zh-q8_0.gguf           # 2.86 MiB, v2 neural polyphone + prosody frontend
│   └── mili-yomi-zh-q4_1.gguf           # 1.88 MiB, v2 neural polyphone + prosody frontend
└── base/
    ├── last.pt                          # 165-speaker Apache-2.0 AISHELL-3 base training state
    ├── model/                           # config.json + model.safetensors
    └── replay/                          # manifest.jsonl + wav24/ (1,155 clips, 165 speakers)
```

## Voices

Each standalone voice allocates the full 4.5M-parameter acoustic network to a single speaker, trained from the 165-speaker Apache-2.0 AISHELL-3 base:

- **`linxi`** (林溪, female): Crisp, expressive Mandarin female narrator voice synthesized via Apache-2.0 `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign` and `Qwen/Qwen3-TTS-12Hz-1.7B-Base`.
- **`suqing`** (苏晴, female): Warm, natural Mandarin female voice synthesized via Apache-2.0 `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign` and `Qwen/Qwen3-TTS-12Hz-1.7B-Base`.
- **`luchuan`** (陆川, male): Steady, clear Mandarin male voice synthesized via Apache-2.0 `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign` and `Qwen/Qwen3-TTS-12Hz-1.7B-Base`.

Choose `Q8_0` (`4.82 MiB` acoustic, `2.86 MiB` yomi; `28.8–30.5x RT` synth on 1 core, `~78.4 MiB` peak RSS) for native desktop, server, mobile CPUs, and WebAssembly (`wasm32` `relaxed-simd`), `Q4_1` (`2.96 MiB` acoustic, `1.88 MiB` yomi) for ultra-compact bundles, and `F16` (`8.81 MiB`) as unquantized reference weights.

## Benchmarks

### Neural polyphone and prosody frontend (`mili-yomi-zh` v2)

| Variant | Size | CPP `test.sent` (`10,254`) | `AISHELL-3/test` | Py-vs-Rust parity |
|---|---:|---:|---:|---:|
| `mili-yomi-zh-q8_0.gguf` | `2.86 MiB` | `98.55%` | `93.00%` | `100%` |
| `mili-yomi-zh-q4_1.gguf` | `1.88 MiB` | `98.53%` | `93.00%` | `100%` |

### Official `Seed-TTS-eval` Mandarin CER (end-to-end Rust `chibi-runtime` + `zh_frontend` + `mili-yomi-zh` v2)

| Voice | Quantization | Size | `test-zh` (2,020) Micro CER | `test-zh` Pinyin PER (tone / toneless) | `hardcase` (400) Micro CER | ECAPA sim (`test-zh` 200) | 1-core median RTF (synth / E2E) | Hygiene (NaN / clip / `<unk>`) |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `linxi` (female) | `Q8_0` | `4.82 MiB` | `1.493%` | `0.722% / 0.381%` | `6.578%` | `0.9910` (`100%` sep) | `0.0348` (`28.8x RT`) / `0.0359` (`27.9x RT`) | `0 / 0 / 0` |
| `suqing` (female) | `Q8_0` | `4.82 MiB` | `1.533%` | `0.738% / 0.381%` | `6.222%` | `0.9903` (`100%` sep) | `0.0345` (`29.0x RT`) / `0.0356` (`28.1x RT`) | `0 / 0 / 0` |
| `luchuan` (male) | `Q8_0` | `4.82 MiB` | `1.704%` | `0.873% / 0.457%` | `6.554%` | `0.9879` (`100%` sep) | `0.0328` (`30.5x RT`) / `0.0339` (`29.5x RT`) | `0 / 0 / 0` |

- **1-core CPU footprint (5-pass, `RAYON_NUM_THREADS=1`).** `Q8_0` loads in `0.7–0.9 ms` with `78.3–78.5 MiB` peak RSS (`28.8–30.5x RT` synth, `27.9–29.5x RT` E2E).
- **Audio hygiene.** Across all `7,522` real-Rust synthesized utterances (`2,508` `suqing`, `2,508` `linxi`, `2,506` `luchuan`), `0` errors, `0` NaN/Inf, `0` clipping (`> 0.999`), and `0` `<unk>` tokens were observed.

## Adding a new voice

The `base/` directory provides `last.pt`, `model/`, and a 165-speaker `replay/` kit (`1,155` clips at 24 kHz mono PCM16, `70.40` minutes, zero overlap with `m2_aishell3/test`, `CPP test.sent`, and `Seed-TTS-eval`) for running `mili-tts-zh add-voice` without catastrophic forgetting. See [kevinzhow/mili-tts](https://github.com/kevinzhow/mili-tts) for CLI usage.

## Attribution and license

- Code and weights: Apache License 2.0.
- Original upstream architecture: [n4ze3m/tiny-voca](https://github.com/n4ze3m/tiny-voca) (Apache-2.0, by Muhammed Nazeem), via [simulacra-inc/chibi-tts](https://github.com/simulacra-inc/chibi-tts) and [simulacra-inc/chibi-runtime](https://github.com/simulacra-inc/chibi-runtime) (MIT / Apache-2.0).
- Training corpora and tools: AISHELL-3 (OpenSLR SLR93, Apache-2.0), `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign` and `Qwen/Qwen3-TTS-12Hz-1.7B-Base` (Apache-2.0), `kakaobrain/g2pM` CPP (Apache-2.0), Wikipedia Chinese (CC-BY-SA-4.0), and Montreal Forced Aligner `mandarin_mfa` v3.0 (MIT).
