import { describe, expect, it } from "vitest";

import createTransferVector from "../../src-tauri/tests/fixtures/protocol/v1/create-transfer.json";
import deviceInfoVector from "../../src-tauri/tests/fixtures/protocol/v1/device-info.json";
import unsupportedVersionError from "../../src-tauri/tests/fixtures/protocol/v1/unsupported-version-error.json";
import { parseApiError, parseDeviceInfo } from "@/api/protocol";

describe("protocol v1 shared vectors", () => {
  it("parses the device info fixture through the generated contract", () => {
    const info = parseDeviceInfo(deviceInfoVector);

    expect(info.protocolVersion).toBe("1.0");
    expect(info.capabilities).toEqual(["upload", "resume"]);
  });

  it("parses the error fixture through the generated contract", () => {
    const response = parseApiError(unsupportedVersionError);

    expect(response.error.code).toBe("unsupported_version");
    expect(response.error.retryable).toBe(false);
  });

  it("keeps unsafe size values out of the shared fixture", () => {
    expect(Number.isSafeInteger(createTransferVector.files[0].size)).toBe(true);
  });

  it("rejects malformed boundary data", () => {
    expect(() =>
      parseDeviceInfo({ ...deviceInfoVector, fingerprint: "ABC" }),
    ).toThrow("certificate fingerprint is invalid");
  });
});
