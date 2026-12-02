<webui-data data-page-title="Fabric UI Layout" data-page-subtitle="Fabric UI guide" data-page-description="Each Fabric UI layout and container in its own section: rows, columns, groups, panels, frames, sections, trees, scroll areas, tabs, and flowing panels."></webui-data>

<webui-page-segment elevation="10">

A `Ui` places each widget at its cursor and moves the cursor past it: down the page by default. Layout methods run a closure with a child `Ui` placed differently, then reserve the space it used, so they nest as deep as you like.

</webui-page-segment>

## Rows and columns

### `horizontal`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/horizontal.rs" lang="rust" label="horizontal"></webui-code>
    <img src="/img/fabric-ui/horizontal.webp" alt="Three buttons, One, Two and Three, in a row" width="340">
</webui-side-by-side>

<div>
    <p><code>horizontal&lt;R&gt;(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>Places what's inside left to right on one row, and returns what its closure returns.</p>
</div>

</webui-page-segment>

### `horizontal_wrapped`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/horizontal-wrapped.rs" lang="rust" label="horizontal_wrapped"></webui-code>
    <img src="/img/fabric-ui/horizontal-wrapped.webp" alt="Ten small buttons named for kinds of ground, wrapped onto two rows" width="340">
</webui-side-by-side>

<div>
    <p><code>horizontal_wrapped&lt;R&gt;(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>Left to right like <code>horizontal</code>, starting a new row when one is full.</p>
</div>

</webui-page-segment>

### `vertical` and `vertical_sized`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/vertical.rs" lang="rust" label="vertical"></webui-code>
    <img src="/img/fabric-ui/vertical.webp" alt="A texture, then the label Ground over a tile count, then Open and Rename buttons stacked in a column, all in one row" width="340">
</webui-side-by-side>

<div>
    <p><code>vertical&lt;R&gt;(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>Top to bottom again, inside a row: a stack of widgets that sits beside others. <code>vertical_sized</code> makes the stack a set number of points wide.</p>
</div>

</webui-page-segment>

### `indent`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/indent.rs" lang="rust" label="indent"></webui-code>
    <img src="/img/fabric-ui/indent.webp" alt="World, with Layer 2 indented under it and Level 16 indented again" width="340">
</webui-side-by-side>

<div>
    <p><code>indent&lt;R&gt;(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>Moves what's inside in by the theme's <code>indent</code>. Indents nest.</p>
</div>

</webui-page-segment>

### `columns`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/columns.rs" lang="rust" label="columns"></webui-code>
    <img src="/img/fabric-ui/columns.webp" alt="Three equal columns, Models, Maps and Sounds, each with a file count and an Open button" width="380">
</webui-side-by-side>

<div>
    <p><code>columns(&mut self, count: usize, f: impl FnMut(usize, &mut Ui))</code></p>
        <p>Splits the row into equal columns, and runs the closure once for each with its index. The row is as tall as its tallest column.</p>
</div>

</webui-page-segment>

## Containers

### `group`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/group.rs" lang="rust" label="group"></webui-code>
    <img src="/img/fabric-ui/group.webp" alt="A padded, rounded frame holding the label Brush and a Size slider" width="340">
</webui-side-by-side>

<div>
    <p><code>group&lt;R&gt;(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>A padded, rounded frame in the theme's <code>group_bg</code>, as wide as the space it's in and as tall as what's in it.</p>
</div>

</webui-page-segment>

### `panel`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/panel.rs" lang="rust" label="panel"></webui-code>
    <img src="/img/fabric-ui/panel.webp" alt="A panel titled Brush holding a Size slider and a Pressure switch" width="340">
</webui-side-by-side>

<div>
    <p><code>panel&lt;R&gt;(&mut self, title: &str, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>A card with a title bar: a group with a name. A tool's settings are usually a few panels.</p>
</div>

</webui-page-segment>

### `frame`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/frame.rs" lang="rust" label="frame"></webui-code>
    <img src="/img/fabric-ui/frame.webp" alt="A deep purple frame holding a label, with a line below giving its height" width="340">
</webui-side-by-side>

<div>
    <p><code>frame&lt;R&gt;(&mut self, bg: Color, pad: f32, f: impl FnOnce(&mut Ui) -> R) -> (R, Rect)</code></p>
        <p>A frame in any color and padding. It returns its closure's result and its rectangle, for drawing beside it or making the whole frame something to drag.</p>
</div>

</webui-page-segment>

### `collapsing`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/collapsing.rs" lang="rust" label="collapsing"></webui-code>
    <img src="/img/fabric-ui/collapsing.webp" alt="Two sections: Open at first, showing its text, and Closed at first" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>collapsing&lt;R&gt;(&mut self, title: &str, default_open: bool, f: impl FnOnce(&mut Ui) -> R) -> CollapsingResponse&lt;R&gt;</code></p>
        <p>A header that shows or hides what's under it when clicked. It remembers whether it's open, under its title; when a title changes as the app runs (one with a count in it, say), <code>collapsing_with_id</code> remembers it under an id of your own. It returns the header's response, the body's result while open, and whether it's open. To keep sections open or shut from one run of your app to the next, save what <code>Context::open_sections</code> returns and pass it to <code>restore_open_sections</code> at startup.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/collapsing-click.mp4" poster="/video/fabric-ui/collapsing-click.webp" alt="Closed at first opened, showing its text and a line saying it's open, then closed again" width="680" height="300"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `tree_node`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/tree-node.rs" lang="rust" label="tree_node"></webui-code>
    <img src="/img/fabric-ui/tree-node.webp" alt="A tree of Terrain, Actors and Lights, with Terrain open and selected" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>tree_node(&mut self, id_source: impl Hash, label: &str, selected: bool, has_children: bool, default_open: bool, children: impl FnOnce(&mut Ui)) -> Response</code></p>
        <p>One row of a tree: an arrow that opens its children when it has some, and a label drawn as selected or not. The arrow opens and closes the row by itself; clicking the label is yours to act on (here, it selects the row). Children are drawn by their closure, indented, while it's open, and can be tree rows themselves.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/tree-node-click.mp4" poster="/video/fabric-ui/tree-node-click.webp" alt="Actors opened by its arrow, then selected, then Terrain selected again" width="680" height="500"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `scroll_area`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/scroll-area.rs" lang="rust" label="scroll_area"></webui-code>
    <img src="/img/fabric-ui/scroll-area.webp" alt="A list of models in a scroll area, with its scrollbar at the top" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>scroll_area&lt;R&gt;(&mut self, id_source: impl Hash, height: f32, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>A region as tall as you ask (<code>f32::INFINITY</code> fills the rest of its <code>Ui</code>) whose content scrolls with the wheel or by dragging its scrollbar. The wheel scrolls the innermost area under the pointer, so areas can sit inside one another. The offset is remembered under the id you give it.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/scroll-area.mp4" poster="/video/fabric-ui/scroll-area.webp" alt="The list scrolled down with the mouse wheel, then back to the top by dragging its scrollbar" width="680" height="448"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `tabs`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/tabs.rs" lang="rust" label="tabs"></webui-code>
    <img src="/img/fabric-ui/tabs.webp" alt="Three tabs, Scene, Models and Sounds, with Models chosen and its text below" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>tabs(&mut self, selected: &mut usize, names: &[&str]) -> Response</code></p>
        <p>A row of tabs that sets <code>selected</code> to the index clicked. What each tab shows is up to you: draw it for the tab that's chosen.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/tabs-click.mp4" poster="/video/fabric-ui/tabs-click.webp" alt="Models, Sounds and Scene chosen in turn, the text below changing with each" width="680" height="152"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `flow`

<webui-page-segment elevation="10">

<webui-code src="/code/fabric-ui/flow.rs" lang="rust" label="flow"></webui-code>

<img src="/img/fabric-ui/flow.webp" alt="Six panels of sliders, Sun, Sky, Fog, Water, Wind and Rain, flowing into three columns of about the same height" width="760">

<div>
    <p><code>flow&lt;R&gt;(&amp;mut self, id_source: impl Hash, min_column: f32, f: impl FnOnce(&amp;mut Ui) -&gt; R) -&gt; R</code></p>
    <p>Puts the panels and groups placed in it into as many columns as fit, each at least <code>min_column</code> points wide, filling one column before the next so they keep their order, down then across, with the columns about as tall as each other. In a space narrower than two columns, they go one under another, so the same tool works in a narrow sidebar and across a wide window. Fabric Creator's tools are laid out this way.</p>
</div>

</webui-page-segment>

## Changing what's placed

### `add_enabled`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/enabled.rs" lang="rust" label="add_enabled"></webui-code>
    <img src="/img/fabric-ui/enabled.webp" alt="Editing allowed switched off, with the Volume slider and Apply button below it dimmed" width="340">
</webui-side-by-side>

<webui-side-by-side>
    <div>
        <p><code>add_enabled&lt;R&gt;(&mut self, enabled: bool, f: impl FnOnce(&mut Ui) -> R) -> R</code></p>
        <p>Everything inside is drawn dimmed and ignores the pointer while <code>enabled</code> is false.</p>
    </div>
    <webui-loop-video src="/video/fabric-ui/enabled-click.mp4" poster="/video/fabric-ui/enabled-click.webp" alt="Editing allowed switched on, the slider and button below lighting up, then off again" width="680" height="220"></webui-loop-video>
</webui-side-by-side>

</webui-page-segment>

### `push_id`

<webui-page-segment elevation="10">

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/lists.rs" lang="rust" label="push_id"></webui-code>
    <webui-loop-video src="/video/fabric-ui/lists.mp4" poster="/video/fabric-ui/lists.webp" alt="Water unchecked in a list of layers, Ground removed with Water and Trees moving up, and a new layer added" width="680" height="278"></webui-loop-video>
</webui-side-by-side>

<div>
    <p><code>push_id&lt;R&gt;(&amp;mut self, source: impl Hash, f: impl FnOnce(&amp;mut Ui) -&gt; R) -&gt; R</code></p>
    <p>Widgets are told apart from frame to frame by an id, made from their parent's id and their place among the widgets beside them. That works until rows are added, removed or reordered: then a widget's place, and so its id, belongs to another row, and what Fabric UI remembers for it (an open section, a field being edited, a scroll offset) goes to the wrong row. <code>push_id</code> with something that belongs to the row, such as its own id, keeps each row's widgets with that row however the list changes. <code>make_id</code> makes an id of your own the same way, for a widget you build yourself.</p>
</div>

</webui-page-segment>

### More than one panel

<webui-page-segment elevation="10">

A frame can hold as many `Ui`s as you have panels. Use `begin_frame`, then `ui` for each, then `end_frame` in place of `run`:

<webui-code lang="rust" label="Two panels in one frame">
ctx.begin_frame(input);
let mut left = ctx.ui(left_rect, "tools");
draw_tools(&mut left, &mut app);
let mut right = ctx.ui(right_rect, "properties");
draw_properties(&mut right, &mut app);
let output = ctx.end_frame();
</webui-code>

To place a `Ui` anywhere inside another, `child_ui` and `child_ui_clipped` (whose drawing is cut to its rectangle) make one in a rectangle you choose, without reserving any space for it. `add_space` leaves a gap along the layout's direction.

</webui-page-segment>

<webui-flex justify="flex-end">
    <webui-button href="/fabric-ui/theming" theme="primary" end-icon="chevrons-right">Continue to Theming</webui-button>
</webui-flex>
