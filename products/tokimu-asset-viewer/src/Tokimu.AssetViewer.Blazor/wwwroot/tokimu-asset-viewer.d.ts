export const protocolVersion: "tokimu-asset-viewer-mvp1-v1";

export type AssetViewerProtocolObservation = Readonly<{
  kind: "tokimu-asset-viewer-protocol";
  protocolVersion: typeof protocolVersion;
  authority: "mvp0-packaging-spike-not-viewer-api";
}>;

type AssetViewerConsoleObservation = Readonly<{
  open: boolean;
  lines: number;
  characters: number;
  history: number;
  truncations: number;
}>;

type AssetViewerFormatCapabilityObservation = Readonly<{
  coverage: "selected-files";
  preview: true;
  presentationStatuses: readonly ("complete" | "partial" | "diagnostic-only")[];
  itemManifest: boolean;
  inspectItems: boolean;
  picking: boolean;
  appearanceOverrides: boolean;
  controls: readonly ("orbit" | "pan" | "zoom" | "fit" | "reset")[];
  pngCapture: true;
}>;

type AssetViewerCapabilityObservation = Readonly<{
  formats: readonly ["svg", "glb", "png", "jpeg", "cgm", "fbx"];
  formatProfiles: Readonly<Record<
    "svg" | "glb" | "png" | "jpeg" | "cgm" | "fbx",
    AssetViewerFormatCapabilityObservation
  >>;
  load: true;
  replace: true;
  unload: true;
  resizeDpi: true;
  canvasFocusPointerCapture: true;
  manifest: true;
  targetIds: true;
  picking: true;
  viewControls: true;
  toolbarKeyboardBindings: true;
  mouseViewControls: true;
  presentationOverrides: true;
  opacity: false;
  pngCapture: true;
  console: true;
}>;

type AssetViewerLifecycleObservation = Readonly<{
  loadAttempts: number;
  loadsCommitted: number;
  loadsFailed: number;
  unloadsCommitted: number;
}>;

type AssetViewerInputObservation = Readonly<{
  focusRequests: number;
  pointerCaptures: number;
  pointerReleases: number;
  activePointerCaptures: number;
}>;

export type AssetViewerSessionObservation = Readonly<{
  kind: "tokimu-asset-viewer-session";
  protocolVersion: typeof protocolVersion;
  state: "initializing" | "ready" | "disposed";
  surface: string | null;
  content: string | null;
  manifest: AssetViewerManifest | null;
  selectedTargetId: string | null;
  view: string | null;
  presentation: string | null;
  console: AssetViewerConsoleObservation;
  capabilities: AssetViewerCapabilityObservation;
  lifecycle: AssetViewerLifecycleObservation;
  input: AssetViewerInputObservation;
  authority: "mvp7-host-webgpu-session-with-incubating-multi-format-profiles";
}>;

export type AssetViewerManifest = Readonly<{
  kind: "tokimu-asset-viewer-manifest";
  schemaVersion: "tokimu-asset-viewer-manifest-mvp2-v2";
  sessionScope: number;
  contentRevision: number;
  source: AssetViewerManifestSource | null;
  presentationStatus: "complete" | "partial" | "diagnostic-only" | "unavailable";
  warnings: readonly AssetViewerManifestWarning[];
  targets: readonly AssetViewerManifestTarget[];
  authority: "mvp2-session-content-revision-presentation-manifest-not-durable-asset-identity";
}>;

type AssetViewerManifestSource = Readonly<{
  format: "svg" | "glb" | "png" | "jpeg" | "cgm" | "fbx";
  fileName: string;
  sourceBytes: number;
  importerAuthority: string;
}>;

export type AssetViewerManifestWarning = Readonly<{
  scope: "source";
  code: string;
  stage: string;
  message: string;
}> | Readonly<{
  scope: "target";
  code: string;
  stage: string;
  targetId: string;
  message: string;
}>;

