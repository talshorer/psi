import type { InteractionState, MapState } from "./types";

export const mapState: MapState = {
    boards: [
        {
            id: "board-1",
            layout: "A",
            position: { x: 200, y: 100, },
            rotation: 0,
        },
        {
            id: "board-2",
            layout: "B",
            position: { x: 400, y: 200, },
            rotation: 0,
        },
        {
            id: "board-3",
            layout: "C",
            position: { x: 600, y: 300, },
            rotation: 0,
        },
    ],
};

export const interactionState: InteractionState = {
    heldBoard: null,
    dragOffset: null,
};
