<webui-data data-page-title="{APP_NAME}" data-page-subtitle="" data-page-description="Wyrdloom Studios makes Faryn, an action-adventure with a free demo on Steam, and Pocket Goo, small free games for your browser."></webui-data>

<webui-sideimage src="/Logo.webp" alt="Wyrdloom Studios logo: a voxel world half made, its other half arriving on three threads of fate" class="my-3">
    <webui-page-segment class="container">
        <h2>We build worlds from the ground up.</h2>
        <p>Welcome to the official website for Wyrdloom Studios. We are a game development studio hard at work on Faryn, built on Fabric Engine, our own engine written in Rust, which we're overhauling toward more realistic visuals and animations. It's still very early, and the first demo is free to play on Steam.</p>
        <p>Only have a minute? Pocket Goo is our home for small games that play right in your browser, free and with nothing to install.</p>
        <webui-flex wrap class="mt-3">
            <webui-button theme="primary" start-icon="steam" href="https://store.steampowered.com/app/4514940/Faryn/">Play the Faryn demo</webui-button>
            <webui-button theme="secondary" href="https://www.pocketgoo.com">Play Pocket Goo</webui-button>
            <webui-button theme="tertiary" href="https://www.youtube.com/@wyrdloom">Watch on YouTube</webui-button>
        </webui-flex>
    </webui-page-segment>
</webui-sideimage>

<webui-cards card-width="320">
    <webui-card name="Faryn" theme="primary" link="/faryn">
        <app-voxel-cube color="gold"></app-voxel-cube>
        <p>An action-adventure inspired by the 8-bit and 16-bit classics, with modern graphics and controls. The free demo is on Steam.</p>
    </webui-card>
    <webui-card name="Pocket Goo" theme="info" link="/pocket-goo">
        <app-voxel-cube color="blue"></app-voxel-cube>
        <p>Small games for short breaks: puzzles, words, cards, and arcade games, free in your browser on a phone, tablet, or computer.</p>
    </webui-card>
    <webui-card name="Fabric Engine" theme="secondary" link="/fabric">
        <app-voxel-cube color="green"></app-voxel-cube>
        <p>Our in-house game engine, built from the ground up in Rust.</p>
    </webui-card>
    <webui-card name="Devlog" theme="tertiary" link="https://www.youtube.com/@wyrdloom">
        <app-voxel-cube color="purple"></app-voxel-cube>
        <p>How it's made, on our YouTube channel.</p>
    </webui-card>
</webui-cards>

## Play one now

<webui-cards card-width="300">
    <webui-card name="Gloop" theme="primary" link="https://www.pocketgoo.com/games/gloop" image="https://www.pocketgoo.com/img/games/gloop/preview.webp">
        <p>Merge matching number blobs, two at a time, until only one is left.</p>
    </webui-card>
    <webui-card name="Sinking Stones" theme="secondary" link="https://www.pocketgoo.com/games/sinking-stones" image="https://www.pocketgoo.com/img/games/sinking-stones/preview.webp">
        <p>Hop across a pond of stones that sink behind you, until only one is left.</p>
    </webui-card>
    <webui-card name="Stack Up" theme="tertiary" link="https://www.pocketgoo.com/games/stack-up" image="https://www.pocketgoo.com/img/games/stack-up/preview.webp">
        <p>Drop each sliding block onto the tower. Whatever hangs over is cut off.</p>
    </webui-card>
</webui-cards>
