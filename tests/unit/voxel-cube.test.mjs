import { test, expect, openPage } from './support/site.mjs';

const faces = cube => cube.evaluate(el => [...el.shadowRoot.querySelectorAll('path')].map(p => p.getAttribute('fill')));

test('app-voxel-cube draws a cube in the color it is given, hidden from screen readers', async ({ page }) => {
    await openPage(page, '/');
    const cubes = page.locator('app-voxel-cube');
    await expect(cubes).toHaveCount(4);
    await expect(cubes.first()).toHaveAttribute('aria-hidden', 'true');
    await expect.poll(() => faces(page.locator('app-voxel-cube[color="green"]'))).toEqual(['#73b085', '#4c9438', '#236637']);
});

test('app-voxel-cube repaints when its color changes, and falls back to gold', async ({ page }) => {
    await openPage(page, '/');
    const cube = page.locator('app-voxel-cube').first();
    await cube.evaluate(el => el.setAttribute('color', 'purple'));
    await expect.poll(() => faces(cube)).toEqual(['#c59ccd', '#a571b0', '#70297f']);
    await cube.evaluate(el => el.setAttribute('color', 'unknown'));
    await expect.poll(() => faces(cube)).toEqual(['#e4d49a', '#c9a64e', '#8a6a1f']);
});
