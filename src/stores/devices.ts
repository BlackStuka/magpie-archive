import { create } from "zustand";

export interface NearbyDevice {
  id: string;
  name: string;
  platform: string;
}

interface DevicesState {
  devices: NearbyDevice[];
  replaceDevices: (devices: NearbyDevice[]) => void;
}

export const useDevicesStore = create<DevicesState>((set) => ({
  devices: [],
  replaceDevices: (devices) => set({ devices }),
}));