export type AssetViewerManifestTarget = Readonly<{
  id: string;
  kind: "vector-record" | "mesh-primitive";
  sourceName: string | null;
  hierarchyPath: string | null;
  sourceSpan: AssetViewerSourceSpan | null;
  bounds: AssetViewerTargetBounds;
  supportedOperations: readonly ["inspect", "tint", "visibility", "emphasis", "reset"];
}>;

type AssetViewerSourceSpan = Readonly<{
  start: number;
  end: number;
}>;

type AssetViewerTargetBounds = Readonly<{
  min: readonly [number, number, number];
  max: readonly [number, number, number];
}>;

export type AssetViewerTargetQuery =
  | string
  | Readonly<{ id: string; sourceName?: never }>
  | Readonly<{ id?: never; sourceName: string }>;

export type AssetViewerPickRequest = Readonly<{
  x: number;
  y: number;
  coordinateSpace?: "canvas-css";
}>;

export type AssetViewerPickObservation = Readonly<{
  kind: "tokimu-asset-viewer-pick";
  sessionScope: number;
  contentRevision: number;
  framebufferX: number;
  framebufferY: number;
  targetId: string | null;
  authority: "mvp2-cpu-ray-against-current-prepared-triangles";
}>;

export type AssetViewerPickResult = Readonly<{
  target: AssetViewerManifestTarget | null;
  observation: AssetViewerPickObservation;
}>;

export type AssetViewerCameraObservation = Readonly<{
  kind: "tokimu-asset-viewer-camera";
  contentRevision: number;
  authority: "mvp3-read-only-current-view-profile-not-provider-camera-handle";
} & (
  | Readonly<{ mode: "2d"; center: readonly [number, number]; zoom: number }>
  | Readonly<{
      mode: "3d";
      center: readonly [number, number, number];
      distance: number;
      yaw: number;
      pitch: number;
    }>
)>;

export type AssetViewerPngCaptureObservation = Readonly<{
  kind: "tokimu-asset-viewer-png-capture";
  schemaVersion: "tokimu-asset-viewer-png-capture-mvp4-v2";
  contentRevision: number;
  presentationStatus: "complete" | "partial" | "diagnostic-only";
  warnings: readonly AssetViewerManifestWarning[];
  camera: AssetViewerCameraObservation;
  sourceWidth: number;
  sourceHeight: number;
  width: number;
  height: number;
  pixels: number;
  maxWidth: number | null;
  maxHeight: number | null;
  scale: number;
  sizing: "current-viewport-no-upscale" | "aspect-preserving-downscale-within-maximum-bounds";
  resampling: "none" | "browser-2d-canvas-default";
  encodedBytes: number;
  mediaType: "image/png";
  background: "current-presented-viewport";
  alpha: "not-configurable-observed-opaque-profile";
  colorSpace: "browser-canvas-encoding-default";
  cancellation: "not-supported";
  physicalGpuCompletion: "unobserved";
  authority: "ar-0037-current-viewport-or-maximum-bounds-browser-canvas-encoding";
}>;

export type AssetViewerPngCaptureOptions = Readonly<{
  /** Optional inclusive width bound. A larger bound never upscales the viewport. */
  maxWidth?: number;
  /** Optional inclusive height bound. A larger bound never upscales the viewport. */
  maxHeight?: number;
}>;

export type AssetViewerPngCaptureResult = Readonly<{
  blob: Blob;
  observation: AssetViewerPngCaptureObservation;
}>;

export type AssetViewerPngCaptureByteResult = Readonly<{
  bytes: Uint8Array;
  observation: AssetViewerPngCaptureObservation;
}>;

export type AssetViewerSessionOptions = {
  expectedProtocolVersion?: string;
  canvasClass?: string;
};

export type AssetViewerFileInputOptions = Readonly<{
  /** Browser-local selection ceiling. The package ceiling remains 64 MiB. */
  maximumBytes?: number;
}>;

