// Wiring for the private cloud-save panel in deploy/private-cloud-save.
// The panel is mounted only when this deployment actually answers /save-api/:
// a static host that has no reverse proxy should never show a login box that
// cannot work, and ordinary visitors keep using browser-only saves.
import { mountCloudPanel } from "../deploy/private-cloud-save/cloud-panel.mjs";
import { cloudAdapter, setCloudCheckpointSupport } from "./worlds";

export async function cloudAvailable() {
  try {
    const response = await fetch("/save-api/session", {
      method: "GET",
      credentials: "same-origin",
      cache: "no-store",
      redirect: "error",
      headers: { Accept: "application/json" },
    });
    if (response.status !== 200) return false;
    // A static host or an SPA fallback answers with HTML, never this JSON.
    if (!(response.headers.get("content-type") || "").includes("application/json")) return false;
    const body = await response.json();
    setCloudCheckpointSupport(body?.checkpoint===1);
    return typeof body?.authenticated === "boolean";
  } catch {
    return false;
  }
}

export function mountCloud(host) {
  return mountCloudPanel(host, cloudAdapter);
}
