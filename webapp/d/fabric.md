<webui-data data-page-title="Fabric Engine" data-page-subtitle="" data-page-description="Fabric Engine is the in-house game engine Wyrdloom builds in Rust, and why owning the technology lets the studio shape its games and tools."></webui-data>

<webui-page-segment elevation="10">
    Fabric Engine is our in-house game engine, built from the ground up in Rust to provide a powerful and efficient platform for game and tool development.

    We have a specific look and feel we want to achieve with our games, and by building our own engine, we have complete control over the technology and features that we use to create our games. This allows us to optimize performance, create custom tools and workflows, and implement unique features that are tailored to our specific needs.
</webui-page-segment>

<webui-page-segment elevation="10">
    <h2>Fabric Creator</h2>
    <p>Fabric Creator is our desktop editor, built on Fabric Engine. Every model, map, and room in Faryn is made and tested in it, drawn by the same renderer the game uses.</p>
    <webui-gallery card-width="150">
        <webui-image-stack title="Fabric Creator's Game view" rotate offset-x="48" offset-y="36">
            <img src="/img/fabric/creator-game-render.webp" alt="Fabric Creator's Render View, playing Faryn in the Game view">
            <img src="/img/fabric/creator-game-tools.webp" alt="Fabric Creator's toolbox in the Game view: game, project, tile map, model, and studio tools side by side">
        </webui-image-stack>
        <webui-image-stack title="Fabric Creator's Map view" rotate offset-x="48" offset-y="36">
            <img src="/img/fabric/creator-map-render.webp" alt="Fabric Creator's Render View, painting the world's tile map">
            <img src="/img/fabric/creator-map-tools.webp" alt="Fabric Creator's toolbox in the Map view, with the tile map's layers, brush, and palette">
        </webui-image-stack>
        <webui-image-stack title="Fabric Creator's Model view" rotate offset-x="48" offset-y="36">
            <img src="/img/fabric/creator-goblin-render.webp" alt="Fabric Creator's Render View, showing the goblin model">
            <img src="/img/fabric/creator-goblin-tools.webp" alt="Fabric Creator's toolbox in the Model view, with the goblin's creature settings and hitboxes">
        </webui-image-stack>
        <webui-image-stack title="Fabric Creator's Studio" rotate offset-x="48" offset-y="36">
            <img src="/img/fabric/creator-studio-render.webp" alt="Fabric Creator's Render View, posing the armor for its picture in the game's manual">
            <img src="/img/fabric/creator-studio-tools.webp" alt="Fabric Creator's toolbox in the Studio view">
        </webui-image-stack>
    </webui-gallery>
</webui-page-segment>

<webui-page-segment elevation="10">
    Fabric Engine is currently in the early stages of development, and is in the middle of a major overhaul toward more realistic visuals and animations. We are focused on building out the core systems and features that will form the foundation of our engine. This includes things like rendering, physics, input handling, and more. We are also working on creating a robust set of tools and workflows to make it easy for our team to create and iterate on game content.

    Look forward to updates on the development of Fabric Engine, and stay tuned for more information on how we are using it to create our games and tools!
</webui-page-segment>

<webui-page-segment elevation="10">
    <h2>Open source crates</h2>
    <p>The engine itself is ours alone, but the libraries we build for it that are useful anywhere are open source and on crates.io: Fabric UI for interfaces, Fabric Media for audio and video, Fabric Recorder for recording video, and Fabric Highlight for syntax highlighting.</p>
    <webui-flex wrap class="mt-3">
        <webui-button theme="primary" href="/fabric-crates">See every Fabric crate</webui-button>
    </webui-flex>
</webui-page-segment>
