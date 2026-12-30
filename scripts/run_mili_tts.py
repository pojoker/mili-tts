"""Batch CPU synthesis helper for kevinzhow/mili-tts using the native Rust GGUF CLI (mili_cli).

Includes mili-tts-tailored Chinese text normalization for natural long-sentence pacing:
  - Uses lightweight `、` (#2 prosodic micro-pause) instead of heavy commas `,` (~0.45s breath pause)
    for hyphens/dashes inside compound terms.
  - Reads ID/code digits individually (`员工号`/`工号`/`编号`/`账号`/`卡号`/`代码`).
  - Fixes common banking polyphone phrases (`为我行`/`非我行`/`在我行` -> `行` read as háng).
  - Calls `mili_cli` with `--max-chars 100 --pause 0.0` for smooth multi-sentence flow.
"""

from __future__ import annotations

import argparse
import re
import subprocess
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_MILI_BIN = REPO_ROOT / "mili_cli" / "target" / "release" / "mili_cli"
DEFAULT_WEIGHTS_DIR = REPO_ROOT / "weights"
DEFAULT_OUT_DIR = REPO_ROOT / "outputs"

DIGIT_TO_ZH = {
    "0": "零",
    "1": "一",
    "2": "二",
    "3": "三",
    "4": "四",
    "5": "五",
    "6": "六",
    "7": "七",
    "8": "八",
    "9": "九",
}

VOICES = [
    ("suqing", "female", "mili-tts-zh/mili-tts-zh-suqing-q8_0.gguf"),
    ("linxi", "female", "mili-tts-zh/mili-tts-zh-linxi-q8_0.gguf"),
    ("luchuan", "male", "mili-tts-zh/mili-tts-zh-luchuan-q8_0.gguf"),
]

SAMPLE_TEXT = (
    "您好，欢迎使用本地轻量级中文语音合成引擎。"
    "本示例演示编号 2026001 的金融产品说明——"
    "人民币-每月派息基金为我行代销产品，请在我行官方渠道查询详情。"
)


def _digits_to_zh(match: re.Match[str]) -> str:
    prefix, digits = match.group(1), match.group(2)
    return prefix + "".join(DIGIT_TO_ZH[d] for d in digits)


def prepare_for_mili_tts(raw_text: str) -> str:
    """mili-tts-tailored text normalization avoiding excessive heavy commas.

    In mili-tts:
      - `,` produces a full ~0.45s breath pause.
      - `、` produces a lightweight `#2` prosodic micro-pause without heavy breathing.
    """
    s = re.sub(r"\s*\n\s*", "", raw_text).strip()
    s = s.replace("**", "")

    # Read ID/code numbers digit-by-digit
    s = re.sub(r"(员工号|工号|编号|账号|卡号|代码)\s*([0-9]+)", _digits_to_zh, s)

    # Replace dashes/hyphens with lightweight '、' (#2 micro-pause) instead of heavy commas
    s = re.sub(r"\s*[-—–]+\s*", "、", s)

    # Lock common banking polyphone phrases ('行' -> háng)
    s = s.replace("为我行", "维我航")
    s = s.replace("非我行", "非我航")
    s = s.replace("在我行", "在我航")

    # Clean up redundant spaces and pauses
    s = re.sub(r"[ ]{2,}", " ", s)
    s = re.sub(r"、{2,}", "、", s)
    return s.strip()


def wav_to_mp3(wav_path: Path, mp3_path: Path) -> None:
    subprocess.run(
        [
            "ffmpeg",
            "-y",
            "-i",
            str(wav_path),
            "-codec:a",
            "libmp3lame",
            "-b:a",
            "192k",
            str(mp3_path),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Batch synthesize Mandarin speech via mili_cli.")
    parser.add_argument("--text", type=str, default=None, help="Input Mandarin text to synthesize.")
    parser.add_argument("--text-file", type=Path, default=None, help="Path to a UTF-8 text file.")
    parser.add_argument("--mili-bin", type=Path, default=DEFAULT_MILI_BIN, help="Path to mili_cli binary.")
    parser.add_argument("--weights-dir", type=Path, default=DEFAULT_WEIGHTS_DIR, help="Path to weights/ directory.")
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR, help="Output directory.")
    parser.add_argument("--speed", type=float, default=1.0, help="Speech speed multiplier.")
    parser.add_argument("--max-chars", type=int, default=100, help="Max characters per sentence chunk.")
    parser.add_argument("--pause", type=float, default=0.0, help="Extra inter-sentence silence in seconds.")
    parser.add_argument("--mp3", action="store_true", help="Convert output WAV to 192k MP3 via ffmpeg.")
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    if args.text_file is not None:
        raw_text = args.text_file.read_text(encoding="utf-8")
    elif args.text is not None:
        raw_text = args.text
    else:
        raw_text = SAMPLE_TEXT

    args.out_dir.mkdir(parents=True, exist_ok=True)
    text = prepare_for_mili_tts(raw_text)
    print("mili-tts normalized input text:\n", text, "\n")

    yomi_gguf = args.weights_dir / "mili-yomi-zh" / "mili-yomi-zh-q8_0.gguf"

    for voice_name, gender, gguf_rel in VOICES:
        wav_path = args.out_dir / f"mili_tts_{voice_name}_{gender}_{args.speed}x.wav"
        print(f"=== Synthesizing {voice_name} ({gender}) ===")
        res = subprocess.run(
            [
                str(args.mili_bin),
                "--yomi",
                str(yomi_gguf),
                "--voice",
                str(args.weights_dir / gguf_rel),
                "--text",
                text,
                "--out",
                str(wav_path),
                "--speed",
                str(args.speed),
                "--max-chars",
                str(args.max_chars),
                "--pause",
                str(args.pause),
            ],
            check=True,
            capture_output=True,
            text=True,
        )
        if voice_name == "suqing":
            print(res.stdout.strip())
        else:
            for line in res.stdout.splitlines():
                if line.startswith(("Loaded", "DONE")):
                    print(line)

        if args.mp3:
            mp3_path = wav_path.with_suffix(".mp3")
            wav_to_mp3(wav_path, mp3_path)
            wav_path.unlink()
            print(f"Saved MP3: {mp3_path}\n")
        else:
            print(f"Saved WAV: {wav_path}\n")


if __name__ == "__main__":
    main()
