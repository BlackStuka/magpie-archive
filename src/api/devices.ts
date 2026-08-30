import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type { DiscoverySnapshot } from "@/types/generated/DiscoverySnapshot";
import type { NearbyDevice } from "@/types/generated/NearbyDevice";

const DEVICE_ONLINE_EVENT = "magpie://device/online";
const DEVICE_OFFLINE_EVENT = "magpie://device/offline";
const DEVICE_CHANGED_EVENT = "magpie://device/changed";

const browserSnapshot: DiscoverySnapshot = {
  devices: [],
  mdnsAvailable: false,
};

interface DeviceEventHandlers {
  onOnline: (device: NearbyDevice) => void;
  onChanged: (device: NearbyDevice) => void;
  onOffline: (device: NearbyDevice) => void;
}

export function getNearbyDevices(): Promise<DiscoverySnapshot> {
  if (!isTauri()) return Promise.resolve(browserSnapshot);
  return invoke<DiscoverySnapshot>("get_nearby_devices");
}

export function connectManual(address: string): Promise<NearbyDevice> {
  if (!isTauri()) {
    return Promise.reject(
      new Error("manual connections require the desktop app"),
    );
  }
  return invoke<NearbyDevice>("connect_manual", { address });
}

export async function subscribeToDeviceEvents(
  handlers: DeviceEventHandlers,
): Promise<UnlistenFn> {
  if (!isTauri()) return () => undefined;

  const unlisteners: UnlistenFn[] = [];
  try {
    unlisteners.push(
      await listen<NearbyDevice>(DEVICE_ONLINE_EVENT, ({ payload }) => {
        handlers.onOnline(payload);
      }),
    );
    unlisteners.push(
      await listen<NearbyDevice>(DEVICE_CHANGED_EVENT, ({ payload }) => {
        handlers.onChanged(payload);
      }),
    );
    unlisteners.push(
      await listen<NearbyDevice>(DEVICE_OFFLINE_EVENT, ({ payload }) => {
        handlers.onOffline(payload);
      }),
    );
  } catch (error) {
    unlisteners.forEach((unlisten) => unlisten());
    throw error;
  }

  return () => unlisteners.forEach((unlisten) => unlisten());
}
