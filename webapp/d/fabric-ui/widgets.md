<webui-data data-page-title="Fabric UI Widgets" data-page-subtitle="Fabric UI guide" data-page-description="Every Fabric UI widget in its own section, with its code, a picture, and a video of it in use: text, buttons, choices, values, and text fields."></webui-data>

<webui-page-segment elevation="10">

Every widget is a method on `Ui`. It draws the widget where the layout puts it next, and returns a `Response` saying what the user did with it this frame. Widgets that edit a value take a `&mut` to it and change it in place, so your state is always the one copy of the truth. In the examples, `app` is the app's own state.

</webui-page-segment>

## Text

### `label`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/label.rs" lang="rust" label="label"></webui-code>
    <img src="/img/fabric-ui/label.webp" alt="Two labels: Hello, Fabric UI and Saved 2 times" width="340">
</webui-side-by-side>

<div>
    <p><code>label(&mut self, text: &str) -> Response</code></p>
        <p>One line of text in the theme's text color and size. Format it first for values that change.</p>
</div>

</webui-page-segment>

### `heading`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/heading.rs" lang="rust" label="heading"></webui-code>
    <img src="/img/fabric-ui/heading.webp" alt="The heading Lighting above a label" width="340">
</webui-side-by-side>

<div>
    <p><code>heading(&mut self, text: &str) -> Response</code></p>
        <p>Larger, brighter text (the theme's <code>heading_size</code> and <code>strong_text</code>), to title a part of a panel.</p>
</div>

</webui-page-segment>

### `small`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/small.rs" lang="rust" label="small"></webui-code>
    <img src="/img/fabric-ui/small.webp" alt="A Volume slider with a small hint below it" width="340">
</webui-side-by-side>

<div>
    <p><code>small(&mut self, text: &str) -> Response</code></p>
        <p>Smaller, dimmer text (the theme's <code>small_text_size</code> and <code>weak_text</code>), for hints, units and captions.</p>
</div>

</webui-page-segment>

### `weak`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/weak.rs" lang="rust" label="weak"></webui-code>
    <img src="/img/fabric-ui/weak.webp" alt="The label Models, with dimmer text below saying the folder is empty" width="340">
</webui-side-by-side>

<div>
    <p><code>weak(&mut self, text: &str) -> Response</code></p>
        <p>Dimmer text at the normal size, for what matters less: an empty state, or a value that doesn't apply.</p>
</div>

</webui-page-segment>

### `colored_label`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/colored-label.rs" lang="rust" label="colored_label"></webui-code>
    <img src="/img/fabric-ui/colored-label.webp" alt="A gold label, Unsaved changes, and a red one, The file couldn't be read" width="340">
</webui-side-by-side>

<div>
    <p><code>colored_label(&mut self, color: Color, text: &str) -> Response</code></p>
        <p>Text in any color: a warning, an error, or a value's own color.</p>
</div>

</webui-page-segment>

### `wrapped_label`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/wrapped-label.rs" lang="rust" label="wrapped_label"></webui-code>
    <img src="/img/fabric-ui/wrapped-label.webp" alt="A long label wrapped onto three lines" width="300">
</webui-side-by-side>

<div>
    <p><code>wrapped_label(&mut self, text: &str) -> Response</code></p>
        <p>Text that wraps to the width it's given, onto as many lines as it needs. <code>label</code> keeps to one line.</p>
</div>

</webui-page-segment>

### `separator`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/separator.rs" lang="rust" label="separator"></webui-code>
    <img src="/img/fabric-ui/separator.webp" alt="A thin line between two labels" width="340">
</webui-side-by-side>

<div>
    <p><code>separator(&mut self)</code></p>
        <p>A thin line across the width, in the theme's <code>separator</code> color.</p>
</div>

</webui-page-segment>

## Buttons

### `button`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/button.rs" lang="rust" label="button"></webui-code>
    <img src="/img/fabric-ui/button.webp" alt="A Save button above the label Saved 0 times" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>button(&mut self, text: &str) -> Response</code></p>
        <p>A button sized to its text. <code>clicked()</code> is true on the frame the button is pressed and released on it, so act on it right there.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/button-click.mp4" poster="/video/fabric-ui/button-click.webp" alt="The Save button clicked three times, the count going up to 3" width="680" height="152"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `small_button`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/small-button.rs" lang="rust" label="small_button"></webui-code>
    <img src="/img/fabric-ui/small-button.webp" alt="The label Layer 1 with a small Rename button beside it" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>small_button(&mut self, text: &str) -> Response</code></p>
        <p>A button with smaller text and padding, for actions beside the thing they act on: in a list row, next to a label.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/small-button-click.mp4" poster="/video/fabric-ui/small-button-click.webp" alt="The Rename button clicked twice, the label changing to Layer 2 and then Layer 3" width="680" height="90"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `button_with`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/button-with.rs" lang="rust" label="button_with"></webui-code>
    <img src="/img/fabric-ui/button-with.webp" alt="Normal, Switched on and red Delete buttons, and a gold button as wide as the row" width="340">
</webui-side-by-side>

<div>
    <p><code>button_with(&mut self, text: &str, style: &ButtonStyle, width: Option&lt;f32&gt;) -> Response</code></p>
        <p>A button in any <code>ButtonStyle</code>: the theme's <code>button</code>, <code>button_on</code> and <code>danger</code>, or your own from <code>ButtonStyle::from_color</code>. Its width is <code>None</code> (as wide as its text), a number of points, or <code>f32::INFINITY</code> (the rest of the row).</p>
</div>

</webui-page-segment>

### `selectable`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/selectable.rs" lang="rust" label="selectable"></webui-code>
    <img src="/img/fabric-ui/selectable.webp" alt="Move, Rotate and Scale buttons with Move selected" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>selectable(&mut self, selected: bool, text: &str) -> Response</code></p>
        <p>A button drawn switched on or off, for a choice you keep yourself: tools, filters, list rows. Clicking it doesn't change anything by itself: act on <code>clicked()</code>.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/selectable-click.mp4" poster="/video/fabric-ui/selectable-click.webp" alt="Rotate, then Scale, then Move clicked, each lighting up in turn" width="680" height="104"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

## Choices

### `checkbox`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/checkbox.rs" lang="rust" label="checkbox"></webui-code>
    <img src="/img/fabric-ui/checkbox.webp" alt="Snap to grid checked, with a line saying models land on the grid" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>checkbox(&mut self, value: &mut bool, text: &str) -> Response</code></p>
        <p>A box with a label that flips a <code>bool</code> when either is clicked. <code>changed()</code> is true on the frame it flips.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/checkbox-click.mp4" poster="/video/fabric-ui/checkbox-click.webp" alt="Snap to grid unchecked and checked again, the line below changing with it" width="680" height="146"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `toggle`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/toggle.rs" lang="rust" label="toggle"></webui-code>
    <img src="/img/fabric-ui/toggle.webp" alt="The Shadows switch off, with a line saying shadows are off" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>toggle(&mut self, value: &mut bool, text: &str) -> Response</code></p>
        <p>An on and off switch with a label: a <code>checkbox</code> that looks like a setting being switched rather than an item being ticked.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/toggle-click.mp4" poster="/video/fabric-ui/toggle-click.webp" alt="Shadows switched on and off again, the line below changing with it" width="680" height="146"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `radio`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/radio.rs" lang="rust" label="radio"></webui-code>
    <img src="/img/fabric-ui/radio.webp" alt="Three radio buttons, Low, Medium and High, with Medium chosen" width="340">
</webui-side-by-side>

<div>
    <p><code>radio(&mut self, selected: bool, text: &str) -> Response</code></p>
        <p>A radio button drawn as chosen or not. It changes nothing by itself: act on <code>clicked()</code>, as here, when the choice isn't a simple value. Otherwise use <code>radio_value</code>.</p>
</div>

</webui-page-segment>

### `radio_value`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/radio-value.rs" lang="rust" label="radio_value"></webui-code>
    <img src="/img/fabric-ui/radio-value.webp" alt="Low, Medium and High radio buttons in a row, with Medium chosen" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>radio_value&lt;T: PartialEq + Clone&gt;(&mut self, current: &mut T, value: T, text: &str) -> Response</code></p>
        <p>A radio button that sets <code>current</code> to its <code>value</code> when clicked, and is drawn as chosen while they're equal. Any type that can be compared and cloned works: an index, an enum, a string.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/radio-value-click.mp4" poster="/video/fabric-ui/radio-value-click.webp" alt="High chosen, then Low" width="680" height="96"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `segmented`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/segmented.rs" lang="rust" label="segmented"></webui-code>
    <img src="/img/fabric-ui/segmented.webp" alt="Move, Rotate and Scale as joined buttons, with Move chosen" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>segmented(&mut self, selected: &mut usize, options: &[&str]) -> Response</code></p>
        <p>One of a few options as a row of joined buttons. It sets <code>selected</code> to the index clicked.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/segmented-click.mp4" poster="/video/fabric-ui/segmented-click.webp" alt="Rotate, Scale and Move chosen in turn" width="680" height="104"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

## Values

### `slider`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/slider.rs" lang="rust" label="slider"></webui-code>
    <img src="/img/fabric-ui/slider.webp" alt="Volume and Strength sliders, filled to their values" width="380">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>slider(&mut self, value: &mut f32, range: RangeInclusive&lt;f32&gt;, text: &str) -> Response</code></p>
        <p>A value within a range, set by clicking or dragging along it. Drag with the right button for fine adjustment, and hold Shift for finer still. The button at its right end types in an exact value. Its label takes the left of the row: the labels in a panel all take the room the longest needs, between 40% and 60% of the row, so the fields line up.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/slider-drag.mp4" poster="/video/fabric-ui/slider-drag.webp" alt="The Volume slider dragged up and down, then Strength dragged down" width="760" height="154"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `drag_value`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/drag-value.rs" lang="rust" label="drag_value"></webui-code>
    <img src="/img/fabric-ui/drag-value.webp" alt="A Speed value with a range, filled part way, and an Angle value without one" width="380">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>drag_value(&mut self, value: &mut f32, speed: f32, range: Option&lt;RangeInclusive&lt;f32&gt;&gt;, text: &str) -> Response</code></p>
        <p>A value changed by dragging left and right, by <code>speed</code> per point. Shift moves it 10 times faster and Ctrl 10 times slower, and the right button 10 times slower again. It lands on multiples of the step it's dragged in. With a range it stays within it and shows how far along it is; without one it can go anywhere. The button at its right end types in an exact value.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/drag-value-drag.mp4" poster="/video/fabric-ui/drag-value-drag.webp" alt="Speed dragged up and back a little, then Angle dragged down" width="760" height="154"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `combo`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/combo.rs" lang="rust" label="combo"></webui-code>
    <img src="/img/fabric-ui/combo.webp" alt="A Quality dropdown showing Medium" width="380">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>combo(&mut self, text: &str, selected: &mut usize, options: &[&str]) -> Response</code></p>
        <p>A dropdown that sets <code>selected</code> to the index of the option picked. Its list opens above everything else, isn't cut off by the panel it's in, and closes on a pick or a click anywhere else.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/combo-pick.mp4" poster="/video/fabric-ui/combo-pick.webp" alt="The Quality dropdown opened and High picked" width="760" height="300"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `color_edit`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/color-edit.rs" lang="rust" label="color_edit"></webui-code>
    <img src="/img/fabric-ui/color-edit.webp" alt="A Tint row with a blue color swatch" width="380">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>color_edit(&mut self, rgba: &mut [f32; 4], text: &str) -> Response</code></p>
        <p>A swatch for an RGBA color (each part 0 to 1). Clicking it opens a picker: a square for saturation and brightness, a hue bar, and an alpha value. Like a dropdown, it opens above everything and closes on a click elsewhere.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/color-edit-pick.mp4" poster="/video/fabric-ui/color-edit-pick.webp" alt="The Tint swatch opened, the color dragged across the square, and the hue dragged to purple and back" width="760" height="480"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

## Text fields

### `text_edit`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/text-edit.rs" lang="rust" label="text_edit"></webui-code>
    <img src="/img/fabric-ui/text-edit.webp" alt="A Name field holding Faryn, an empty Search field showing its hint, and a count of names entered" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>text_edit(&mut self, text: &mut String, hint: &str) -> Response</code></p>
        <p>A one-line field editing a <code>String</code>, showing its hint while it's empty. It handles the caret, selecting by dragging or with Shift and the arrow keys, Home and End, select all, copy, cut and paste. <code>changed()</code> reports each edit, and <code>lost_focus</code> is set when editing finishes: Enter, Escape, Tab, or a click elsewhere. Copying and pasting go through your app's clipboard (see <a href="/fabric-ui/integration">Custom Widgets and Integration</a>).</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/text-edit-typing.mp4" poster="/video/fabric-ui/text-edit-typing.webp" alt="The Name field clicked, Wyrdloom typed and Enter pressed, the count going up to 1" width="680" height="204"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `text_edit_multiline`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/text-edit-multiline.rs" lang="rust" label="text_edit_multiline"></webui-code>
    <img src="/img/fabric-ui/text-edit-multiline.webp" alt="A Notes field three lines tall holding a sentence wrapped onto two lines" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>text_edit_multiline(&mut self, text: &mut String, hint: &str, rows: usize) -> Response</code></p>
        <p>A field <code>rows</code> lines tall that wraps its text, and takes Enter as a new line rather than the end of editing.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/text-edit-multiline-typing.mp4" poster="/video/fabric-ui/text-edit-multiline-typing.webp" alt="A sentence typed into the Notes field, wrapping onto a second line" width="680" height="180"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

## Tooltips and images

### `tooltip`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/tooltip.rs" lang="rust" label="tooltip"></webui-code>
    <img src="/img/fabric-ui/tooltip.webp" alt="The pointer resting on a Hover me button, with its tooltip below it" width="460">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>tooltip(&mut self, response: &Response, text: &str)</code></p>
        <p>Text that shows near the pointer once it has rested on a widget for the theme's <code>tooltip_delay</code> (half a second by default). Pass it the widget's response. Long text wraps.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/tooltip-hover.mp4" poster="/video/fabric-ui/tooltip-hover.webp" alt="The pointer moving onto the Hover me button, and its tooltip showing a moment later" width="920" height="220"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `image`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/image.rs" lang="rust" label="image"></webui-code>
    <img src="/img/fabric-ui/image.webp" alt="A small texture of colored squares beside the text Any wgpu texture" width="340">
</webui-side-by-side>

<div>
    <p><code>image(&mut self, texture: TextureId, size: Vec2) -> Response</code></p>
        <p>A wgpu texture at the size you give in points. Register the texture with the renderer first: see <a href="/fabric-ui/integration">Custom Widgets and Integration</a>.</p>
</div>

</webui-page-segment>

## What a widget tells you

<webui-page-segment elevation="10">

Every widget returns a `Response`. These are the parts most apps use:

| Part | True when |
|:---|:---|
| `clicked()` | the primary button went down and up on it this frame |
| `changed()` | its value changed this frame |
| `hovered()` | the pointer is over it |
| `double_clicked`, `secondary_clicked` | it was double clicked, or clicked with the right button |
| `is_pointer_down` | it's held down (being dragged) |
| `drag_delta` | how far the pointer moved while held, this frame |
| `has_focus`, `lost_focus` | it has the keyboard, or editing in it just finished |
| `rect` | where it was drawn, in points |

`union` joins two responses into one, for a widget made of several, such as a label and its field. The containers (`group`, `panel`, `frame`, `collapsing`, `tree_node`, `tabs`, `scroll_area`) each have their own section on the [Layout](/fabric-ui/layout) page.

</webui-page-segment>

<webui-flex justify="flex-end">
    <webui-button href="/fabric-ui/layout" theme="primary" end-icon="chevrons-right">Continue to Layout</webui-button>
</webui-flex>
