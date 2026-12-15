import { isViewPreset, range, type Hello, type Mode, type Motion, type View, type Walk } from "./protocol.js";

export type Control =
  | { type: "mode"; value: Mode }
  | { type: "pointer"; x: number; y: number }
  | { type: "expression" | "mouthShape"; id: string }
  | { type: "param"; id: string; value: number }
  | { type: "part"; id: string; visible: boolean }
  | { type: "reset" }
  | ({ type: "view" } & Partial<View>)
  | ({ type: "motion" } & Partial<Motion>)
  | ({ type: "walk" } & Walk);

export function validate(control: Control, hello: Hello) {
  const c = control;
  switch (c.type) {
    case "param": {
      const param = hello.params.find(p => p.id === c.id);
      if (!param) throw new RangeError("Unknown parameter " + c.id);
      range(c.id, c.value, param.min, param.max);
      break;
    }
    case "expression": case "mouthShape": {
      const choices = c.type === "expression" ? hello.expressions : hello.mouthShapes;
      if (!choices.includes(c.id)) throw new RangeError("Unknown " + c.type + " " + c.id);
      break;
    }
    case "part":
      if (!hello.parts.some(p => p.id === c.id)) throw new RangeError("Unknown part " + c.id);
      if (typeof c.visible !== "boolean") throw new TypeError("Invalid visibility");
      break;
    case "mode":
      if (!["manual", "demo", "pointer"].includes(c.value)) throw new RangeError("Invalid mode");
      break;
    case "pointer":
      range("x", c.x, -1, 1);
      range("y", c.y, -1, 1);
      break;
    case "view":
      if (c.painted !== undefined && typeof c.painted !== "boolean") throw new TypeError("Invalid painted");
      if (c.preset !== undefined && !isViewPreset(c.preset)) throw new RangeError("Invalid view preset");
      if (c.zoom !== undefined) range("zoom", c.zoom, 0.2, 4);
      if (c.panX !== undefined) range("panX", c.panX, -2, 2);
      if (c.panY !== undefined) range("panY", c.panY, -2, 2);
      break;
    case "motion":
      for (const key of ["autoBlink", "breath", "sway"] as const) {
        if (c[key] !== undefined && typeof c[key] !== "boolean") throw new TypeError("Invalid " + key);
      }
      break;
    case "walk":
      if (!hello.canWalk && (!hello.canWalkInPlace || c.action === "forward")) {
        throw new Error("This character cannot walk" + (c.action === "forward" ? " forward" : ""));
      }
      if (c.action === undefined && c.speed === undefined && c.softness === undefined) {
        throw new TypeError("Specify a walk action, speed or softness");
      }
      if (c.action !== undefined && !["walk", "stop", "forward", "reset"].includes(c.action)) {
        throw new RangeError("Invalid walk action");
      }
      if (c.speed !== undefined) range("speed", c.speed, 0.5, 1.8);
      if (c.softness !== undefined) range("softness", c.softness, 0, 1);
      break;
  }
}

const legs = ["legL", "legR", "kneeL", "kneeR"];

// Bounded by the current character's IDs. Preserve the last write order because
// expression, mouthShape and individual param commands overlap.
export class ControlState {
  readonly saved = new Map<string, Control>();

  changeCharacter() {
    for (const [key, c] of this.saved) {
      if (c.type === "part" || c.type === "view" || c.type === "walk" ||
          (c.type === "param" && (legs.includes(c.id) || c.id === "earL" || c.id === "earR"))) {
        this.saved.delete(key);
      }
    }
  }

  remember(c: Control) {
    if (c.type === "reset") {
      for (const [key, old] of this.saved) {
        if (["param", "expression", "mouthShape", "walk"].includes(old.type)) this.saved.delete(key);
      }
      return;
    }
    const key = c.type === "part" || c.type === "param" ? c.type + "/" + c.id : c.type;
    // Selecting a preset resets any adjustments to the previous crop.
    const previous = c.type === "view" && c.preset !== undefined ? undefined : this.saved.get(key);
    if (c.type === "walk" && c.action === "reset") {
      for (const id of legs) this.saved.delete("param/" + id);
    }
    if (c.type === "walk" && (c.action === "forward" || c.action === "reset")) {
      // Never start a one-shot movement again just because the socket reconnected.
      c = { ...c, action: "stop" };
    }
    this.saved.delete(key);
    this.saved.set(key, { ...previous, ...c });
  }
}
