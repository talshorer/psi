import { interactionState, mapState } from "./state";
import {
    setBoardHeld as mapSetBoardHeld,
    getMapElement,
    clientToMapPoint,
    updateBoard,
    findSnapDelta,
} from "./map";
import type { Board, Point } from "./types";

const svg = getMapElement();

const workspace = (() => {
    const workspace = document.querySelector<HTMLDivElement>("#workspace");

    if (!workspace) {
        throw new Error("Could not find #workspace");
    }

    return workspace!;
})();

function setBoardHeld(boardId: string, held: boolean): void {
    svg.classList.toggle("dragging", held);
    mapSetBoardHeld(boardId, held);
}

function startDrag(
    board: Board,
    boardId: string,
    origin: "map" | "tray",
    pointer: Point,
): void {
    interactionState.drag = {
        boardId,
        origin,
        offset: {
            x: board.position.x - pointer.x,
            y: board.position.y - pointer.y,
        },
    };

    setBoardHeld(boardId, true);
}

function clickBoard(event: PointerEvent): void {
    const boardId = event.target instanceof Element
        ? event.target.closest<SVGGElement>(".board")?.dataset.boardId
        : null;

    if (!boardId) {
        return;
    }

    const board = mapState.boards.find((board) => board.id === boardId);

    if (!board) {
        return;
    }

    const pointer = clientToMapPoint(event.clientX, event.clientY);
    startDrag(board, boardId, "map", pointer);
    workspace.setPointerCapture(event.pointerId);
}

function releaseBoard(event: PointerEvent): void {
    const drag = interactionState.drag;

    if (!drag) {
        return;
    }

    const board = mapState.boards.find((board) => board.id === drag.boardId);

    if (board) {
        const delta = findSnapDelta(board, mapState.boards);

        if (delta) {
            board.position.x += delta.x;
            board.position.y += delta.y;
            updateBoard(board);
        }
    }

    setBoardHeld(drag.boardId, false);

    if (workspace.hasPointerCapture(event.pointerId)) {
        workspace.releasePointerCapture(event.pointerId);
    }

    interactionState.drag = null;
}

export function registerEventListeners(): void {
    workspace.addEventListener("pointerdown", (event) => {
        clickBoard(event);
    });

    workspace.addEventListener("pointermove", (event) => {
        const drag = interactionState.drag;

        if (!drag) {
            return;
        }

        const board = mapState.boards.find((board) => board.id === drag.boardId);

        if (!board) {
            return;
        }

        const pointer = clientToMapPoint(event.clientX, event.clientY);
        board.position.x = pointer.x + drag.offset.x;
        board.position.y = pointer.y + drag.offset.y;
        updateBoard(board);
    });

    workspace.addEventListener("pointerup", releaseBoard);
    workspace.addEventListener("pointercancel", releaseBoard);

    svg.addEventListener(
        "wheel",
        (event) => {
            const direction = Math.sign(event.deltaY);
            if (direction === 0) {
                return;
            }

            const boardId = interactionState.drag?.boardId;

            if (!boardId) {
                return;
            }

            event.preventDefault();

            const board = mapState.boards.find((board) => board.id === boardId);

            if (!board) {
                return;
            }

            board.rotation += direction * 15;
            updateBoard(board);
        },
        { passive: false },
    );
}
