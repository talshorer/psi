import type { LayoutId } from "./types";

const BOARD_LAYOUTS: LayoutId[] = ["A", "B", "C", "D", "E", "F", "G", "H"];

const TRAY_SCALE = 60;

export function renderTray(
    renderSvg: (board: LayoutId, scale: number) => string,
): void {
    const tray = document.querySelector<HTMLDivElement>("#board-tray-items");

    if (!tray) {
        throw new Error("Could not find #board-tray-items");
    }

    tray.replaceChildren();

    for (const layout of BOARD_LAYOUTS) {
        const card = document.createElement("div");
        card.classList.add("board-template");
        card.dataset.layout = layout;

        const image = document.createElement("img");
        image.alt = `Layout ${layout}`;
        image.src = URL.createObjectURL(
            new Blob([renderSvg(layout, TRAY_SCALE)], { type: "image/svg+xml" }),
        );

        card.append(image);
        tray.appendChild(card);
    }
}
