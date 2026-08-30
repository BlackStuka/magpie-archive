import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { getAppInfo } from "@/api/app";
import { AppShell } from "@/components/app-shell";
import { DropZone } from "@/components/drop-zone";
import { NearbyDevices } from "@/components/nearby-devices";
import { SystemStatus } from "@/components/system-status";
import { useFileDrop } from "@/hooks/use-file-drop";
import { useDeviceDiscovery } from "@/hooks/use-device-discovery";
import { useSettingsStore } from "@/stores/settings";
import type { AppInfo } from "@/types/app";

function App() {
  const { i18n } = useTranslation();
  const { droppedPaths, isDragging, clearDroppedPaths } = useFileDrop();
  const theme = useSettingsStore((state) => state.theme);
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [bridgeError, setBridgeError] = useState(false);
  const [isCheckingBridge, setIsCheckingBridge] = useState(true);
  useDeviceDiscovery();

  const checkBridge = useCallback(async () => {
    setIsCheckingBridge(true);
    setBridgeError(false);

    try {
      setAppInfo(await getAppInfo());
    } catch {
      setAppInfo(null);
      setBridgeError(true);
    } finally {
      setIsCheckingBridge(false);
    }
  }, []);

  useEffect(() => {
    let active = true;

    void getAppInfo().then(
      (info) => {
        if (!active) return;
        setAppInfo(info);
        setIsCheckingBridge(false);
      },
      () => {
        if (!active) return;
        setBridgeError(true);
        setIsCheckingBridge(false);
      },
    );

    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", theme === "dark");
    document.documentElement.lang =
      i18n.resolvedLanguage === "en" ? "en" : "zh-CN";
  }, [i18n.resolvedLanguage, theme]);

  return (
    <AppShell>
      <div className="grid min-h-0 flex-1 gap-5 lg:grid-cols-[minmax(0,1fr)_320px]">
        <div className="flex min-w-0 flex-col gap-5">
          <DropZone
            droppedPaths={droppedPaths}
            isDragging={isDragging}
            onClear={clearDroppedPaths}
          />
          <NearbyDevices />
        </div>
        <SystemStatus
          appInfo={appInfo}
          hasError={bridgeError}
          isChecking={isCheckingBridge}
          onCheck={checkBridge}
        />
      </div>
    </AppShell>
  );
}

export default App;
