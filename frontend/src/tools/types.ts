import type * as THREE from "three";
import type { EntityData, Geometry, RefObject, SceneData, ToolId } from "../lib/types";
import type { EdgeHit, FaceHit } from "./topology";

export interface ViewPalette {
  bg: THREE.Color;
  grid: THREE.Color;
  gridLine: THREE.Color;
  selection: THREE.Color;
  hover: THREE.Color;
  line: THREE.Color;
}

export type SnapKind =
  | "grid"
  | "endpoint"
  | "midpoint"
  | "center"
  | "origin"
  | "axis"
  | "aligned"
  | "intersection"
  | "perpendicular"
  | "quadrant"
  | "tangent"
  | "nearest"
  | "polar";

export interface SnapResult {
  point: THREE.Vector3;
  kind: SnapKind;
  polarAngle?: number;
}

export interface ScreenPoint {
  x: number;
  y: number;
}

export interface ToolContext {
  readonly camera: THREE.PerspectiveCamera;
  readonly host: HTMLDivElement;
  readonly palette: ViewPalette;
  readonly settings: { gridSize: number; snapEnabled: boolean; dimSnapStep: number; unitLabel: string };

  scene(): SceneData | null;
  entityById(id: string): EntityData | null;
  objectFor(id: string): THREE.Object3D | null;
  objectsSnapshot(): THREE.Object3D[];
  selection(): string[];
  docId(): string;

  planePoint(event: PointerEvent | MouseEvent, height?: number): THREE.Vector3 | null;
  rayAt(event: PointerEvent | MouseEvent): THREE.Ray;
  pickEntity(event: PointerEvent | MouseEvent): string | null;
  pickFace(event: PointerEvent | MouseEvent): FaceHit | null;
  pickEdge(event: PointerEvent | MouseEvent, thresholdPx?: number): EdgeHit | null;
  setSelectionRef(obj: RefObject | null): void;
  screenPoint(event: PointerEvent | MouseEvent): ScreenPoint;
  worldToScreen(p: THREE.Vector3): ScreenPoint | null;

  snap(
    world: THREE.Vector3,
    opts?: {
      grid?: boolean;
      anchor?: THREE.Vector3 | null;
      allowPolar?: boolean;
      extraPoints?: THREE.Vector3[];
    },
  ): SnapResult;
  snapGrid(v: THREE.Vector3): THREE.Vector3;
  snapDim(value: number, fine?: boolean): number;

  createEntity(
    geometry: Geometry,
    position: [number, number, number],
    name?: string,
    rotation?: [number, number, number, number],
  ): Promise<string | null>;
  updateGeometry(id: string, geometry: Geometry): Promise<void>;
  deleteEntities(ids: string[]): Promise<void>;
  setVisible(ids: string[], visible: boolean): Promise<void>;
  setSelection(ids: string[], primary: string | null): Promise<void>;
  setTransform(
    id: string,
    transform: { position: [number, number, number]; rotation: [number, number, number, number]; scale: [number, number, number] },
    record: boolean,
  ): Promise<void>;

  setPreview(obj: THREE.Object3D, tag?: string): void;
  clearPreview(tag?: string): void;

  startMarquee(event: PointerEvent): void;
  moveMarquee(event: PointerEvent): void;
  finishMarquee(event: PointerEvent): void;
  cancelMarquee(): void;
  isMarqueeActive(): boolean;

  setGizmo(mode: GizmoMode | null): void;
  gizmoActive(): boolean;
  gizmoBusy(): boolean;

  setStatus(msg: string): void;
  showMeasure(text: string | null, screen?: ScreenPoint): void;
  setCursor(style: string): void;
  requestRender(): void;
  capturePointer(event: PointerEvent): void;
  releasePointer(event: PointerEvent): void;
}

export type GizmoMode = "translate" | "rotate" | "scale";

export interface ToolHandler {
  id: ToolId;
  cursor?: string;
  onActivate?(ctx: ToolContext): void;
  onDeactivate?(ctx: ToolContext): void;
  onPointerDown?(event: PointerEvent, ctx: ToolContext): boolean;
  onPointerMove?(event: PointerEvent, ctx: ToolContext): void;
  onPointerUp?(event: PointerEvent, ctx: ToolContext): void;
  onDoubleClick?(event: MouseEvent, ctx: ToolContext): boolean;
  onKey?(event: KeyboardEvent, ctx: ToolContext): boolean;
  hint?(ctx: ToolContext): string;
  hasActivity?(ctx: ToolContext): boolean;
  onEnter?(ctx: ToolContext): boolean;
  onCancel?(ctx: ToolContext): void;
  onBackspace?(ctx: ToolContext): void;
}
