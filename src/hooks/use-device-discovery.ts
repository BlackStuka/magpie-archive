import { useEffect } from "react";

import { getNearbyDevices, subscribeToDeviceEvents } from "@/api/devices";
import { useDevicesStore } from "@/stores/devices";

export function useDeviceDiscovery() {
  const replaceSnapshot = useDevicesStore((state) => state.replaceSnapshot);
  const upsertDevice = useDevicesStore((state) => state.upsertDevice);
  const removeDevice = useDevicesStore((state) => state.removeDevice);
  const setDiscoveryError = useDevicesStore((state) => state.setDiscoveryError);

  useEffect(() => {
    let active = true;
    let unsubscribe: (() => void) | undefined;

    const initialize = async () => {
      try {
        unsubscribe = await subscribeToDeviceEvents({
          onOnline: upsertDevice,
          onChanged: upsertDevice,
          onOffline: removeDevice,
        });
        if (!active) {
          unsubscribe();
          return;
        }

        const snapshot = await getNearbyDevices();
        if (active) replaceSnapshot(snapshot);
      } catch {
        if (active) setDiscoveryError(true);
      }
    };

    void initialize();
    return () => {
      active = false;
      unsubscribe?.();
    };
  }, [removeDevice, replaceSnapshot, setDiscoveryError, upsertDevice]);
}
