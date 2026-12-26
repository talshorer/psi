export type BoardId = string;

export type Uuid = `${string}-${string}-${string}-${string}-${string}`;

export type LayoutId = "A" | "B" | "C" | "D" | "E" | "F" | "G" | "H" | Uuid;

export interface Point {
    x: number;
    y: number;
}

export interface Board {
    id: BoardId;
    layout: LayoutId;
    position: Point;
    rotation: number;
}

export interface BoardEdge {
    start: Point;
    end: Point;
}

export interface MapState {
    boards: Board[];
}

export interface BoardDrag {
    boardId: BoardId;
    origin: "map" | "tray";
    offset: Point;
}

export interface MapPan {
    pointerId: number,
    anchorClient: Point,
}

export interface InteractionState {
    drag: BoardDrag | null;
    pan: MapPan | null;
}
