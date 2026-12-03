<webui-data data-page-title="Custom Widgets and Integration" data-page-subtitle="Fabric UI guide" data-page-description="Build your own Fabric UI widgets, and fit Fabric UI into an app: its input, the clipboard, the mouse cursor, rendering, textures, and a render thread."></webui-data>

## Your own widgets

<webui-page-segment elevation="10">

A widget is a function that takes the `Ui`, reserves space, reads how the user is using it, and paints. The built-in widgets are made the same way, from the same methods, so yours fit in beside them: they follow the layout, the theme, and the rules for which widget has the pointer.

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/custom.rs" lang="rust" label="A meter widget"></webui-code>
    <div>
        <webui-loop-video src="/video/fabric-ui/custom-drag.mp4" poster="/video/fabric-ui/custom-drag.webp" alt="A meter of twenty cells, from green to red, dragged up to 94% and down to 23%, its level shown below it" width="680" height="240"></webui-loop-video>
        <webui-code src="/code/fabric-ui/custom-use.rs" lang="rust" label="Using it"></webui-code>
    </div>
</webui-side-by-side>

- **`allocate_response(size, sense)`** reserves space at the cursor and returns a `Response` for it. `Sense` says what it reacts to: `HOVER`, `CLICK`, `DRAG`, or `FOCUS` (takes the keyboard when clicked). `allocate` reserves space with no response, and `interact(rect, id, sense)` gives a response for any rectangle, with an id from `next_id` or `make_id`.
- **Reading input:** `pointer()` is where the pointer is, and `primary_down()` whether the button is held. `ui.ctx().input()` has the whole frame's input: both buttons, the wheel, the modifier keys, and the keys and text typed.
- **Painting:** `paint_rect` (filled, with rounded corners), `paint_stroke` (an outline), `paint_corners` (any four-cornered shape), `paint_triangle`, `paint_arrow`, `paint_image` and `paint_image_uv` (a texture, or part of one), and `layout_text` with `paint_galley` for text. `paint_rect_on_top` and `paint_text_on_top` draw above everything else, for something being dragged.
- **The pointer's look:** `set_cursor_icon` asks for a hand, a text caret, a resize arrow or a grab hand while the pointer is over your widget. The app shows it (see below).

</webui-page-segment>

## Input

<webui-page-segment elevation="10">

Each frame starts from a `UiInput`. With winit, `WinitInput` fills it: pass it every window event with `on_event`, and call `take` once per frame. Without winit, fill one yourself:

| Field | What it holds |
|:---|:---|
| `pointer` | where the pointer is, in points, or `None` when it's outside the window |
| `primary`, `secondary` | each button: `down`, and whether it was `pressed` or `released` this frame |
| `wheel` | how far the wheel moved this frame, in points |
| `modifiers` | `shift`, `command` (Ctrl, or Cmd on macOS), and `alt` |
| `events` | keys pressed (`Key`), text typed (`Text`), and text pasted (`Paste`) |
| `time` | seconds since any fixed moment, for double clicks, tooltips and the caret |

`end_frame` on a `UiInput` clears what belongs to one frame (pressed and released, the wheel, the events) and keeps what's held, ready for the next. If your UI isn't at the window's top left corner, set `WinitInput::origin` to where it is, so pointer positions are measured from there.

</webui-page-segment>

## What the frame tells your app

<webui-page-segment elevation="10">

Besides what to draw, each `FrameOutput` tells the app:

- **`wants_pointer`:** a widget is under the pointer or being dragged, so the app shouldn't also use the mouse, such as to turn a 3D view behind the panel.
- **`wants_keyboard`:** a text field has the keyboard, so the app's own shortcuts should wait.
- **`cursor`:** the mouse cursor to show, a `CursorIcon`.
- **`copied_text`:** text the user copied or cut this frame, for the app to put on the clipboard.
- **`needs_repaint`:** something is moving, so draw another frame soon. Draw another too while your input adapter's `has_events()` says input waits for a frame of its own, or it waits until the next event.

Fabric UI doesn't reach the system clipboard itself, so it works with whichever clipboard library your app uses. Copying comes out in `copied_text`. For pasting, when the app sees Ctrl+V (Cmd+V on macOS), it reads the clipboard and passes the text in:

<webui-code lang="rust" label="The clipboard">
// After each frame
if let Some(text) = output.copied_text.take() {
    clipboard.set_text(text);
}

// On Ctrl+V or Cmd+V
if let Some(text) = clipboard.get_text() {
    input.paste(text);
}
</webui-code>

</webui-page-segment>

## Rendering

<webui-page-segment elevation="10">

`UiRenderer::new(&device, format)` makes a renderer for targets of one texture format. Each frame:

1. `prepare` uploads the frame: its shapes, any new glyphs from the fonts, and the target's size in pixels with the pixels per point.
2. `paint` draws it into a render pass you've begun. Draw your scene first in the same pass, or clear it, and the UI goes over it.

The whole UI is drawn in one pass, a few draw calls (one for each change of clipping rectangle or texture), with no depth buffer and one sample per pixel.

**Textures:** `register_texture(&device, &view)` makes any texture view drawable with `ui.image` or `paint_image`, and returns its `TextureId`. After a resize, `update_texture` points the id at the new view, and `free_texture` lets it go. A 3D view drawn into a texture can be shown in a panel this way.

**A render thread:** when the UI runs on one thread and drawing on another, take the glyph atlas's changes on the UI thread with `ctx.fonts.atlas_mut().take_update()`, send them with the frame, and call `prepare_with_updates` on the render thread in place of `prepare`.

</webui-page-segment>

<webui-flex justify="flex-start">
    <webui-button href="/fabric-ui" theme="secondary" start-icon="chevrons-right|flip">Back to the Fabric UI overview</webui-button>
</webui-flex>
