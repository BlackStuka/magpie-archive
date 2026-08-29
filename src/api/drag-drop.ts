import { isTauri } from "@tauri-apps/api/core";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";

export interface FileDropSnapshot {
  isDragging: boolean;
  paths?: string[];
}

export async function listenForFileDrops(
  onChange: (snapshot: FileDropSnapshot) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) {
    return () => undefined;
  }

  return getCurrentWebview().onDragDropEvent(({ payload }) => {
    switch (payload.type) {
      case "enter":
      case "over":
        onChange({ isDragging: true });
        break;
      case "drop":
        onChange({ isDragging: false, paths: payload.paths });
        break;
      case "leave":
        onChange({ isDragging: false });
        break;
    }
  });
}
