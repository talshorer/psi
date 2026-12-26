import { interactionState, mapState } from "./state";
import {
    setBoardHeld as mapSetBoardHeld,
    getMapElement,
    clientToMapPoint,
    updateBoard,
    findSnapDelta,
    renderBoards,
    removeBoardElement,
} from "./map";
import type { Board, BoardId, LayoutId, Point } from "./types";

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
    const boards = document.elementsFromPoint(event.clientX, event.clientY)
        .map(element => element.closest<SVGGElement>(".board"))
        .filter((element): element is SVGGElement => element !== null)
        .map(element => {
            const matrix = element.getScreenCTM()!;
            const bbox = element.getBBox();
            const center = new DOMPoint(
                bbox.x + bbox.width / 2,
                bbox.y + bbox.height / 2
            ).matrixTransform(matrix);
            const dx = center.x - event.clientX;
            const dy = center.y - event.clientY;
            return { dss: dx * dx + dy * dy, boardId: element.dataset.boardId! };
        });

    if (boards.length === 0) {
        return;
    }

    const boardId = boards
        .reduce((best, current) => (current.dss < best.dss ? current : best))
        .boardId;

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

function clickTray(event: PointerEvent): void {
    const template = event.target instanceof Element
        ? event.target.closest<HTMLElement>(".board-template")
        : null;

    if (!template) {
        return;
    }

    const pointer = clientToMapPoint(event.clientX, event.clientY);
    const id = crypto.randomUUID();
    const board = {
        id: id,
        layout: template.dataset.layout as LayoutId,
        position: pointer,
        rotation: 0
    };
    mapState.boards.push(board);
    workspace.setPointerCapture(event.pointerId);
    // TODO can we not rerender everything every time?
    renderBoards(mapState.boards);
    startDrag(board, id, "tray", pointer);
}

function dragBoard(event: PointerEvent): void {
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
}

function panMapAnchor(event: PointerEvent): Point {
    return { x: event.clientX, y: event.clientY };
}

function panMapStart(event: PointerEvent): void {
    // if (!event.ctrlKey || interactionState.drag !== null) {
    if (interactionState.drag !== null) {
        return;
    }

    event.preventDefault();
    interactionState.pan = {
        pointerId: event.pointerId,
        anchorClient: panMapAnchor(event),
    };
    svg.classList.add("panning");
    svg.setPointerCapture(event.pointerId);
}

function panMapMove(event: PointerEvent): void {
    const pan = interactionState.pan;

    if (!pan || pan.pointerId !== event.pointerId) {
        return;
    }

    const { x, y, width, height } = svg.viewBox.baseVal;
    setViewBox(
        x + pan.anchorClient.x - event.clientX,
        y + pan.anchorClient.y - event.clientY,
        width,
        height,
    )
    pan.anchorClient = panMapAnchor(event)
}

function panMapStop(event: PointerEvent): void {
    const pan = interactionState.pan;

    if (!pan || pan.pointerId !== event.pointerId) {
        return;
    }

    interactionState.pan = null;
    svg.classList.remove("panning");
}

function removeBoard(board: Board): void {
    const index = mapState.boards.findIndex((b) => b.id === board.id);
    if (index !== -1) {
        mapState.boards.splice(index, 1);
    }
    removeBoardElement(board.id);
}

function releaseBoard(board: Board): void {
    const delta = findSnapDelta(board, mapState.boards);

    if (delta) {
        board.position.x += delta.x;
        board.position.y += delta.y;
        updateBoard(board);
    }
}

function releaseDrag(event: PointerEvent): void {
    const drag = interactionState.drag;

    if (!drag) {
        return;
    }

    const board = mapState.boards.find((board) => board.id === drag.boardId);

    if (board) {
        const tray = event.type === "pointerup"
            ? document.elementFromPoint(event.clientX, event.clientY)?.closest("#board-tray")
            : null;
        if (tray) {
            removeBoard(board);
        } else {
            releaseBoard(board);
        }
    }

    setBoardHeld(drag.boardId, false);
    interactionState.drag = null;
}

function releasePointer(event: PointerEvent): void {
    releaseDrag(event);
    panMapStop(event);

    if (workspace.hasPointerCapture(event.pointerId)) {
        workspace.releasePointerCapture(event.pointerId);
    }
}

function rotateBoard(boardId: BoardId, direction: number): void {
    const board = mapState.boards.find((board) => board.id === boardId);

    if (!board) {
        return;
    }

    board.rotation += direction * 15;
    updateBoard(board);
}

function setViewBox(x: number, y: number, width: number, height: number) {
    svg.setAttribute("viewBox", `${x} ${y} ${width} ${height}`);
}

function zoom(at: Point, direction: number): void {
    const { x, y, width, height } = svg.viewBox.baseVal;
    const factor = Math.exp(direction / 10);
    const newX = at.x - (at.x - x) * factor;
    const newY = at.y - (at.y - y) * factor;
    const newWidth = width * factor;
    const newHeight = height * factor;
    setViewBox(newX, newY, newWidth, newHeight);
}

export function registerEventListeners(): void {
    workspace.addEventListener("pointerdown", (event) => {
        if (event.button === 0) {
            clickBoard(event);
            clickTray(event);
        } else if (event.button === 1) {
            panMapStart(event);
            if (!event.ctrlKey) {

            }
        }
    });

    workspace.addEventListener("pointermove", (event) => {
        dragBoard(event);
        panMapMove(event)
    });

    workspace.addEventListener("pointerup", releasePointer);
    workspace.addEventListener("pointercancel", releasePointer);

    (() => {
        const bounds = svg.getBoundingClientRect();
        setViewBox(0, 0, bounds.width, bounds.height);
    })()

    svg.addEventListener(
        "wheel",
        (event) => {
            const direction = Math.sign(event.deltaY);
            if (direction === 0) {
                return;
            }

            const boardId = interactionState.drag?.boardId;

            if (boardId) {
                rotateBoard(boardId, direction);
            } else if (event.ctrlKey) {
                zoom(clientToMapPoint(event.clientX, event.clientY), direction);
            } else {
                return;
            }

            event.preventDefault();
        },
        { passive: false },
    );
}
