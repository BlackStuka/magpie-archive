import type { ApiErrorEnvelope } from "@/types/generated/ApiErrorEnvelope";
import type { Capability } from "@/types/generated/Capability";
import type { DeviceInfo } from "@/types/generated/DeviceInfo";

const uuidPattern =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
const fingerprintPattern = /^[0-9a-f]{64}$/;
const protocolVersionPattern = /^\d+\.\d+$/;
const apiErrorCodes = new Set([
  "invalid_request",
  "invalid_token",
  "untrusted_device",
  "identity_changed",
  "not_found",
  "invalid_state",
  "offset_mismatch",
  "limit_exceeded",
  "hash_mismatch",
  "rate_limited",
  "insufficient_storage",
  "unsupported_version",
  "internal_error",
]);

export function parseDeviceInfo(value: unknown): DeviceInfo {
  const record = asRecord(value, "device info");
  const capabilities = record.capabilities;
  if (!Array.isArray(capabilities) || !capabilities.every(isCapability)) {
    throw new ProtocolContractError("device info capabilities are invalid");
  }

  const protocolVersion = requiredString(record, "protocolVersion");
  const deviceId = requiredString(record, "deviceId");
  const fingerprint = requiredString(record, "fingerprint");
  if (!protocolVersionPattern.test(protocolVersion)) {
    throw new ProtocolContractError("protocol version is invalid");
  }
  if (!uuidPattern.test(deviceId)) {
    throw new ProtocolContractError("device ID is invalid");
  }
  if (!fingerprintPattern.test(fingerprint)) {
    throw new ProtocolContractError("certificate fingerprint is invalid");
  }

  return {
    protocolVersion,
    deviceId,
    deviceName: requiredString(record, "deviceName"),
    platform: requiredString(record, "platform"),
    fingerprint,
    capabilities,
  };
}

export function parseApiError(value: unknown): ApiErrorEnvelope {
  const envelope = asRecord(value, "error response");
  const error = asRecord(envelope.error, "error");
  const code = requiredString(error, "code");
  const requestId = requiredString(error, "requestId");
  if (!apiErrorCodes.has(code)) {
    throw new ProtocolContractError("error code is invalid");
  }
  if (!uuidPattern.test(requestId)) {
    throw new ProtocolContractError("error request ID is invalid");
  }
  if (typeof error.retryable !== "boolean") {
    throw new ProtocolContractError("error retryable flag is invalid");
  }

  return {
    error: {
      code: code as ApiErrorEnvelope["error"]["code"],
      message: requiredString(error, "message"),
      retryable: error.retryable,
      requestId,
    },
  };
}

function asRecord(value: unknown, label: string): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new ProtocolContractError(`${label} must be an object`);
  }
  return value as Record<string, unknown>;
}

function requiredString(
  record: Record<string, unknown>,
  field: string,
): string {
  const value = record[field];
  if (typeof value !== "string" || value.length === 0) {
    throw new ProtocolContractError(`${field} must be a non-empty string`);
  }
  return value;
}

function isCapability(value: unknown): value is Capability {
  return value === "upload" || value === "resume";
}

export class ProtocolContractError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ProtocolContractError";
  }
}
