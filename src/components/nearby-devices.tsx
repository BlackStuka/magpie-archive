import { Radar } from "lucide-react";
import { useTranslation } from "react-i18next";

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

  return (
    <Card className="flex min-h-64 flex-1">
      <CardHeader>
        <CardTitle>{t("devices.title")}</CardTitle>
        <CardDescription>{t("devices.description")}</CardDescription>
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
                className="rounded-xl border border-border p-3"
                key={device.id}
              >
                <p className="font-medium">{device.name}</p>
                <p className="text-xs text-muted-foreground">
                  {device.platform}
                </p>
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}
