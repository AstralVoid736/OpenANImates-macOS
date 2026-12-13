# Local interactions · v1

[Русский](interactions.ru.md) · [Room controls](room-dev.md) · [Copyable package](examples/interactions/quiet_nod/) · [Built-in scenes](../src/desktop/interactions/builtin.json)

## Install and try a scene

Copy the whole `quiet_nod` directory into the local interactions directory. The regular desktop build reads this directory on startup and on **F5**. Close menus and the TV remote before reloading. The development build also polls for changes about once a second. A running scene keeps its previous data until it ends.

| OS | Default parent directory |
| --- | --- |
| Linux | `$XDG_DATA_HOME/OpenANImates/interactions`, usually `~/.local/share/OpenANImates/interactions` |
| macOS | `~/Library/Application Support/OpenANImates/interactions` |
| Windows | `%LOCALAPPDATA%\OpenANImates\interactions` |

`OPENANIMATES_INTERACTION_PATH` accepts additional **absolute parent directories** separated by the OS path separator. Use `:` on Unix and `;` on Windows. To try the documentation example directly, point this variable at the absolute path to `docs/examples/interactions` before starting the game.

```text
interactions/
  quiet_nod/
    scene.json
    animations/
      nod.json
```

Stand facing the companion with a clear path between you. Press **E → Scenes → Quiet nod → Start**. The companion walks over, faces you and nods. Look around with the mouse. **E → Change phase → Nod** repeats the gesture. Change tempo or choose **Finish** to release the pose. **Space** cancels an approach, invitation or scene immediately. A seated player keeps their seat until the next Space. A companion on furniture still gets up through the supported motion. Hide the TV remote with **Esc** first if it has input focus.

With the wheel closed, **WASD** also dismisses a pending invitation. After acceptance, the player's stance stays fixed until exit. Mouse look remains available.

## Write scene.json

The [small example](examples/interactions/quiet_nod/scene.json) is a complete definition. `scene.json` includes its own metadata. A separate manifest, executable plug-in and empty subdirectories are unnecessary.

* Supply `version` 1, a unique `id`, `name` with both `ru` and `en`, `anchor`, an initial state ID in `start` and the `states` object. Use 1–40 lowercase ASCII letters, digits or underscores for IDs, phase keys and file stems. Titles can use up to 40 printable characters. Each phase can have its own localized `name`.
* `requires` lists essential humanoid bones. The catalog checks the current model, contact chains and motion channels. Optional unmapped channels are skipped. The game also checks that the resident is available for approach.
* `exit` names a finite release path. Built-in scenes use a fixed tempo. Set `"tempo":true` for speed controls from 0.5× to 2×. `"adults":true` requires the local **Both 18+ · start** confirmation. Adult-only scenes cannot use touch triggers or be shared with DSH, even through `OPENANIMATES_SHARED_INTERACTIONS`.
* A state can contain a Motion object under `clip` or a relative file name such as `"motion":"animations/nod.json"`. At least one phase must contain motion, contacts or a `crouch` or `kneel` stance.
* `duration` in seconds overrides clip duration. Each phase lasts 0.1–3600 s. Clip sampling, contact envelopes and sounds share normalized phase time. `blend` gives the crossfade in seconds, default 0.22. It can span half the phase with a clip or the entire phase without a clip. Author matching loop endpoints.
* Use one of `next` (automatic edge), `loop` (repeat), `hold` (freeze the last frame), or none (release and finish). `links` exposes up to 16 optional destinations through the wheel and DSH. Cycles may run indefinitely. An exit path cannot hold or loop. State changes sample the previous pose for the transition.
* `weight` scales the layer, `grip` curls fingers, `gaze` controls camera tracking. Values are 0–1. Head, neck, look and Humanoid tracks suppress automatic tracking by default. Allow some gaze when you want eye contact. Existing procedural idle, breathing, blinking, speech and secondary motion remain available.

### Placement

| Anchor | Start condition and reference |
| --- | --- |
| `player` | Both standing. Approach in front of the player at `distance` metres (default 0.72, range 0.32–2.5), with side alternatives. Origin at the player's hips. |
| `floor` | The companion turns in place unless `approach` selects a spot relative to the player. The origin is at floor level under the companion. |
| `chair` | Sit in the office chair. The companion approaches a free side of the current chair. |
| `bed` | Choose **Lie alone** first, then open Scenes on the bed. The companion takes the aisle side. |
| `sofa`, `sofa_lap` | Sit on the sofa. The companion takes a shoulder or reclines across the seat. The side depends on the player's position. |
| `bath` | Stand in the bathroom and use the tub. The companion approaches the rim, sits, clears it with both feet and lowers into the water. |
| `touch` | No menu. Select by `trigger` on a direct grab or touch. |

