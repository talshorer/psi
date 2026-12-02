import { interactionState, mapState } from "./state";
import {
    setBoardHeld as mapSetBoardHeld,
    getMapElement,
    clientToMapPoint,
    updateBoard,
    findSnapDelta,
} from "./map";

const svg = getMapElement();

const workspace = (() => {
    const workspace = document.querySelector<HTMLDivElement>("#workspace");

    if (!workspace) {
        throw new Error("Could not find #workspace");
    }

    return workspace!;
})();

function setBoardHeld(boardId: string, held: boolean): void {
    interactionState.heldBoard = held ? boardId : null;
    svg.classList.toggle("dragging", held);
    mapSetBoardHeld(boardId, held);
}

function boardAtPoint(target: EventTarget | null): string | null {
    if (!(target instanceof Element)) {
        return null;
    }

    return target.closest<SVGGElement>(".board")?.dataset.boardId ?? null;
}

workspace.addEventListener("pointerdown", (event) => {
    const boardId = boardAtPoint(event.target);

    if (!boardId) {
        return;
    }

    const board = mapState.boards.find((board) => board.id === boardId);

    if (!board) {
        return;
    }

    setBoardHeld(boardId, true);

    workspace.setPointerCapture(event.pointerId);

    const pointer = clientToMapPoint(event.clientX, event.clientY);
    interactionState.dragOffset = {
        x: board.position.x - pointer.x,
        y: board.position.y - pointer.y,
    };
});

workspace.addEventListener("pointermove", (event) => {
    const boardId = interactionState.heldBoard;

    if (!boardId) {
        return;
    }

    const board = mapState.boards.find((board) => board.id === boardId);

    if (!board) {
        return;
    }

    if (interactionState.dragOffset) {
        const pointer = clientToMapPoint(event.clientX, event.clientY);
        board.position.x = pointer.x + interactionState.dragOffset.x;
        board.position.y = pointer.y + interactionState.dragOffset.y;
        updateBoard(board);
    }
});

function releaseBoard(event: PointerEvent): void {
    const boardId = interactionState.heldBoard;

    if (!boardId) {
        return;
    }

    const board = mapState.boards.find((board) => board.id === boardId);

    if (board) {
        const delta = findSnapDelta(board, mapState.boards);

        if (delta) {
            board.position.x += delta.x;
            board.position.y += delta.y;
            updateBoard(board);
        }
    }

    setBoardHeld(boardId, false);

    if (workspace.hasPointerCapture(event.pointerId)) {
        workspace.releasePointerCapture(event.pointerId);
    }

    interactionState.dragOffset = null;
}

workspace.addEventListener("pointerup", releaseBoard);
workspace.addEventListener("pointercancel", releaseBoard);

svg.addEventListener(
    "wheel",
    (event) => {
        const direction = Math.sign(event.deltaY);
        if (direction === 0) {
            return;
        }

        const boardId = interactionState.heldBoard;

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