export type AssetViewerFileInputObservation = Readonly<{
  kind: "tokimu-asset-viewer-file-input";
  formats: readonly ("svg" | "glb" | "png" | "jpeg" | "cgm" | "fbx")[];
  maximumBytes: number;
  transfer: "browser-local-bytes-not-uploaded-to-aspnet";
  authority: "mvp6-browser-local-file-intake-over-existing-load-transaction";
}>;

export interface AssetViewerSession {
  initialize(): Promise<AssetViewerSessionObservation>;
  load(request: AssetViewerLoadRequest): Promise<string>;
  bindFileInput(
    input: HTMLInputElement,
    status: HTMLElement,
    options?: AssetViewerFileInputOptions,
  ): AssetViewerFileInputObservation;
  unbindFileInput(): void;
  unload(): Promise<string>;
  observe(): AssetViewerSessionObservation;
  getManifest(): AssetViewerManifest;
  resolveTarget(query: AssetViewerTargetQuery): AssetViewerManifestTarget;
  pick(request: AssetViewerPickRequest): AssetViewerPickResult;
  observeCamera(): AssetViewerCameraObservation;
  capturePng(options?: AssetViewerPngCaptureOptions): Promise<AssetViewerPngCaptureResult>;
  capturePngBytes(options?: AssetViewerPngCaptureOptions): Promise<AssetViewerPngCaptureByteResult>;
  panView(horizontal: number, vertical: number): string;
  zoomView(factor: number): string;
  orbitView(yawDelta: number, pitchDelta: number): string;
  fitView(): string;
  resetView(): string;
  setTargetTint(query: AssetViewerTargetQuery, layer: AssetViewerPresentationLayer, color: AssetViewerColor): string;
  setTargetVisibility(query: AssetViewerTargetQuery, layer: AssetViewerPresentationLayer, visible: boolean): string;
  setTargetEmphasis(query: AssetViewerTargetQuery, emphasis: AssetViewerEmphasis): string;
  clearTargetLayer(query: AssetViewerTargetQuery, layer: AssetViewerPresentationLayer): string;
  resetTargetPresentation(query: AssetViewerTargetQuery): string;
  observeTargetPresentation(query: AssetViewerTargetQuery): AssetViewerTargetPresentationObservation;
  setTargetOpacity(query: AssetViewerTargetQuery, opacity: number): never;
  openConsole(): Readonly<{ open: boolean; lines: number; characters: number; history: number; truncations: number }>;
  closeConsole(): Readonly<{ open: boolean; lines: number; characters: number; history: number; truncations: number }>;
  toggleConsole(): Readonly<{ open: boolean; lines: number; characters: number; history: number; truncations: number }>;
  executeConsoleCommand(command: string): string;
  getConsoleTranscript(): string;
  dispose(): void;
}

export type AssetViewerPresentationLayer = "application" | "selection" | "hover" | "warning" | "hotspot";
export type AssetViewerEmphasis = "selected" | "hovered" | "warning" | "hotspot";
export type AssetViewerColor = Readonly<{ red: number; green: number; blue: number }>;
type AssetViewerResolvedPresentation = Readonly<{
  color: AssetViewerColor;
  opacity: number;
  visible: boolean;
  emphasis: AssetViewerEmphasis | null;
}>;
export type AssetViewerTargetPresentationObservation = Readonly<{
  kind: "tokimu-asset-viewer-target-presentation";
  targetId: string;
  contentRevision: number;
  resolved: AssetViewerResolvedPresentation;
  activeLayers: readonly AssetViewerPresentationLayer[];
  opacityAuthority: "source-only-update-unavailable";
  authority: "mvp2-presentation-control-resolved-observation";
}>;

export type AssetViewerLoadRequest = {
  fileName: string;
  format: "glb" | "svg" | "png" | "jpeg" | "cgm" | "fbx";
  bytes: Uint8Array;
};

export function observeAssetViewerProtocol(): AssetViewerProtocolObservation;

export function createAssetViewerSession(
  host: HTMLElement,
  options?: AssetViewerSessionOptions,
): AssetViewerSession;
