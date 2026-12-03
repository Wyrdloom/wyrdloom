<webui-data data-page-title="Getting Started with Fabric UI" data-page-subtitle="Fabric UI guide" data-page-description="Add Fabric UI to a Rust project and open a winit window with a working panel: the dependency, a complete example, and how each frame runs."></webui-data>

## Add it to your project

<webui-page-segment elevation="10">

Add Fabric UI from crates.io. The example below also uses wgpu, winit and pollster directly:

<webui-code lang="toml" label="Cargo.toml">
[dependencies]
fabric_ui = "0.1"
wgpu = "29.0"
winit = "0.30"
pollster = "0.4"
</webui-code>

Your project gets the newest published version when its lockfile is made, and keeps it until you update it:

<webui-code lang="text" label="Terminal">
cargo update -p fabric_ui
</webui-code>

The `winit` feature is on by default. It adds `fabric_ui::winit_input::WinitInput`, which turns winit's window events into Fabric UI's input. If your app gets its input some other way, leave it out with `default-features = false` and fill in a `UiInput` yourself each frame (see [Custom Widgets and Integration](/fabric-ui/integration)).

</webui-page-segment>

## A complete app

<webui-page-segment elevation="10">

This is the whole of a working app: a window, a wgpu surface, and a panel with a counter and a slider. Most of it is the usual winit and wgpu setup. The Fabric UI parts are the `Context`, which keeps the theme, the fonts and what widgets remember between frames; the `WinitInput`, which collects the window's events; and the `UiRenderer`, which draws each frame. The UI itself is the short `hello_ui` function near the top.

<webui-side-by-side>
    <webui-loop-video src="/video/fabric-ui/hello-click.mp4" poster="/video/fabric-ui/hello-click.webp" alt="The example's panel: the Click me button clicked three times, counting up, then the Volume slider dragged" width="680" height="300"></webui-loop-video>
    <img src="/img/fabric-ui/hello.webp" alt="The example's panel: the heading Hello, Fabric UI, a click count, a Click me button and a Volume slider" width="340">
</webui-side-by-side>

<webui-code src="/code/fabric-ui/hello.rs" lang="rust" label="examples/hello.rs"></webui-code>

It's in Fabric UI's repository as an example, so with a copy of the repository you can run it straight away. `demo` is a bigger example with every widget in it:

<webui-code lang="text" label="Terminal">
cargo run --example hello
cargo run --example demo
</webui-code>

</webui-page-segment>

## What happens each frame

<webui-page-segment elevation="10">

1. **Input in.** winit's events go to `WinitInput::on_event` as they arrive. It returns `true` when the UI may need drawing again, so the app asks for a redraw only then. When it draws, `take` hands over everything since the last frame as one `UiInput`, stamped with the time in seconds (used for double clicks, tooltips and the text caret).
2. **The UI described.** `Context::run` starts the frame, gives your closure a `Ui` filling the rectangle you pass it, and ends the frame. Inside, each widget call draws the widget and returns what the user did with it this frame. For more than one panel, call `begin_frame`, then `ui` once per panel, then `end_frame`, which is what `run` does for one.
3. **Drawing out.** The frame comes back as a `FrameOutput`: the shapes to draw, plus what the app should know. `UiRenderer::prepare` uploads it (and any new glyphs), and `paint` draws it into a render pass, so the UI can go into a window, on top of a 3D view, or into any texture.
4. **Again, when needed.** `needs_repaint` is set while something is moving, such as a blinking caret or a tooltip about to show, so the app draws again soon. So is `WinitInput::has_events`, while input waits for a frame of its own (each key gets one, and what comes after a Tab waits for the frame that moves focus). Otherwise nothing has to be drawn until the next event.

Positions and sizes are in points, not pixels. `set_pixels_per_point` on the `Context` (and `pixels_per_point` on the `WinitInput`) is the window's scale factor, so the same UI is the same size and stays sharp on every screen.

</webui-page-segment>

<webui-flex justify="flex-end">
    <webui-button href="/fabric-ui/widgets" theme="primary" end-icon="chevrons-right">Continue to Widgets</webui-button>
</webui-flex>
