import type { LayoutId } from "./types";

export const BOARD_SVG_SCALE = 150;

export interface SvgAsset {
    url: string;
    width: number;
    height: number;
}

type RenderSvg = (layout: LayoutId, scale: number) => string;

const assets = new Map<LayoutId, SvgAsset>();

export function getSvgAsset(layout: LayoutId, renderSvg: RenderSvg): SvgAsset {
    const cached = assets.get(layout);

    if (cached) {
        return cached;
    }

    const svgMarkup = renderSvg(layout, BOARD_SVG_SCALE);
    const sourceDoc = new DOMParser().parseFromString(svgMarkup, "image/svg+xml");
    const root = sourceDoc.documentElement as unknown as SVGSVGElement;

    if (root.localName !== "svg") {
        throw new Error(`Could not render SVG for layout ${layout}`);
    }

    const { width, height } = root.viewBox.baseVal;
    const asset = {
        url: URL.createObjectURL(new Blob([svgMarkup], { type: "image/svg+xml" })),
        width,
        height,
    };

    assets.set(layout, asset);
    return asset;
}
