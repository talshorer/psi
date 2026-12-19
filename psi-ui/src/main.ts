import { mapState } from "./state";
import { renderBoards } from "./map";
import "./interaction";
import initializeWasm, { json5_svg, layout_svg } from "./wasm/pkg/psi_wasm.js"
import type { LayoutId } from "./types";
import { renderTray } from "./tray";
import { registerEventListeners } from "./interaction";
import { registerClipboardImport } from "./clipboard-import";

await initializeWasm()

const renderSvg = (layout: LayoutId, scale: number) => layout_svg({ layout: layout, scale: scale });
const importSvg = (json5: string, scale: number) => json5_svg({ json5: json5, scale: scale });

renderTray(renderSvg);
renderBoards(mapState.boards);
registerEventListeners();
registerClipboardImport(importSvg);
