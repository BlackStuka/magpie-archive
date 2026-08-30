export interface AppInfo {
  name: string;
  version: string;
  protocolVersion: string;
  platform: string;
  runtime: "tauri" | "browser-preview";
  deviceId: string;
  fingerprint: string;
  servicePort: number;
}
