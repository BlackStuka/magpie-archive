export interface AppInfo {
  name: string;
  version: string;
  protocolVersion: string;
  platform: string;
  runtime: "tauri" | "browser-preview";
}
