# OpenXR session bring-up on Windows

This stage exercises headset discovery and session lifetime. The desktop continues
to draw the apartment. The headset receives frames with zero composition layers
until the stereo renderer is added. A blank headset at this stage is expected.

## Build and run

Use the Windows MSVC toolchain with CMake on PATH for the static OpenXR loader.
The runtime is supplied by the user's PC VR software. The ordinary desktop build
does not depend on OpenXR.

```powershell
cargo run --locked --profile room-dev --features vr --bin openanimates-desktop
```

Enter the apartment and press F9 once. Check stderr for OpenXR session state
changes. Press F9 again to request exit. To attempt startup automatically on
entering the room, set `OPENANIMATES_VR=1` for the process. A failed attempt
leaves desktop controls available. Press F9 to retry after connecting a headset.

In this Windows build, F9 is reserved for XR inside the apartment. The existing
voice shortcut remains available outside the apartment and in normal desktop
builds. Right Alt still follows the voice settings.

## Regression checks

- Run `cargo test --locked --profile room-dev --features desktop --lib` and
  repeat with `--features vr` on Windows. The desktop dependency tree should
  contain no OpenXR packages.
- Start with VR off. Enter and leave the room without a headset. No OpenXR
  runtime should be contacted.
- With an unavailable runtime, try startup and F9. Verify one error per attempt
  and continued desktop interaction.
- With a headset, check READY and running frames, then F9 and STOPPING.
  Reconnect, leave the room, and close the app with a session active.
  Test runtime loss separately. A temporary loss of focus is not a session loss.
- Check desktop and room-dev on Linux without VR.
