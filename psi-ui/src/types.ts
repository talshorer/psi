export type BoardId = string;

export type LayoutId = "A" | "B" | "C" | "D" | "E" | "F" | "G" | "H";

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

export interface InteractionState {
    heldBoard: BoardId | null;
    dragOffset: Point | null;
}
