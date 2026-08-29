import { invoke, isTauri } from "@tauri-apps/api/core";

import type { AppInfo } from "@/types/app";

const browserPreviewInfo: AppInfo = {
  name: "Magpie",
  version: "0.1.0",
  protocolVersion: "1.0",
  platform: "browser",
  runtime: "browser-preview",
};

export function getAppInfo(): Promise<AppInfo> {
  if (!isTauri()) {
    return Promise.resolve(browserPreviewInfo);
  }

  return invoke<AppInfo>("get_app_info");
}
