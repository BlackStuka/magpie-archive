import { invoke, isTauri } from "@tauri-apps/api/core";

import type { AppInfo } from "@/types/app";

const browserPreviewInfo: AppInfo = {
  name: "Magpie",
  version: "0.1.0",
  protocolVersion: "1.0",
  platform: "browser",
  runtime: "browser-preview",
  deviceId: "00000000-0000-4000-8000-000000000000",
  fingerprint: "00".repeat(32),
  servicePort: 53318,
};

export function getAppInfo(): Promise<AppInfo> {
  if (!isTauri()) {
    return Promise.resolve(browserPreviewInfo);
  }

  return invoke<AppInfo>("get_app_info");
}
