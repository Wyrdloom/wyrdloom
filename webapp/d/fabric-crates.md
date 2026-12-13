<webui-data data-page-title="Fabric Crates" data-page-subtitle="Our open source Rust libraries" data-page-description="Every open source Fabric crate we publish for Rust: Fabric UI, Fabric Media, Fabric Recorder, and Fabric Highlight, with links to each on crates.io."></webui-data>

<webui-page-segment elevation="10">

Building Fabric Engine and Fabric Creator, we write our own libraries rather than pull in outside crates wherever we can: fewer dependencies means less supply-chain risk, and every app carries only what it uses. The libraries that are useful beyond our engine are open source, licensed MIT OR Apache-2.0, and published on crates.io for any Rust project.

Each library is split into small crates by feature, so a project depends on the umbrella crate and turns on only the features it needs.

| Library | What it does | Start with |
|:---|:---|:---|
| [Fabric UI](/fabric-ui) | An immediate-mode GUI widget library for desktop tools, drawn with wgpu, with its own fonts, text shaping and image decoders. | [`fabric_ui`](https://crates.io/crates/fabric_ui) |
| [Fabric Media](/fabric-media) | Audio and video: decoders, containers, audio output and playback. | [`fabric_media`](https://crates.io/crates/fabric_media) |
| [Fabric Recorder](/fabric-recorder) | Video recording: frames encoded and paced, with a soundtrack and a poster. | [`fabric_recorder`](https://crates.io/crates/fabric_recorder) |
| [Fabric Highlight](/fabric-highlight) | Syntax highlighting with Sublime Text syntax definitions, run by its own engine. Coming soon. | `fabric_highlight` (not yet published) |

</webui-page-segment>

## Fabric UI

<webui-page-segment elevation="10">

Source: [github.com/Wyrdloom/FabricUI](https://github.com/Wyrdloom/FabricUI). See the [Fabric UI guides](/fabric-ui).

| Crate | What it does |
|:---|:---|
| [`fabric_ui`](https://crates.io/crates/fabric_ui) | The widget library: widgets, layout, themes, accessibility, and rendering with wgpu. |
| [`fabric_text`](https://crates.io/crates/fabric_text) | Text: fonts with fallback, layout into lines of shaped glyphs, and the glyph atlas. |
| [`fabric_font`](https://crates.io/crates/fabric_font) | Font reading and glyph rasterizing: TrueType and CFF outlines, character maps, metrics, kerning, and colour glyphs. |
| [`fabric_shape`](https://crates.io/crates/fabric_shape) | Text shaping: OpenType GSUB and GPOS, Indic, Khmer, Myanmar and Universal shapers, and Arabic letter forms. |
| [`fabric_bidi`](https://crates.io/crates/fabric_bidi) | The Unicode Bidirectional Algorithm (UAX #9), for right-to-left and mixed text. |
| [`fabric_unicode`](https://crates.io/crates/fabric_unicode) | Unicode character data: marks, emoji, line breaks, bidi classes, scripts, Arabic joining, and normalisation. |
| [`fabric_geom`](https://crates.io/crates/fabric_geom) | Points, rectangles and colours. |
| [`fabric_png`](https://crates.io/crates/fabric_png) | A PNG decoder with its own DEFLATE. |
| [`fabric_jpeg`](https://crates.io/crates/fabric_jpeg) | A JPEG decoder: baseline and progressive. |
| [`fabric_gif`](https://crates.io/crates/fabric_gif) | A GIF decoder, with its own LZW and every frame of an animation. |
| [`fabric_webp`](https://crates.io/crates/fabric_webp) | A WebP decoder: lossy, lossless, alpha and animation. |
| [`fabric_gtk`](https://crates.io/crates/fabric_gtk) | Fabric UI in a GTK 3 window on Linux, with GTK's input (IME too). |

</webui-page-segment>

## Fabric Media

<webui-page-segment elevation="10">

Source: [github.com/Wyrdloom/FabricMedia](https://github.com/Wyrdloom/FabricMedia). See [Fabric Media](/fabric-media).

| Crate | What it does |
|:---|:---|
| [`fabric_media`](https://crates.io/crates/fabric_media) | The umbrella crate: each format behind a feature, and `decode_audio` for any file. |
| [`fabric_audio`](https://crates.io/crates/fabric_audio) | Audio output on each OS (ALSA, WASAPI, Core Audio), a player, and a mixer. |
| [`fabric_wav`](https://crates.io/crates/fabric_wav) | A WAV decoder: PCM and floating point samples. |
| [`fabric_flac`](https://crates.io/crates/fabric_flac) | A FLAC decoder. |
| [`fabric_mp3`](https://crates.io/crates/fabric_mp3) | An MP3 decoder: MPEG-1, 2 and 2.5 audio, Layers I, II and III. |
| [`fabric_vorbis`](https://crates.io/crates/fabric_vorbis) | A Vorbis decoder. |
| [`fabric_opus`](https://crates.io/crates/fabric_opus) | An Opus decoder: SILK, CELT and hybrid. |
| [`fabric_vp8`](https://crates.io/crates/fabric_vp8) | A VP8 video decoder. |
| [`fabric_vp9`](https://crates.io/crates/fabric_vp9) | A VP9 video decoder, profiles 0 to 3. |
| [`fabric_av1`](https://crates.io/crates/fabric_av1) | An AV1 video decoder, main and high profiles. |
| [`fabric_ogg`](https://crates.io/crates/fabric_ogg) | The Ogg container. |
| [`fabric_mp4`](https://crates.io/crates/fabric_mp4) | MP4 and QuickTime (MOV) reading, and MP4 writing. |
| [`fabric_matroska`](https://crates.io/crates/fabric_matroska) | Matroska and WebM reading. |
| [`fabric_system_codecs`](https://crates.io/crates/fabric_system_codecs) | H.264, HEVC and AAC through the computer's own decoders and encoders. |

</webui-page-segment>

## Fabric Recorder

<webui-page-segment elevation="10">

Source: [github.com/Wyrdloom/FabricRecorder](https://github.com/Wyrdloom/FabricRecorder). See [Fabric Recorder](/fabric-recorder).

| Crate | What it does |
|:---|:---|
| [`fabric_recorder`](https://crates.io/crates/fabric_recorder) | Video recording: frames encoded by the computer's own encoder or piped to ffmpeg, paced, with a soundtrack and a poster. |

</webui-page-segment>

## Fabric Highlight

<webui-page-segment elevation="10">

Fabric Highlight's crates aren't on crates.io yet, so their crates.io links will work once they're published. Each crate has its own repository. See [Fabric Highlight](/fabric-highlight).

| Crate | What it does | Source |
|:---|:---|:---|
| [`fabric_highlight`](https://crates.io/crates/fabric_highlight) | The engine: reads `.sublime-syntax` files and highlights line by line as Sublime Text 4 does. | [FabricHighlighter](https://github.com/Wyrdloom/FabricHighlighter) |
| [`fabric_syntaxes`](https://crates.io/crates/fabric_syntaxes) | The bundled syntaxes, compiled ahead, each with its licence. | [FabricSyntax](https://github.com/Wyrdloom/FabricSyntax) |
| [`fabric_regex`](https://crates.io/crates/fabric_regex) | Regular expressions: a backtracking matcher reading .NET's or Oniguruma's syntax. | [FabricRegex](https://github.com/Wyrdloom/FabricRegex) |
| [`fabric_yaml`](https://crates.io/crates/fabric_yaml) | A YAML 1.2 reader, with each value's line. | [FabricYaml](https://github.com/Wyrdloom/FabricYaml) |

</webui-page-segment>
