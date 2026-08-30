import { beforeEach, describe, expect, it } from "vitest";

import { useDevicesStore } from "@/stores/devices";
import type { NearbyDevice } from "@/types/generated/NearbyDevice";

function device(
  deviceId: string,
  fingerprintByte: string,
  deviceName = "Office-PC",
): NearbyDevice {
  return {
    deviceId,
    deviceName,
    platform: "windows",
    fingerprint: fingerprintByte.repeat(64),
    host: `${deviceId}.local`,
    port: 53318,
    addresses: ["192.168.1.20"],
    discoveryMethods: ["mdns"],
  };
}

describe("devices store", () => {
  beforeEach(() => {
    useDevicesStore.setState({
      devices: [],
      mdnsAvailable: false,
      hasLoaded: false,
      hasDiscoveryError: false,
    });
  });

  it("keeps same-name devices separate by identity", () => {
    const state = useDevicesStore.getState();
    state.upsertDevice(device("10000000-0000-4000-8000-000000000001", "a"));
    state.upsertDevice(device("10000000-0000-4000-8000-000000000002", "b"));

    expect(useDevicesStore.getState().devices).toHaveLength(2);
  });

  it("updates and removes the exact device identity", () => {
    const original = device("10000000-0000-4000-8000-000000000003", "c");
    useDevicesStore.getState().upsertDevice(original);
    useDevicesStore.getState().upsertDevice({
      ...original,
      addresses: ["10.0.0.20", "192.168.1.20"],
    });

    expect(useDevicesStore.getState().devices).toHaveLength(1);
    expect(useDevicesStore.getState().devices[0]?.addresses).toHaveLength(2);

    useDevicesStore.getState().removeDevice(original);
    expect(useDevicesStore.getState().devices).toHaveLength(0);
  });
});
