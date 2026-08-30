import { useState, type FormEvent } from "react";
import { Monitor, Network, Radar, WifiOff } from "lucide-react";
import { useTranslation } from "react-i18next";

import { connectManual } from "@/api/devices";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { useDevicesStore } from "@/stores/devices";

export function NearbyDevices() {
  const { t } = useTranslation();
  const devices = useDevicesStore((state) => state.devices);
  const mdnsAvailable = useDevicesStore((state) => state.mdnsAvailable);
  const hasLoaded = useDevicesStore((state) => state.hasLoaded);
  const hasDiscoveryError = useDevicesStore((state) => state.hasDiscoveryError);
  const [manualAddress, setManualAddress] = useState("");
  const [isConnecting, setIsConnecting] = useState(false);
  const [manualError, setManualError] = useState(false);

  const handleManualConnect = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const address = manualAddress.trim();
    if (!address || isConnecting) return;

    setIsConnecting(true);
    setManualError(false);
    try {
      await connectManual(address);
      setManualAddress("");
    } catch {
      setManualError(true);
    } finally {
      setIsConnecting(false);
    }
  };

  const status = hasDiscoveryError
    ? t("devices.discoveryError")
    : !hasLoaded
      ? t("devices.scanning")
      : mdnsAvailable
        ? t("devices.description")
        : t("devices.manualOnly");

  return (
    <Card className="flex min-h-64 flex-1">
      <CardHeader>
        <div className="flex items-start justify-between gap-3">
          <div>
            <CardTitle>{t("devices.title")}</CardTitle>
            <CardDescription>{status}</CardDescription>
          </div>
          <Badge variant={mdnsAvailable ? "secondary" : "outline"}>
            {mdnsAvailable ? (
              <Network aria-hidden="true" data-icon="inline-start" />
            ) : (
              <WifiOff aria-hidden="true" data-icon="inline-start" />
            )}
            {mdnsAvailable ? t("devices.automatic") : t("devices.manual")}
          </Badge>
        </div>
        <form
          className="mt-3 flex flex-col gap-2 sm:flex-row"
          onSubmit={handleManualConnect}
        >
          <label className="sr-only" htmlFor="manual-device-address">
            {t("devices.manualAddress")}
          </label>
          <input
            id="manual-device-address"
            aria-invalid={manualError}
            autoComplete="off"
            className="h-9 min-w-0 flex-1 rounded-lg border border-input bg-background px-3 text-sm outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
            onChange={(event) => {
              setManualAddress(event.target.value);
              if (manualError) setManualError(false);
            }}
            placeholder={t("devices.manualPlaceholder")}
            spellCheck={false}
            value={manualAddress}
          />
          <Button
            disabled={!manualAddress.trim() || isConnecting}
            type="submit"
          >
            {isConnecting ? t("devices.connecting") : t("devices.connect")}
          </Button>
        </form>
        {manualError ? (
          <p className="mt-1 text-xs text-destructive" role="alert">
            {t("devices.manualError")}
          </p>
        ) : null}
      </CardHeader>
      <CardContent className="flex flex-1 flex-col">
        {devices.length === 0 ? (
          <div className="grid flex-1 place-items-center rounded-2xl bg-muted/45 p-8 text-center">
            <div>
              <div className="mx-auto mb-4 grid size-12 place-items-center rounded-full bg-background text-muted-foreground shadow-sm">
                <Radar className="size-5" aria-hidden="true" />
              </div>
              <h3 className="text-sm font-medium">{t("devices.emptyTitle")}</h3>
              <p className="mx-auto mt-2 max-w-md text-sm leading-6 text-muted-foreground">
                {t("devices.emptyDescription")}
              </p>
            </div>
          </div>
        ) : (
          <ul className="grid gap-2">
            {devices.map((device) => (
              <li
                className="flex items-start gap-3 rounded-xl border border-border p-3"
                key={`${device.deviceId}:${device.fingerprint}`}
              >
                <div className="grid size-9 shrink-0 place-items-center rounded-lg bg-muted text-muted-foreground">
                  <Monitor className="size-4" aria-hidden="true" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="font-medium">{device.deviceName}</p>
                    {device.discoveryMethods.map((method) => (
                      <Badge key={method} variant="outline">
                        {t(`devices.method.${method}`)}
                      </Badge>
                    ))}
                  </div>
                  <p className="mt-1 truncate text-xs text-muted-foreground">
                    {formatEndpoint(device.host, device.port)} ·{" "}
                    {device.platform ?? "—"}
                  </p>
                  <p className="mt-1 truncate font-mono text-[11px] text-muted-foreground/80">
                    {device.addresses.join(", ")} ·{" "}
                    {device.deviceId.slice(0, 8)}
                  </p>
                </div>
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}

function formatEndpoint(host: string, port: number): string {
  return host.includes(":") ? `[${host}]:${port}` : `${host}:${port}`;
}
