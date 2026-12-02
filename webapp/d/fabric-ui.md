<webui-data data-page-title="Fabric UI" data-page-subtitle="The widget library behind Fabric Creator" data-page-description="Fabric UI is our immediate-mode GUI library for Rust desktop tools, drawn with wgpu. Guides, examples, pictures, and videos of every widget."></webui-data>

<webui-page-segment elevation="10">

Fabric UI is the widget library we built for our own tools: an immediate-mode GUI for Rust desktop apps, drawn with [wgpu](https://wgpu.rs). Fabric Creator's tool panels are made with it, and Faryn draws its on-screen text with it. It started inside Fabric Engine, and it's now a library of its own that any Rust project can use. It needs nothing beyond `wgpu`, `fontdue` and `bytemuck`, plus `winit` if you want its window input adapter.

Every picture and video in these guides is drawn by Fabric UI itself, and the code beside each one is the code that drew it.

<webui-side-by-side>
    <webui-loop-video src="/video/fabric-ui/overview-tour.mp4" poster="/video/fabric-ui/overview-tour.webp" alt="A Fabric UI panel in use: a toggle switched on, a slider and a value dragged, a preset picked from a dropdown, and a segment chosen" width="840" height="960"></webui-loop-video>
    <div>
        <h3>What's in it</h3>
        <ul>
            <li><strong>Widgets:</strong> labels and headings, buttons, checkboxes, toggles, radio buttons, segmented choices, sliders, drag values, text fields, dropdowns, a color picker, tooltips, and images.</li>
            <li><strong>Layout:</strong> rows, wrapped rows, columns, indents, groups, panels, collapsing sections, trees, tabs, scroll areas, and panels that flow into as many columns as fit.</li>
            <li><strong>Text</strong> from real fonts in a glyph atlas, with Noto Sans built in and your own TTF or OTF fonts added beside it.</li>
            <li><strong>A theme</strong> that sets every color, size and space, and <strong>sharp drawing at any scale</strong>, since sizes are in points.</li>
            <li><strong>Custom widgets</strong> from the same pieces the built-in ones use: reserve space, read the pointer, and paint.</li>
            <li><strong>One render pass</strong> per frame, through <code>UiRenderer</code>, into any wgpu texture or window surface.</li>
        </ul>
    </div>
</webui-side-by-side>

</webui-page-segment>

## How it works

<webui-page-segment elevation="10">

Immediate mode means there's no tree of widget objects to build and keep in step with your data. Each frame, your code describes the UI from your own state, and each widget call tells you at once what the user did with it: whether a button was clicked, or a slider changed the value you passed it. Fabric UI keeps only what widgets need between frames, such as which field has focus and which sections are open.

<webui-side-by-side>
    <webui-code src="/code/fabric-ui/overview.rs" lang="rust" label="The panel in the video"></webui-code>
    <img src="/img/fabric-ui/overview.webp" alt="A Lighting panel drawn by Fabric UI, with tabs, a checkbox, a toggle, a slider, a drag value, a color, a dropdown, segments and buttons" width="420">
</webui-side-by-side>

</webui-page-segment>

## The guides

<webui-page-segment elevation="10">

1. [Getting Started](/fabric-ui/getting-started): add Fabric UI to a project and open a window with a working panel.
2. [Widgets](/fabric-ui/widgets): every widget, with the code, a picture, and what it tells you back.
3. [Layout](/fabric-ui/layout): rows, columns, panels, sections, trees, scrolling, and lists that change.
4. [Theming](/fabric-ui/theming): colors, sizes, fonts, and scale.
5. [Custom Widgets and Integration](/fabric-ui/integration): your own widgets, input, clipboard, rendering, and textures.

Its source is on GitHub at [github.com/Wyrdloom/FabricUI](https://github.com/Wyrdloom/FabricUI).

</webui-page-segment>

<webui-flex justify="flex-end">
    <webui-button href="/fabric-ui/getting-started" theme="primary" end-icon="chevrons-right">Get started</webui-button>
</webui-flex>
