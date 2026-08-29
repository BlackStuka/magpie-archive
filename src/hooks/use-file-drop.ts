import { useCallback, useEffect, useState } from "react";

import { listenForFileDrops } from "@/api/drag-drop";

export function useFileDrop() {
  const [isDragging, setIsDragging] = useState(false);
  const [droppedPaths, setDroppedPaths] = useState<string[]>([]);

  useEffect(() => {
    let active = true;
    let stopListening: (() => void) | undefined;

    void listenForFileDrops((snapshot) => {
      if (!active) return;

      setIsDragging(snapshot.isDragging);
      if (snapshot.paths) setDroppedPaths(snapshot.paths);
    }).then((unlisten) => {
      if (active) stopListening = unlisten;
      else unlisten();
    });

    return () => {
      active = false;
      stopListening?.();
    };
  }, []);

  const clearDroppedPaths = useCallback(() => setDroppedPaths([]), []);

  return { clearDroppedPaths, droppedPaths, isDragging };
}
