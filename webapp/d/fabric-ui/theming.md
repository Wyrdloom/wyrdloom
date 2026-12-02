<webui-data data-page-title="Fabric UI Theming" data-page-subtitle="Fabric UI guide" data-page-description="Change Fabric UI's colors, button styles, sizes, spacing, fonts, and scale, with the default theme and a custom one side by side."></webui-data>

<webui-page-segment elevation="10">

Every color, size and space a widget uses comes from the `Theme` in the `Context`, `ctx.theme`. Change it once at startup for your app's look, or at any time between frames: widgets read it as they're drawn.

</webui-page-segment>

## The default theme and a custom one

<webui-page-segment elevation="10">

<webui-side-by-side>
    <img src="/img/fabric-ui/theme-default.webp" alt="A Brush panel in the default dark theme: blue accents, gray buttons, rounded corners" width="340">
    <img src="/img/fabric-ui/theme-custom.webp" alt="The same Brush panel in a custom theme: a violet-black background, a purple header, green buttons, purple selections, a gold slider, and square corners" width="340">
</webui-side-by-side>

The same panel in the default theme (`Theme::dark()`, close to Fabric Creator's own look) and in a theme made from our studio's colors, with these changes:

<webui-code src="/code/fabric-ui/theme-custom.rs" lang="rust" label="A custom theme"></webui-code>

Colors are linear RGBA, each part from 0 to 1, which is why the dark colors above are such small numbers: `Color::rgb`, `Color::rgba`, `alpha` for the same color at another opacity, and `lerp` to mix two. `ButtonStyle::from_color` makes a button's look in each state (idle, hovered, pressed and disabled) from one color and its text color.

</webui-page-segment>

## What the theme sets

<webui-page-segment elevation="10">

| Field | What it colors or sizes |
|:---|:---|
| `panel_bg` | the background you paint behind a UI (`ui.paint_rect(rect, ui.theme().panel_bg, 0.0)`, as the examples do) |
| `group_bg`, `header_bg` | groups and panels, and panels' title bars and section headers |
| `text`, `weak_text`, `strong_text` | text, dimmer text, and brighter text |
| `accent` | slider fills, checked boxes, and other highlights |
| `separator` | lines and outlines |
| `field_bg`, `field_bg_hovered`, `field_border_focused` | text and value fields |
| `selection` | selected text |
| `scrollbar`, `scrollbar_hovered` | scrollbars |
| `tooltip_bg`, `popup_bg` | tooltips, and dropdowns and the color picker |
| `button`, `button_on`, `danger` | `ButtonStyle`s for buttons, buttons that are switched on (tabs, segments, toggles), and red ones |
| `text_size`, `small_text_size`, `heading_size` | text sizes, in points |
| `radius` | how round corners are (0 for square) |
| `item_spacing` | the space between widgets, across and down |
| `button_padding`, `group_padding` | the space inside buttons and fields, and inside groups and panels |
| `row_height` | how tall buttons, fields and sliders are |
| `indent` | how far `indent` and tree rows move in |
| `scrollbar_width` | how wide scrollbars are |
| `tooltip_delay` | seconds the pointer rests on a widget before its tooltip shows |

</webui-page-segment>

## Fonts

<webui-page-segment elevation="10">

Fabric UI draws text from real fonts through a glyph atlas, which it fills as characters are first used and uploads when it changes. Noto Sans is built in as `FontId::DEFAULT`, and widgets draw their text in it. Add your own TTF or OTF fonts to draw text of your own in them:

<webui-code lang="rust" label="A font of your own">
let title_font = ctx.fonts.add_font(include_bytes!("fonts/Title.ttf"))?;

// Later, in a frame:
let galley = ui.layout_text_in("Faryn", title_font, 32.0, None);
let at = ui.allocate(galley.size).min;
ui.paint_galley(at, &galley, ui.theme().strong_text);
</webui-code>

A `Galley` is laid-out text: its `size`, its rows, and where each character is. `layout_text` does the same in the default font, and wraps at the width you give it.

</webui-page-segment>

## Scale

<webui-page-segment elevation="10">

Sizes in the theme, like everything else in Fabric UI, are in points. `ctx.set_pixels_per_point` sets how many screen pixels make a point (the window's scale factor), so a UI is the same size on every screen, and its text is drawn again at the new size whenever the scale changes, so it stays sharp. The pictures on these pages are drawn at two pixels per point.

</webui-page-segment>

<webui-flex justify="flex-end">
    <webui-button href="/fabric-ui/integration" theme="primary" end-icon="chevrons-right">Continue to Custom Widgets and Integration</webui-button>
</webui-flex>
