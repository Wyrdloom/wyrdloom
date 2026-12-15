<webui-data data-page-title="{APP_NAME}" data-page-subtitle="" data-page-description="Wyrdloom Studios is the game studio behind Faryn, a voxel action-adventure on our own Rust engine. Play the free early demo on Steam."></webui-data>

<webui-sideimage src="/Logo.webp" alt="Wyrdloom Studios logo: a voxel world half made, its other half arriving on three threads of fate" class="my-3">
    <webui-page-segment class="container">
        <h2>We build worlds, voxel by voxel.</h2>
        <p>Welcome to the official website for Wyrdloom Studios. We are a game development studio hard at work on our first title, Faryn, built on Fabric Engine, our own engine written in Rust. It's still very early, and the first demo is free to play on Steam.</p>
        <webui-flex wrap class="mt-3">
            <webui-button theme="primary" start-icon="steam" href="https://store.steampowered.com/app/4514940/Faryn/">Play the Faryn demo</webui-button>
            <webui-button theme="secondary" href="/faryn">Meet Faryn</webui-button>
            <webui-button theme="tertiary" href="https://www.youtube.com/@wyrdloom">Watch on YouTube</webui-button>
        </webui-flex>
    </webui-page-segment>
</webui-sideimage>

<webui-cards card-width="320">
    <webui-card name="Faryn" theme="primary" link="/faryn">
        <app-voxel-cube color="gold"></app-voxel-cube>
        <p>An action-adventure inspired by the 8-bit and 16-bit classics, with modern graphics and controls. The free demo is on Steam.</p>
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