`required_space` gives the full X/Z footprint in metres for standing approaches. Furniture uses the apartment's existing approach slots and support poses. Furniture anchors are semantic placements for this apartment. New furniture types and arbitrary mesh collision need engine support. The chair follows its slide position.

With `"paired":true`, use the furniture wheel after **Lie down together** once both participants have settled. Supported anchors are `bed`, `sofa` and `bath`. In the tub, the companion leans back against the player. Set `"upright":true` to have them sit up before the first phase and lean back again on exit. Only paired bath scenes support this option. Both keep their places when the scene ends.

### Local floor scenes

Put your own files in `interactions/<id>/`. In `scene.json`, set `"anchor":"floor"`, `"approach":"front"` and `"distance":0.55`. Adjust the distance in metres to fit the rig and leave room behind the companion for the lower legs. Use `"behind"` for a spot behind the player. With `"back_to_player"` the companion stands in front of the player facing the same way. All three options also work with `player`. A blocked spot prevents the approach.

The following object belongs under `states`. Use your own clip names and set `"start":"lower"` and `"exit":"rise"` at scene level.

```json
{
  "lower": {"stance":"kneel","duration":1.3,"blend":1.3,"next":"rest"},
  "rest": {"name":{"ru":"Отдыхать","en":"Rest"},"stance":"kneel","hold":true,"links":["nod"]},
  "nod": {"name":{"ru":"Кивнуть","en":"Nod"},"stance":"kneel","motion":"animations/nod.json","blend":0.18,"gaze":0.15,"next":"rest"},
  "rise": {"stance":"standing","duration":1.3,"blend":1.3}
}
```

`stance` applies to one phase on `floor` or `player`. Repeat `kneel` in each kneeling phase. Use `crouch` to squat on both feet. Both leg chains through the ankles must be mapped. At full weight, the stance holds the pelvis and legs while the clip drives the upper body. Omit `stance` if the clip already provides the support pose. Without arm tracks or contacts, the hands rest on the thighs. Add a single hand contact to guide just one hand. **E → Change phase** switches variants in place.

### Motion v1

[Example clip](examples/interactions/quiet_nod/animations/nod.json). Set `version` to 1 and `duration` in seconds. Every track has strictly increasing nonnegative `times` and equally many `values`. `step:true` holds keys. Otherwise vectors and scalar values interpolate linearly, and rotations use shortest-arc spherical interpolation.

