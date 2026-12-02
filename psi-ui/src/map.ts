import type { Board, BoardEdge, LayoutId, Point } from "./types";

const BOARD_SCALE = 150;

const SVG_NS = "http://www.w3.org/2000/svg";

function createBoardElement(board: Board, svgMarkup: string): SVGGElement {
    const group = document.createElementNS(SVG_NS, "g");
    group.dataset.boardId = board.id;
    group.classList.add("board");

    const sourceDoc = new DOMParser().parseFromString(
        svgMarkup,
        "image/svg+xml",
    );
    const root = sourceDoc.documentElement as unknown as SVGSVGElement;
    if (root.localName !== "svg") {
        throw new Error("Could not parse rendered SVG");
    }
    const { width, height } = root.viewBox.baseVal;

    const image = document.createElementNS(SVG_NS, "image");
    image.setAttribute("href", URL.createObjectURL(new Blob([svgMarkup], { type: "image/svg+xml" })));
    image.setAttribute("x", `${-width / 2}`);
    image.setAttribute("y", `${-height / 2}`);
    image.setAttribute("width", `${width}`);
    image.setAttribute("height", `${height}`);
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
    renderSvg: (board: LayoutId, scale: number) => string,
): void {
    const svg = document.querySelector<SVGSVGElement>("#boards");

    if (!svg) {
        throw new Error("Could not find #boards");
    }

    const oldUrls = [...svg.querySelectorAll("image")]
        .map((image) => image.getAttribute("href"))
        .filter((url): url is string => url?.startsWith("blob:") ?? false);

    svg.replaceChildren();

    for (const url of oldUrls) {
        URL.revokeObjectURL(url);
    }

    for (const board of boards) {
        svg.appendChild(createBoardElement(board, renderSvg(board.layout, BOARD_SCALE)));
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

export function updateBoard(board: Board): void {
    const group = getMapElement().querySelector<SVGGElement>(
        `[data-board-id="${board.id}"]`,
    );

    if (!group) {
        throw new Error(`Could not find board ${board.id}`);
    }

    updateBoardElement(group, board);
}

export function setBoardHeld(boardId: string, held: boolean): void {
    const group = getMapElement().querySelector<SVGGElement>(
        `[data-board-id="${boardId}"]`,
    );

    if (!group) {
        return;
    }

    group.classList.toggle("held", held);
}

const VIEWBOX_WIDTH = BOARD_SCALE * 1.5;
const VIEWBOX_HEIGHT = BOARD_SCALE * Math.sin(Math.PI / 3);

const LOCAL_CORNERS: Record<"Clock1" | "Clock5" | "Clock7" | "Clock11", Point> = {
    Clock1: { x: -BOARD_SCALE / 4, y: -VIEWBOX_HEIGHT / 2 },
    Clock5: { x: VIEWBOX_WIDTH / 2, y: -VIEWBOX_HEIGHT / 2 },
    Clock7: { x: BOARD_SCALE / 4, y: VIEWBOX_HEIGHT / 2 },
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

const MAX_SNAP_DISTANCE = BOARD_SCALE / 5;
const MAX_EDGE_MISMATCH = BOARD_SCALE / 10;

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
