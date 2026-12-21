import { BOARD_SVG_SCALE, insertSvgAsset } from "./svg-assets";
import { board_layouts, renderTray } from "./tray";
import type { LayoutId } from "./types";

const importedLayouts = new Set<string>();

function flashClass(button: HTMLButtonElement, klass: string): void {
    button.classList.add(klass);
    setTimeout(() => button.classList.remove(klass), 1000);
}

export function registerClipboardImport(
    importSvg: (input: string, scale: number) => string,
): void {
    const button = document.querySelector<HTMLButtonElement>(
        "#import-from-clipboard",
    );

    if (!button) {
        throw new Error("Could not find #import-from-clipboard");
    }

    button.addEventListener("click", async () => {
        try {
            const clipboardText = await navigator.clipboard.readText();
            if (importedLayouts.has(clipboardText)) {
                flashClass(button, "already");
                return;
            }

            const svgMarkup = importSvg(clipboardText, BOARD_SVG_SCALE);
            importedLayouts.add(clipboardText);

            const newId = crypto.randomUUID();
            insertSvgAsset(newId, svgMarkup);
            board_layouts.push(newId);
            renderTray(null);
        } catch (error) {
            console.error("Could not import from clipboard", error);
            flashClass(button, "error");
        }
    });
}
