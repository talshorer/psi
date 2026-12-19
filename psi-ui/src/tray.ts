import type { LayoutId } from "./types";
import { BOARD_SVG_SCALE, getSvgAsset } from "./svg-assets";

export var board_layouts: LayoutId[] = ["A", "B", "C", "D", "E", "F", "G", "H"];

const TRAY_SCALE = 60;

export function renderTray(
    renderSvg: ((board: LayoutId, scale: number) => string) | null,
): void {
    const tray = document.querySelector<HTMLDivElement>("#board-tray-items");

    if (!tray) {
        throw new Error("Could not find #board-tray-items");
    }

    tray.replaceChildren();

    for (const layout of board_layouts) {
        const card = document.createElement("div");
        card.classList.add("board-template");
        card.dataset.layout = layout;
        card.setAttribute("aria-label", `Add layout ${layout}`);

        const image = document.createElement("img");
        image.alt = `Layout ${layout}`;
        const asset = getSvgAsset(layout, renderSvg)!;
        const previewScale = TRAY_SCALE / BOARD_SVG_SCALE;
        image.src = asset.url;
        image.style.width = `${asset.width * previewScale}px`;
        image.style.height = `${asset.height * previewScale}px`;
        image.draggable = false;

        card.append(image);
        tray.appendChild(card);
    }
}
