# Game Room development

[Русское руководство](room-dev.ru.md)

The `game-room` branch adds a first-person room to the desktop app. The scene, textures, shaders, interaction scripts and Blender source are included. You can work on the room without a music account, a sound library, a particular window manager or an AI backend.

## Run from source

Follow the [desktop prerequisites](../README.md#prerequisites). From the repository root, run

```sh
git switch game-room
cargo run --locked --profile room-dev --features room-dev --bin openanimates-desktop
```

Right-click the companion and choose **Window Mode → Game Mode**. Use **WASD** and the mouse to move and look around. Press **E** on an object to use it or open its action wheel. Click a sector or release **E** over it. **Space** jumps or gets you up from a seat or bed. Hold the left mouse button near the companion and move across the top of the head to try a stroke. Right-click to return to the window mode menu.

## Edit while playing

The development build watches [src/desktop/game](../src/desktop/game/) while Game Mode is active. Set `OPENANIMATES_ROOM_DIR` to use another directory with the same layout. **F5** forces a reload. If an edit fails to load, the last valid scene stays active. Rust changes still require a rebuild. The regular `desktop` build embeds the room at compile time.

| What to change | Where to start |
| --- | --- |
| Time of day, lights and movement | In [room.json](../src/desktop/game/room.json), set `hour` to `12` for noon, `2` for night or `null` for local time. |
| Action timing and audio cues | In [actions/mug.json](../src/desktop/game/actions/mug.json), each step gives a motion and duration in seconds. Each sound pairs an offset within the step with a WAV key. Reopen the wheel after editing. |
| Materials and lighting | Edit `room.vert`, `room.frag` or the three PNG atlases in `assets/`. |
| Meshes and baked occlusion | Edit [tools/apartment](../tools/apartment/). The generator below replaces `assets/studio.glb`. Keep moving part names in sync with [interior.rs](../src/desktop/game/interior.rs). |

```sh
blender -b --factory-startup --python-exit-code 1 --python tools/apartment/model.py
```

## Optional integrations

* **Sound effects.** Set `OPENANIMATES_AUDIO_DIR` to a directory of your own WAV files, or place an `audio` folder next to the executable. For example, `Footstep_01.wav` and `Footstep_02.wav` supply two takes for walking. Press **F5** to rescan. Commercial recordings are excluded.
* **Speaker.** Choose local tracks or use the KISA catalog. The catalog contains playlist metadata. Streaming fetches cover art and audio from [KISA](https://music.deploychan.webcam/).
* **Monitors.** Use **E** on the PC tower, then select screen sharing on a virtual monitor. On Linux the chooser uses the desktop ScreenCast portal, PipeWire, Python 3, PyGObject and GStreamer with `pipewiresrc`. Pick a window or display that excludes the game. On macOS the capture backend uses ScreenCaptureKit and requires screen recording permission. Screen sharing and control are separate actions.
* **PC control is experimental.** It hands the pointer to the real desktop. Automatic placement depends on the compositor and the geometry supplied by the capture backend. Return using the on-screen button. ShojiWM can handle the optional `game` mode hint to place portal dialogs above the fullscreen window and hide the dock on its output. Window manager configuration is external to this repository.
