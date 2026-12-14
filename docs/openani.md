# OpenANI-1 Local Motion Producer

OpenANI-1 is a real-time local motion and 52-channel ARKit facial animation model for humanoid 3D avatars (VRM / GLB). Model weights are hosted at [howdeploy/OpenANI-1](https://huggingface.co/howdeploy/OpenANI-1) and downloaded automatically on first launch by `models/openani-1/openani_producer.py`.

See [models/openani-1/README.md](../models/openani-1/README.md) for architecture details and full RTX 4060 / CPU benchmarks.

## Enabling in Desktop

In **Настройки → Сцена → OpenANI-1 · локальные движения**, select a trusted program, enter each argument separately and click **Запустить OpenANI-1**. Enable **Запускать автоматически** (`openani_auto_start` in the agent profile) to start with the active humanoid at launch and after an avatar asset change.

A full argument equal to `{avatar}` is replaced with the active model path. For example:

```json
{"openani":{"program":"/absolute/path/to/producer","args":["--avatar","{avatar}"]}}
```

The program runs with the current user's OS permissions. Avatar packages cannot configure executables. This interface is available in native desktop builds on mapped GLB/VRM skeletons.

## Wire Protocol (NDJSON over stdio)

The host starts the executable directly and exchanges UTF-8 JSON lines over stdin and stdout. It forwards a limited set of OS runtime, library path, locale, temporary directory, Hugging Face (`OPENANI_HF_REPO`, `HF_TOKEN`, `HF_ENDPOINT`), and GPU selection variables. Supply producer-specific settings through its own arguments. Answer each request with one newline-terminated line of at most 16 KiB and reserve stdout for the protocol.

```jsonl
{"type":"init","version":1,"bones":["hips","leftUpperArm"]}
{"type":"ready","version":1}
{"type":"sample","time_ms":250,"state":{"pose":"Front","activity":"Idle","reaction":"Neutral","contact":null}}
{"type":"pose","time_ms":250,"rotations":{"leftUpperArm":[0,0,0.258819,0.965926]}}
{"type":"stop"}
```

- `bones` lists supported semantic joints on the current avatar.
- Timestamps are integer milliseconds since readiness; echo the requested timestamp exactly.
- Unit quaternions use `[x, y, z, w]` in a canonical rest basis (+X anatomical left, +Y up, +Z toward the viewer). For a joint with canonical world rest rotation `B`, the local rotation becomes `restLocal * inverse(B) * delta * B`.
- The desktop uses streamed rotations for the upper body. The host places the pelvis and feet for standing and steps, layers pointer reactions and speech onto the pose, and solves contact before skinning. Dances use their own tracks.

### Garment Collision Profile & Standing Arms

A producer can advertise `"garment_profile": true` in its `ready` message. Each sample then includes `state.garment`, the visible skirt outline in metres relative to the hips:
- 18 bands, 4 cm tall, starting 64 cm below the hips.
- Each row contains `[minX, maxX, minZ, maxZ]` followed by four diagonal maxima (`+X+Z`, `+X-Z`, `-X+Z`, `-X-Z`) on unit axes (+X points to the character's right). An empty band has `minX > maxX`.

When the host requests `state.standing_arms`, a producer may return `"standing_arms": true` in the pose. The host then applies shoulder, upper arm, forearm, and wrist rotations relative to the standing pose for the current outfit.

The host checks skirt clearance for both rotation conventions before solving hand contacts. The local solver can widen the profile using the last simulated skirt surface. The producer receives the stable profile of the visible outfit.

### Motion presets and gestures

Advertise `"motion_context": true` in `ready` to receive `state.motion_preset`. The bundled producer uses style 54 for `calm`, alternates between 18 and 41 every 24 seconds for `lively`, and uses 41 for `weight-shift`. An explicit `--style` pins the style. Preset gains and smoothing still apply.

With `motion_context` enabled, `state.back_gesture` describes a touch (`press`, `stroke` or `slap`) and `state.back_side` gives the character's side (`left` or `right`). Both fields are null when there is no such touch.

Two optional pose fields default to zero and false. A signed `support` in [−1, 1] contributes to planted weight transfer. Set `hem_contact` to true during intentional hem contact to suspend skirt clearance. General greeting and affection reactions cycle through supported variants. Explicit gesture commands keep the requested clip.

A producer that advertises `"room_context": true` in `ready` receives `state.room = true` during game mode. The bundled producer returns a `room_idle` weight in [0, 1] that fades during speech and scheduled gestures. In pauses, the host relaxes low arms within the current clothing clearance and animates available expression channels. Planted weight shifts fade in after the last step. Their strength follows the idle preset and amplitude. Room navigation, turns, footsteps and drink service are controlled by the game.

With `weight-shift`, the bundled producer also sends `room_idle` on the desktop and in portrait mode. Playback targets a one-frame reserve (about 33 ms at 30 Hz) and interpolates joint rotations, face weights and support at the same timestamp. Speech and gestures reduce the step and pelvis shift without switching the sway rhythm. The producer uses the last two poses to smooth changes in joint velocity when it regenerates upcoming motion.

### Timing & Lifecycle

The host holds one in-flight request and the latest pending sample. Startup allows 60 seconds and each sample allows 15 seconds. The desktop accepts replies received within the past 4 seconds and holds the last displayed base during longer delays. On stop it sends `{"type":"stop"}`, closes stdin, and reaps the process. Producers should exit promptly on stop or EOF.

## Diagnostics (`probe-openani`)

The diagnostic CLI uses the profile's motion settings and the same stance calculation as the app. It advances the stance at the requested timestamps and bypasses the playback buffer. If the program path is empty, the CLI looks for the bundled producer. Use `--baseline` to skip the producer.

To check playback timing in the app, start a wave or a heart gesture as the weight shifts to either foot. Start speech mid-gesture and watch the shoulders, wrists and feet as the avatar returns to idle.

```sh
openanimates probe-openani character.vrm --profile agent.json --times-ms 0,250,500
openanimates probe-openani character.vrm --profile agent.json --times-ms 0,250,500 --baseline
```

Add `--hold left-hand X Y Z` (or another hand/foot in normalized avatar coordinates) or `--dance` to check precedence. Output includes offered bones, `frames`, and an `after_stop` snapshot at the last timestamp.
