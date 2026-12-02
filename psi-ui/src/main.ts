import { mapState } from "./state";
import { renderBoards } from "./map";
import "./interaction";
import initializeWasm, { layout_svg } from "./wasm/pkg/psi_wasm.js"
import type { LayoutId } from "./types";
import { renderTray } from "./tray";
import { registerEventListeners } from "./interaction";

await initializeWasm()

const renderSvg = (layout: LayoutId, scale: number) => layout_svg({ layout: layout, scale: scale });

renderBoards(mapState.boards, renderSvg);
renderTray(renderSvg);
registerEventListeners(renderSvg);