* `rotations` maps bones to unit quaternion tracks in **[x,y,z,w]** order. The delta is relative to the source local rest pose, expressed in the model's rest axes. +X is the companion's left, +Y up, +Z forward. For local key rotation Q, rest R and parent rest orientation P, export `P Q R⁻¹ P⁻¹` after axis conversion. The renderer applies that delta in the target bone's rest basis.
* `hips` is a vector track. `translations` maps other bones to vector tracks. Express local movement relative to rest in rest-parent axes, then transform to model axes and divide by the source hip-to-ankle height. Limit displacement to two hip heights. Physical arm and leg links keep their length. Helper joints can translate.
* `root_motion` can be `local` (default), `in_place` (vertical displacement only) or `locked` (no root displacement). Motion stays relative to the selected spot. It never advances apartment navigation. Keep interactive root movement small. The engine does not perform general collision detection for arbitrary clips.
* `foot_ik` controls post-retarget floor correction. Use 0–1 in Motion JSON or inside `unity` for a bundle. Generic defaults to 1, JSON and Humanoid to 0. The pass corrects penetration, leaves airborne feet free and skips furniture-supported poses. Explicit contacts run last.
* `expressions` maps model channel names to scalar tracks in [0,1], e.g. `happy` and `blink`. `look` holds horizontal and vertical pairs in [-1,1]. Use the expressions supported by the selected model.
* Core bones are `hips spine chest upperChest neck head jaw leftEye rightEye`. Append `Shoulder UpperArm LowerArm Hand UpperLeg LowerLeg Foot Toes` to `left` or `right`. Fingers combine a side, `Thumb Index Middle Ring Little` and `Proximal Intermediate Distal`. The alternate thumb chain uses `Metacarpal Proximal Distal`. See [the solver's order](../src/desktop/humanoid.rs).

### Blender

1. Work on a copy. Orient the character to face Blender −Y with Z up. Apply uniform object scale and start from the skeleton's reference pose. Set the scene frame range to one phase. Bake simulation-dependent constraints before export.
2. Select the armature before saving or pass `--armature NAME`. The exporter uses [converter aliases](../tools/openani_converter/skeleton.py). For a custom name set the string property `openanimates_bone` on the **data bone**, e.g. `leftHand`. Map hips and at least one foot even for an upper-body clip.
3. Run this from the repository root with your own paths.

```sh
blender --background --factory-startup --disable-autoexec my_scene.blend --python-exit-code 1 --python tools/export_interaction.py -- /absolute/path/quiet_nod/animations/nod.json --fps 30 --bones neck head --root-motion in_place
```

The [exporter](../tools/export_interaction.py) samples evaluated [pose matrices](https://docs.blender.org/api/5.0/bpy.types.PoseBone.html) relative to [rest matrices](https://docs.blender.org/api/3.6/bpy.types.Bone.html), including motion through intervening control bones. Omit `--bones` to export all mapped bones. Add face, look and contact tracks separately. The output path is overwritten. The game only reads the exported data.

### Unity Humanoid and Generic Transform

In a state, replace `motion` and add `unity` as needed. The same `unity` object works in a dance catalog entry. Use a single local `.bundle` or `.unity3d` file for scene motion. Sample mapping for a Generic clip without an Avatar follows. Replace all identifiers and reference transforms with your own data.

```json
{
  "motion": "animations/reach.bundle",
  "unity": {
    "clip_id": 45,
    "root_motion": "in_place",
    "foot_ik": 0.85,
    "hip_height": 0.89,
    "paths": {
      "Armature/Pelvis": {"bone":"hips","position":[0,0.89,0],"rotation":[0,0,0,1]},
      "Armature/Pelvis/Back": {"bone":"spine","parent_rotation":[0,0,0,1],"rotation":[0,0,0,1]},
      "": {"bone":"root"}
    }
  },
  "next": "idle"
}
```

* `clip_id` and `avatar_id` are numeric Unity object path IDs. Set them in multi-clip or multi-skeleton bundles. For a prefab without an Avatar, `animator_id` selects the Animator component instead of `avatar_id`. Humanoid muscle tracks use the model's existing solver. In a mixed clip the importer skips additional Transform tracks.
* Transform-only clips can use streamed, dense, constant or raw local position, quaternion and Euler keys. The importer reflects Unity's X axis once. Raw Euler curves use their [recorded axis order](https://github.com/Unity-Technologies/UnityCsReference/blob/master/Runtime/Transform/ScriptBindings/Transform.bindings.cs). Tables without an order use [Unity's default ZXY](https://docs.unity.com/en-us/engine/6000.0/script-reference/unityengine/quaternion/euler). Position interpolation is linear. Rotations use shortest-arc spherical interpolation.
* Keys in `paths` are case-sensitive paths relative to the Animator. `hash` can supply an explicit unsigned 32-bit binding ID. `bone` can be a humanoid name, `root`, or `@Armature/Extra/Handle` for an unambiguous target path or suffix. Unknown hashes can still match the exact target hierarchy. The empty path denotes the root. Resolve duplicate destinations explicitly.
* Use source **Unity** coordinates for local `rotation` and `position`, accumulated `parent_rotation` and `parent_scale`, and `hip_height` in those same source units. The explicit map takes precedence over an embedded Avatar or a matching Transform hierarchy, then the clip reference values, then the first key. Without a known parent basis, identity is assumed. First-key fallback loses initial pose offsets. For accurate retargeting include the reference transforms.
* A separate [Generic root](https://docs.unity.com/en-us/engine/6000.6/manual/animation-section/animation-mecanim/avatar-creationand-setup/root-motion) starts at its first key. When the empty path is absent, the importer can use the Avatar's root motion helper. Extracted MotionT and MotionQ channels in a packed clip only fill missing root tracks. After sampling, the root rotates the local hip offset. `locked` also discards the root turn. `in_place` retains it. Pass a catalog, ID, time in seconds and model file to `inspect-dance` to see `rotations`, `translations`, `hips`, `root_turn` and `foot_ik`.
* Scale animation, ACL, packed legacy quaternion tables, Unity scripts, events and bundle audio are outside the interaction importer. Bake to Motion JSON for unsupported curves. Standard dance audio still uses the dance loader.

## Contacts, sound and triggers

Add a contact to a state's `contacts` array.

```json
{
  "source": "companion.leftHand",
  "target": "player.rightShoulder",
  "offset": [0.02,-0.04,0.055],
  "rotation": [0,0,0,1],
  "position_weight": 0.94,
  "rotation_weight": 0.36,
  "pole": [1,-0.38,0.05],
  "envelope": [0.05,0.55,0.8,1]
}
```

* Companion sources are `leftHand rightHand leftElbow rightElbow leftFoot rightFoot hips head mouth` prefixed with `companion.`. Targets include `anchor.origin`, `anchor.floor`, and `player.` plus `head neck chest hips`, left/right `Shoulder Elbow Hand Knee Foot`, `nearShoulder` or `nearKnee`. Floor lies below the resident. Seat origin lies under the supported pelvis. The player's body frame is captured on acceptance and stays independent of view yaw.
* For `companion.mouth`, `source_offset` locates the contact point relative to the head joint in the model's rest axes. Specify a vector in metres up to 0.30 m long. The default uses torso length. `offset` still moves the target. Use at most one head or mouth source per phase. The spine and neck have limited reach, so adjust placement and clip pose first.
* `player.leftHand` and `player.rightHand` draw the existing floating hands. Target `companion.` plus `head chest back hips leftHand rightHand leftFoot rightFoot`, or an anchor. Use a single contact per source. Avoid competing hand and elbow goals on one arm.
* `companion.leftHand` and `companion.rightHand` can also target `companion.chest`. Both pairs of hands use the same moving landmark on the companion’s torso.
* Add `"stroke":[0,0.12,0]` to a hand contact to slide the hand 12 cm along the target’s Y axis and back once per phase. The motion eases at each end and repeats with the phase. The maximum length of the vector is 0.35 m.
* `offset` is in metres in target axes. Foot targets on `anchor.floor` include ankle-to-sole clearance automatically. `rotation` is a target-relative quaternion. `pole` is a bend direction in companion axes. `envelope` gives four normalized times for fade-in start/end and fade-out start/end. Position and orientation have independent weights. Unreachable goals soften or clamp to reach.
* Layer order is base animation and procedural body → route/support pose → sampled clip and local offsets → pelvis, torso/head and limb IK → live grab, gaze, rig corrections and secondary physics. Existing facial and speech channels are mixed on the face path.
* `sounds` uses phase fractions and existing sound-bank keys, for example `[[0.68,"HumanTouch"]]`. Add your own `HumanTouch_01.wav` via [the room audio directory](room-dev.md). Missing keys stay silent. A hold does not repeat the last cue.
* Set `anchor` to `touch` and choose `trigger` from `hem stocking head hand foot` to respond in desktop, portrait and room modes. Matching variants rotate across grabs. `touch.grip` is the model-space hit, `companion.nearHand` selects the initial side. `follow_pull` from 0 to 1 sets how much the pose depends on displacement. Release runs the exit phase. Existing picking, direct limb constraints and fabric simulation stay authoritative.

## Local control and DSH

Local **Start** needs no model service. With autonomous DSH active, **Offer** lets the companion accept or decline. Use `apartment_state` with `{}` for `interactions.available`, pending proposals, active phase and transitions. Use `apartment_act` with a fresh request ID for each intention.

```json
{"request_id":"invite-1","action":"offer_interaction","target":"standing_hug"}
```

`accept_interaction` and `decline_interaction` answer a player proposal. Only the player can approve an agent offer. `transition_interaction` targets an allowed phase key. `end_interaction` targets the scene ID. The engine owns timing and IK. An unanswered proposal expires. External package IDs stay private unless included in the comma-separated `OPENANIMATES_SHARED_INTERACTIONS` allowlist. Shared IDs and phase keys can reach DSH. Do not put personal information in them. Files, keyframes and local paths stay on the device.

## Troubleshooting

After a refresh the catalog reports compatible and total scene counts, including automatic reactions. The terminal lists scene IDs incompatible with the rig. Give `inspect-dance` a model to see `compatible` and `unmapped_channels`. Entries such as `@123456` represent path hashes. Use the number without `@` in the map's numeric `hash` field.

Press **F5** and look for `OpenANImates interactions` in the terminal. Check the first error, duplicate IDs, relative file names, model requirements and the player posture. If the companion cannot approach, clear the aisle. If Generic starts in the wrong pose, provide the correct Avatar or reference transforms and check the mapping. Try a neutral first key and a short wrist-only motion before adding IK.

Only regular files with one link inside the package are read. Symlinks and path traversal are rejected. Limits include 256 KiB for `scene.json`, 2 MiB per JSON clip, 8 MiB of external motion files per package, 16 MiB of decoded track data per scene, 64 states, 12 cues per state, 24 MiB of catalog input and 48 MiB of decoded external tracks. The catalog scans up to 256 entries and holds up to 72 scenes including built-ins. One invalid package is skipped. Fix it and reload.
