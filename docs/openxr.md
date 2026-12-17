# OpenXR session bring-up on Windows

This stage exercises headset discovery, session lifetime and stereo presentation.
The desktop draws the apartment. The headset shows a stationary grid and
three colored cubes. Apartment rendering in the headset is a separate step.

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

## Stereo diagnostic

After F9, check stderr for `OpenXR: first stereo projection submitted`. This
indicates that the runtime accepted a frame with both eyes. The earlier
session-running notice can also follow an empty frame.

Look roughly forward at startup. The first valid eye pair sets the horizontal
origin and yaw. Looking straight up or down defers initial alignment. The
grid has one-metre lines and half-metre subdivisions. From left to right,
the orange, teal and blue cubes measure 0.5 m, 1 m and 1.5 m per side.
Lean sideways to check parallax and turn your head to check that the scene
stays fixed. Crouch to check the floor. STAGE uses the runtime floor. LOCAL
assumes an initial eye height of 1.65 m for this diagnostic. Recentring the
active reference space aligns the grid again at the announced change time.

Set `OPENANIMATES_XR_COLORS=1` before launch to run the earlier flat-color
test instead (blue left, amber right). Press F9 to stop and repeat to check
resource recreation.

- Camera matrices use the per-eye pose, including the runtime IPD, and an
  asymmetric OpenGL projection with near/far planes at 0.025 and 80 metres.
  Only rendering uses the tracking-to-world transform. The projection layer
  retains the original OpenXR views and reference space.
- Each eye uses a separate single-sample 2D color swapchain at its own
  recommended extent, with sRGB8 alpha preferred and RGBA8 as fallback.
- Both views use the same predicted display time and reference space as head
  tracking. The projection preserves each eye's runtime pose and asymmetric FOV.
- Each acquired image is waited on, attached to a worker-owned framebuffer,
  drawn, detached, flushed and released. OpenXR owns the textures.
  The acquired image index selects a texture. The array layer is always zero.
- Skipped frames, invalid views and failed draws submit no layers. A draw error
  ends the session after frame cleanup. The worker waits indefinitely for an
  acquired image because openxr 0.23 cannot distinguish timeout from success
  through its safe wait_image wrapper.

## Head tracking

The session worker locates VIEW at the frame's predicted display time when
the runtime requests rendering. STAGE reports metres relative to the floor.
LOCAL is the fallback when STAGE is unsupported. Its Y coordinate is relative
to the local origin and cannot be used directly as player height.

For a headset check, set `$env:OPENANIMATES_XR_TRACE_HEAD = "1"` before
launch. Enter the room, press F9 and watch stderr while turning, leaning
and crouching. Samples appear at most once per second on renderable frames.
Position uses metres (+Y up, -Z forward). Orientation is a quaternion (xyzw).
A valid inferred pose has `tracked: false`. Incomplete or invalid poses print
`None`. No pose is retained between frames or applied to the desktop camera.
Remove the setting with `Remove-Item Env:OPENANIMATES_XR_TRACE_HEAD`.

## Session ownership

One worker owns the OpenXR instance, session and a private hidden WGL window.
It never borrows the desktop context. The first successful frame confirms
startup. Before READY the worker sleeps up to 32 ms between polls and wakes
on commands. F9 or leaving the room cancels startup or requests exit once.
During shutdown the worker continues submitting frames until STOPPING, then
ends the session. Closing the application requests immediate teardown.

The connection budget is 30 seconds and the graceful exit budget is 2 seconds.
These limits cannot interrupt a blocked native call. The desktop stays usable
and prevents another worker from starting until the previous one finishes.
If the runtime never returns, restart the application to retry XR.

## Regression checks

- Run `cargo test --locked --profile room-dev --features vr --test openxr -- --include-ignored`
  on Windows with an OpenGL driver. This includes real WGL recreation and
  texture readback tests. They do not require a headset or a running XR runtime.
  For portable protocol tests alone, run
  `rustc --edition 2021 --test tests/openxr.rs -o target/xr-tests.exe`
  and execute the resulting binary.
- Check that `cargo tree --locked --features desktop` contains no OpenXR packages.
- Start with VR off. Enter and leave the room without a headset. No OpenXR
  runtime should be contacted.
- With an unavailable runtime, try startup and F9. Verify one error per attempt
  and continued desktop interaction.
- With a headset, check READY and running frames, then F9 and STOPPING.
  Reconnect, leave the room, and close the app with a session active.
  Test runtime loss separately. A temporary loss of focus is not a session loss.
- Check desktop and room-dev on Linux without VR.
