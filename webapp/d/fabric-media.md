<webui-data data-page-title="Fabric Media" data-page-subtitle="Audio and video made in-house" data-page-description="Fabric Media is our Rust audio and video library: WAV, FLAC, MP3, Vorbis, Opus, VP8, VP9 and AV1 decoders, containers, and audio output."></webui-data>

<webui-page-segment elevation="10">

Fabric Media decodes and plays audio and video for our apps, Faryn and Task Proxy among them, with no outside crates. Each format is a crate of its own behind a feature of `fabric_media`, so an app carries only the formats it turns on.

Every decoder gives samples as `f32` from -1 to 1, interleaved, which is what its audio output takes. Video decoders give YUV pictures, and the `video` module plays a WebM, Matroska, MP4 or IVF file frame by frame.

Source: [github.com/Wyrdloom/FabricMedia](https://github.com/Wyrdloom/FabricMedia). On crates.io: [`fabric_media`](https://crates.io/crates/fabric_media). Licensed MIT OR Apache-2.0.

</webui-page-segment>

## Getting started

<webui-page-segment elevation="10">

```toml
[dependencies]
fabric_media = "0.1"
```

`decode_audio` decodes a file of any format turned on, by what it starts with, and `fabric_audio` plays it on the computer's speakers:

```rust
let bytes = std::fs::read("song.flac")?;
let audio = fabric_media::decode_audio(&bytes)?;
let mut out = fabric_media::fabric_audio::Output::open_default(fabric_media::fabric_audio::Format {
    sample_rate: audio.sample_rate,
    channels: audio.channels,
})?;
out.write(&audio.samples)?;
out.drain()?;
```

For more than one sound at once, such as a game's sound effects over its music, `fabric_audio::Mixer` plays any number of sources, each with its own rate, channels, volume and speed. `Player` plays one from a thread of its own, with pause, resume, stop, seek, position and volume.

</webui-page-segment>

## Features and crates

<webui-page-segment elevation="10">

Every feature but `system-codecs` is on by default. Turn off the defaults with `default-features = false` and list only the formats you need.

| Feature | Crate | What it adds |
|:---|:---|:---|
| `wav` | [`fabric_wav`](https://crates.io/crates/fabric_wav) | WAV files: 8, 16, 24 and 32-bit whole numbers and 32 and 64-bit floating point. |
| `flac` | [`fabric_flac`](https://crates.io/crates/fabric_flac) | FLAC files, checked by their CRCs, one frame at a time or whole. |
| `mp3` | [`fabric_mp3`](https://crates.io/crates/fabric_mp3) | MPEG-1, 2 and 2.5 audio, Layers I, II and III, ported from minimp3 to safe Rust. |
| `vorbis` | [`fabric_vorbis`](https://crates.io/crates/fabric_vorbis) | Vorbis, in Ogg, Matroska or WebM. |
| `opus` | [`fabric_opus`](https://crates.io/crates/fabric_opus) | Opus (RFC 6716): SILK, CELT and hybrid, with forward error correction and surround, in Ogg, MP4 or WebM. |
| `vp8` | [`fabric_vp8`](https://crates.io/crates/fabric_vp8) | VP8 video, bit-exact with libvpx. |
| `vp9` | [`fabric_vp9`](https://crates.io/crates/fabric_vp9) | VP9 video, profiles 0 to 3, bit-exact with libvpx. |
| `av1` | [`fabric_av1`](https://crates.io/crates/fabric_av1) | AV1 video, main and high profiles, bit-exact with dav1d. |
| `ogg` | [`fabric_ogg`](https://crates.io/crates/fabric_ogg) | The Ogg container: pages checked by their CRCs, packets put back together per stream. |
| `mp4` | [`fabric_mp4`](https://crates.io/crates/fabric_mp4) | MP4 and QuickTime (MOV) tracks and samples, and an MP4 writer for H.264 and AAC. |
| `matroska` | [`fabric_matroska`](https://crates.io/crates/fabric_matroska) | Matroska and WebM tracks and frames. |
| `output` | [`fabric_audio`](https://crates.io/crates/fabric_audio) | Sound on this computer: ALSA (and PipeWire or PulseAudio through it) on Linux, WASAPI on Windows, Core Audio on macOS, with `Player` and `Mixer`. |
| `system-codecs` | [`fabric_system_codecs`](https://crates.io/crates/fabric_system_codecs) | H.264, HEVC and AAC through the computer's own decoders and encoders (FFmpeg's libavcodec on Linux, Media Foundation on Windows, VideoToolbox and AudioToolbox on macOS). Off by default. |

H.264, HEVC and AAC are never decoded by Fabric Media's own code: their patent licences cover the systems that ship them, so `system-codecs` uses those. Where a computer has none, such as Linux without FFmpeg, the error says what to install.

</webui-page-segment>

## How it's tested

<webui-page-segment elevation="10">

Each decoder is tested against files made by the reference tools, and must match their decode: SILK in Opus and every VP8, VP9 and AV1 picture bit for bit, the others within a hair of every sample. Every crate's tests need nothing installed, since the computer's decoders and sound devices are replaced by stand-ins written in Rust. Separate end-to-end tests check the same against a real computer's decoders and sound devices.

</webui-page-segment>
