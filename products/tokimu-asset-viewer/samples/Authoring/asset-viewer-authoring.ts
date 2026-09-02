import {
  createAssetViewerSession,
  protocolVersion,
  type AssetViewerManifestTarget,
  type AssetViewerSession,
} from "./tokimu-asset-viewer.js";

/**
 * Minimal TypeScript authoring adapter over the package-owned browser module.
 * Target IDs are deliberately returned as current-session inspection IDs, not
 * application database identities.
 */
export async function mountAssetViewer(
  host: HTMLElement,
  fileInput?: HTMLInputElement,
  fileStatus?: HTMLElement,
): Promise<AssetViewerSession> {
  const session = createAssetViewerSession(host, {
    expectedProtocolVersion: protocolVersion,
  });
  await session.initialize();
  if (fileInput && fileStatus) {
    session.bindFileInput(fileInput, fileStatus, {
      maximumBytes: 64 * 1024 * 1024,
    });
  }
  return session;
}

export async function loadOwnedBytes(
  session: AssetViewerSession,
  fileName: string,
  format: "svg" | "glb" | "png" | "cgm" | "fbx",
  bytes: Uint8Array,
): Promise<readonly AssetViewerManifestTarget[]> {
  await session.load({ fileName, format, bytes });
  const manifest = session.getManifest();
  if (manifest.presentationStatus === "unavailable") {
    throw new Error("Tokimu did not produce a presentable result.");
  }
  for (const warning of manifest.warnings) {
    console.warn(`[Tokimu ${warning.stage}] ${warning.message}`);
  }
  return manifest.targets;
}

export function markHotspot(
  session: AssetViewerSession,
  target: AssetViewerManifestTarget,
): void {
  session.setTargetTint(target, "hotspot", { red: 1, green: 0.45, blue: 0.1 });
  session.setTargetEmphasis(target, "hotspot");
}

export async function captureThumbnail(session: AssetViewerSession): Promise<Blob> {
  const result = await session.capturePng({ maxWidth: 320, maxHeight: 200 });
  if (result.observation.presentationStatus !== "complete") {
    console.warn("The thumbnail retains partial or diagnostic-only presentation warnings.");
  }
  return result.blob;
}
