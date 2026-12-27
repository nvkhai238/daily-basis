#!/usr/bin/env python3
"""Download the focus tracks from YouTube and write the manifest the web app reads.

Usage: python3 scripts/download_music.py   (needs yt-dlp and ffmpeg)
To add a track, append its video id and title to TRACKS and run again.
YouTube sometimes answers 403; run again, finished files are not downloaded twice.
"""

import json
from pathlib import Path

import yt_dlp

TRACKS = {
    "nTtln5hekqw": "Solace",
    "ittj60VE6bU": "In This Moment",
    "mGpFFxNOiII": "Undertow",
    "Cl1mQMspnxU": "Slow Constellations",
    "90Ygn3I9k4Y": "Afternoon Light",
    "vBRV3OwG1UA": "Morning Terrace",
}
FRONTEND = Path(__file__).resolve().parent.parent / "frontend"
AUDIO_DIR = FRONTEND / "public" / "music"
MANIFEST = FRONTEND / "src" / "data" / "focusTracks.json"


def download(video_id: str) -> dict:
    options = {
        "format": "bestaudio[ext=m4a]",
        "outtmpl": str(AUDIO_DIR / "%(id)s.%(ext)s"),
        "quiet": True,
        "noprogress": True,
    }
    with yt_dlp.YoutubeDL(options) as ydl:
        url = f"https://www.youtube.com/watch?v={video_id}"
        info = ydl.extract_info(url, download=False)
        # The files are served by the app, so only accept redistributable tracks.
        if "Creative Commons" not in (info.get("license") or ""):
            raise SystemExit(f"{video_id}: not Creative Commons, refusing to download")
        ydl.process_ie_result(info, download=True)
    minutes, seconds = divmod(int(info["duration"]), 60)
    return {
        "title": TRACKS[video_id],
        "channel": f"{info['channel']} (CC BY)",
        "youtubeId": video_id,
        "durationLabel": f"{minutes}:{seconds:02}",
        "icon": "music_note",
        "src": f"/music/{video_id}.m4a",
    }


if __name__ == "__main__":
    AUDIO_DIR.mkdir(parents=True, exist_ok=True)
    MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    # One at a time: parallel downloads make YouTube answer 403 more often.
    tracks = [download(video_id) for video_id in TRACKS]
    MANIFEST.write_text(json.dumps(tracks, ensure_ascii=False, indent=2) + "\n")
    print(f"Saved {len(tracks)} tracks to {AUDIO_DIR}")
