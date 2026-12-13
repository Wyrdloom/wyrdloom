<webui-data data-page-title="Fabric Recorder" data-page-subtitle="Video recording for Fabric apps" data-page-description="Fabric Recorder is our Rust video recording crate: frames encoded by the computer's own encoder or ffmpeg, paced, with a soundtrack and a poster."></webui-data>

<webui-page-segment elevation="10">

Fabric Recorder encodes recordings for our apps: Faryn's gameplay videos and Task Proxy's website loops. How frames are captured stays each app's own. Fabric Recorder takes them from there: it encodes them, keeps a live recording on a steady clock, adds a soundtrack, and writes a poster still.

Source: [github.com/Wyrdloom/FabricRecorder](https://github.com/Wyrdloom/FabricRecorder). On crates.io: [`fabric_recorder`](https://crates.io/crates/fabric_recorder). Licensed MIT OR Apache-2.0.

```toml
[dependencies]
fabric_recorder = "0.1"
```

</webui-page-segment>

## Recording with the computer's own encoder

<webui-page-segment elevation="10">

`SystemEncoder` records with nothing installed on Windows and macOS (FFmpeg's libraries on Linux): NV12 frames are encoded as H.264 on the GPU where the system can, the soundtrack as AAC, and both are written to an MP4 with its index first, ready to stream. It uses [Fabric Media](/fabric-media)'s `fabric_system_codecs` and `fabric_mp4`. Faryn records with it, so players need nothing extra.

```rust
use fabric_recorder::{Soundtrack, SystemEncoder, system_encoder_works};
use std::path::Path;

if system_encoder_works() {
    let mut recording = SystemEncoder::start(Path::new("gameplay.mp4"), [2560, 1440], 60.0)?;
    for frame in nv12_frames {
        recording.write(&frame)?;
    }
    recording.finish(Some(Soundtrack { samples: &music, sample_rate: 48_000, channels: 2 }))?;
}
```

NV12 frames are limited-range BT.709, 1.5 bytes a pixel, with even sides. Converting frames to NV12 on your own GPU leaves far less to copy than RGB.

</webui-page-segment>

## Recording with ffmpeg

<webui-page-segment elevation="10">

`Encoder` pipes raw frames to an installed `ffmpeg`. A `Video` says the frames' size, their layout (`Pixels::Rgba`, `Bgra` or `Nv12`), the frame rate, and how they're encoded:

| `Encode` | For |
|:---|:---|
| `Live` | A recording kept as delivered video: H.264 on the GPU through VAAPI at 40 Mbit/s, or x264 at a steady quality. |
| `Lossless` | A master to edit later: x264's lossless RGB. |
| `Offline` | Every frame kept at a high quality, such as an offline render. |
| `Web { width, crf }` | A short loop for a website, scaled to a width. |

```rust
use fabric_recorder::{Encode, Encoder, Pixels, Video};
use std::path::Path;

let video = Video { size: [1920, 1080], pixels: Pixels::Rgba, fps: 60.0, encode: Encode::Live };
let mut encoder = Encoder::start(Path::new("clip.mp4"), video, true)?; // true: use the GPU where ffmpeg can
for frame in rgba_frames {
    encoder.write(&frame)?;
}
let whole = encoder.finish();
```

Colours are converted to and labeled limited-range BT.709, which browsers show correctly. A recording that doesn't end whole leaves no file behind.

</webui-page-segment>

## Pacing, soundtracks and posters

<webui-page-segment elevation="10">

- `place_frame(at, written, fps)` places a live frame captured `at` seconds in on the video's clock, so uneven frame times neither skip nor double frames: it says to leave out a frame that came early, or how many times to repeat the one before after a slow stretch.
- `mux_args` gives ffmpeg's arguments to put a soundtrack with a video: AAC, or FLAC for a lossless master.
- `poster(frame, size, width, path)` writes an RGBA frame as a WebP still, a video's poster.

</webui-page-segment>
