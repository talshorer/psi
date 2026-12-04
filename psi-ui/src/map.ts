import type { Board, BoardEdge, LayoutId, Point } from "./types";
import { BOARD_SVG_SCALE, getSvgAsset, type SvgAsset } from "./svg-assets";

const SVG_NS = "http://www.w3.org/2000/svg";

function createBoardElement(board: Board, asset: SvgAsset): SVGGElement {
    const group = document.createElementNS(SVG_NS, "g");
    group.dataset.boardId = board.id;
    group.classList.add("board");

    const image = document.createElementNS(SVG_NS, "image");
    image.setAttribute("href", asset.url);
    image.setAttribute("x", `${-asset.width / 2}`);
    image.setAttribute("y", `${-asset.height / 2}`);
    image.setAttribute("width", `${asset.width}`);
    image.setAttribute("height", `${asset.height}`);
    group.appendChild(image);

    updateBoardElement(group, board);
    return group;
}

function updateBoardElement(group: SVGGElement, board: Board): void {
    group.setAttribute(
        "transform",
        `translate(${board.position.x} ${board.position.y}) rotate(${board.rotation})`,
    );
}

export function renderBoards(
    boards: Board[],
    renderSvg: (layout: LayoutId, scale: number) => string,
): void {
    const svg = document.querySelector<SVGSVGElement>("#boards");

    if (!svg) {
        throw new Error("Could not find #boards");
    }

    svg.replaceChildren();

    for (const board of boards) {
        svg.appendChild(createBoardElement(board, getSvgAsset(board.layout, renderSvg)));
    }
}


export function getMapElement(): SVGSVGElement {
    const svg = document.querySelector<SVGSVGElement>("#map");

    if (!svg) {
        throw new Error("Could not find #map");
    }

    return svg;
}

export function clientToMapPoint(clientX: number, clientY: number): Point {
    const svg = getMapElement();
    const screenMatrix = svg.getScreenCTM();

    if (!screenMatrix) {
        throw new Error("Could not get the map's screen transform");
    }

    const point = svg.createSVGPoint();
    point.x = clientX;
    point.y = clientY;

    const mapPoint = point.matrixTransform(screenMatrix.inverse());
    return { x: mapPoint.x, y: mapPoint.y };
}

function getBoardElement(boardId: string): SVGGElement | null {
    const svg = getMapElement();
    return svg.querySelector<SVGGElement>(`[data-board-id="${boardId}"]`);
}

export function updateBoard(board: Board): void {
    const group = getBoardElement(board.id);
    if (!group) {
        throw new Error(`Could not find board ${board.id}`);
    }

    updateBoardElement(group, board);
}

export function setBoardHeld(boardId: string, held: boolean): void {
    const group = getBoardElement(boardId);
    if (!group) {
        return;
    }

    group.classList.toggle("held", held);
}

export function removeBoardElement(boardId: string): void {
    const group = getBoardElement(boardId);
    if (group) {
        group.remove();
    }
}

const VIEWBOX_WIDTH = BOARD_SVG_SCALE * 1.5;
const VIEWBOX_HEIGHT = BOARD_SVG_SCALE * Math.sin(Math.PI / 3);

const LOCAL_CORNERS: Record<"Clock1" | "Clock5" | "Clock7" | "Clock11", Point> = {
    Clock1: { x: -BOARD_SVG_SCALE / 4, y: -VIEWBOX_HEIGHT / 2 },
    Clock5: { x: VIEWBOX_WIDTH / 2, y: -VIEWBOX_HEIGHT / 2 },
    Clock7: { x: BOARD_SVG_SCALE / 4, y: VIEWBOX_HEIGHT / 2 },
    Clock11: { x: -VIEWBOX_WIDTH / 2, y: VIEWBOX_HEIGHT / 2 },
};

const SNAP_EDGE_CORNERS = [
    ["Clock1", "Clock5"],  // Clock3
    ["Clock5", "Clock7"],  // Clock6
    ["Clock7", "Clock11"], // Clock9
] as const;

export function getSnapEdges(board: Board): BoardEdge[] {
    const radians = board.rotation * Math.PI / 180;
    const cos = Math.cos(radians);
    const sin = Math.sin(radians);

    const toMapPoint = (point: Point): Point => ({
        x: board.position.x + point.x * cos - point.y * sin,
        y: board.position.y + point.x * sin + point.y * cos,
    });

    return SNAP_EDGE_CORNERS.map(([start, end]) => ({
        start: toMapPoint(LOCAL_CORNERS[start]),
        end: toMapPoint(LOCAL_CORNERS[end]),
    }));
}

const MAX_SNAP_DISTANCE = BOARD_SVG_SCALE / 5;
const MAX_EDGE_MISMATCH = BOARD_SVG_SCALE / 10;

export function findSnapDelta(moving: Board, boards: Board[]): Point | null {
    const movingEdges = getSnapEdges(moving);
    let bestDelta: Point | null = null;
    let bestDistance = Infinity;

    for (const target of boards) {
        if (target.id === moving.id) {
            continue;
        }

        for (const movingEdge of movingEdges) {
            for (const targetEdge of getSnapEdges(target)) {
                // Shared polygon edges run in opposite directions.
                const delta = {
                    x: targetEdge.end.x - movingEdge.start.x,
                    y: targetEdge.end.y - movingEdge.start.y,
                };

                const movedEnd = {
                    x: movingEdge.end.x + delta.x,
                    y: movingEdge.end.y + delta.y,
                };

                const mismatch = Math.hypot(
                    movedEnd.x - targetEdge.start.x,
                    movedEnd.y - targetEdge.start.y,
                );

                const distance = Math.hypot(delta.x, delta.y);

                if (
                    mismatch <= MAX_EDGE_MISMATCH &&
                    distance <= MAX_SNAP_DISTANCE &&
                    distance < bestDistance
                ) {
                    bestDelta = delta;
                    bestDistance = distance;
                }
            }
        }
    }

    return bestDelta;
}
