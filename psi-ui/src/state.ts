import type { InteractionState, MapState } from "./types";

export const mapState: MapState = {
    boards: [
        {
            id: "board-1",
            layout: "A",
            position: { x: 300, y: 250, },
            rotation: 0,
        },
        {
            id: "board-2",
            layout: "B",
            position: { x: 600, y: 350, },
            rotation: 0,
        },
    ],
};

export const interactionState: InteractionState = {
    heldBoard: null,
    dragOffset: null,
};
