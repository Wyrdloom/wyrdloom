// The Faryn and Pocket Goo pages show pictures kept on those games' own sites, the only copies. The harness answers
// other sites' requests with nothing, so without this the screenshots would show broken images.
const pictures = /^https:\/\/www\.(pocketgoo|farynthegame)\.com\/[^?]*\.(webp|svg|png)$/;

export async function setup(page) {
    await page.route(pictures, route => route.continue());
}
