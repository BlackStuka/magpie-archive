import { create } from "zustand";

import type { DiscoverySnapshot } from "@/types/generated/DiscoverySnapshot";
import type { NearbyDevice } from "@/types/generated/NearbyDevice";

interface DevicesState {
  devices: NearbyDevice[];
  mdnsAvailable: boolean;
  hasLoaded: boolean;
  hasDiscoveryError: boolean;
  replaceSnapshot: (snapshot: DiscoverySnapshot) => void;
  upsertDevice: (device: NearbyDevice) => void;
  removeDevice: (device: NearbyDevice) => void;
  setDiscoveryError: (hasError: boolean) => void;
}

export const useDevicesStore = create<DevicesState>((set) => ({
  devices: [],
  mdnsAvailable: false,
  hasLoaded: false,
  hasDiscoveryError: false,
  replaceSnapshot: ({ devices, mdnsAvailable }) =>
    set({
      devices: sortDevices(devices),
      mdnsAvailable,
      hasLoaded: true,
      hasDiscoveryError: false,
    }),
  upsertDevice: (device) =>
    set((state) => {
      const devices = state.devices.filter(
        (candidate) => deviceKey(candidate) !== deviceKey(device),
      );
      return { devices: sortDevices([...devices, device]) };
    }),
  removeDevice: (device) =>
    set((state) => ({
      devices: state.devices.filter(
        (candidate) => deviceKey(candidate) !== deviceKey(device),
      ),
    })),
  setDiscoveryError: (hasDiscoveryError) =>
    set({ hasDiscoveryError, hasLoaded: true }),
}));

function deviceKey(device: NearbyDevice): string {
  return `${device.deviceId}:${device.fingerprint}`;
}

function sortDevices(devices: NearbyDevice[]): NearbyDevice[] {
  return [...devices].sort((left, right) =>
    left.deviceName.localeCompare(right.deviceName),
  );
}
