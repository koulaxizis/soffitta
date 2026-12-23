# The Soffitta presentation video (30 s)

Made by code from the tools' real windows, as approved by Chris on 2026-12-23 (storyboard in the project thread).
Needs Node with Playwright (Chromium), Python 3 with NumPy, and FFmpeg. Everything is written to `tools/video/work/` (not kept in git).

1. `node tools/video/prep.js`: the Shutdown timer and Junk cleaner screens before and after the clicks, the click targets (`targets.json`), and copies of the card pictures from `shots/`.
2. `python3 tools/video/music.py`: the quiet 96 BPM loop (`music.wav`), synthesised here.
3. `node tools/video/rec.js el h`, `en h`, `el v`, `en v`: the four silent videos (16:9 and 9:16).
4. Add the music and put the result on the site:

        cd tools/video/work
        ffmpeg -i music.wav -af loudnorm=I=-18:TP=-1.5:LRA=11 -ar 48000 -c:a aac -b:a 160k music.m4a
        ffmpeg -i soffitta-16x9-el-silent.mp4 -i music.m4a -c copy -shortest -movflags +faststart ../../../video/soffitta-16x9-el.mp4

The scenes, their timing and texts are in `film.html` (`render(t)`): every text stays at least 0.055 s per character + 1.2 s and leaves before each dissolve.
