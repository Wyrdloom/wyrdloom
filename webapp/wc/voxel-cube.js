"use strict"
{
    // Faces of each cube color (top, left, right), from the logo's voxels.
    const colors = {
        gold: ['#e4d49a', '#c9a64e', '#8a6a1f'],
        green: ['#73b085', '#4c9438', '#236637'],
        purple: ['#c59ccd', '#a571b0', '#70297f'],
        blue: ['#9cc0ec', '#3f7fd0', '#24508f'],
    };
    /** A single voxel cube, drawn in one of the logo's colors. It is decoration, so screen readers skip it. */
    webui.define("app-voxel-cube", {
        attr: ['color', 'size'],
        constructor() {
            const t = this;
            t._faces = t.template.querySelectorAll('path');
        },
        attrChanged(property, value) {
            const t = this;
            switch (property) {
                case 'color':
                    t.paint();
                    break;
                case 'size':
                    t.style.setProperty('--cube-size', webui.pxIfNumber(value));
                    break;
            }
        },
        connected() {
            const t = this;
            t.setAttribute('aria-hidden', 'true');
            t.paint();
        },
        paint() {
            const t = this;
            const faces = colors[t.color] || colors.gold;
            t._faces.forEach((face, index) => { face.setAttribute('fill', faces[index]); });
        },
        shadowTemplate: `
<svg viewBox="0 0 28 28"><path d="M14 2 26 8 14 14 2 8Z"/><path d="M2 8 14 14 14 26 2 20Z"/><path d="M26 8 14 14 14 26 26 20Z"/></svg>
<style type="text/css">
:host { display:inline-block; width:var(--cube-size, 28px); height:var(--cube-size, 28px); flex:0 0 auto; }
svg { display:block; width:100%; height:100%; }
</style>
`
    });
}
