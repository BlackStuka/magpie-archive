import {
  Cable,
  CheckCircle2,
  Fingerprint,
  Laptop,
  Radio,
  RefreshCw,
  ShieldCheck,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { cn } from "@/lib/utils";
import type { AppInfo } from "@/types/app";

interface SystemStatusProps {
  appInfo: AppInfo | null;
  hasError: boolean;
  isChecking: boolean;
  onCheck: () => Promise<void>;
}

interface StatusRowProps {
  icon: typeof Cable;
  label: string;
  value: string;
}

function StatusRow({ icon: Icon, label, value }: StatusRowProps) {
  return (
    <div className="flex items-center gap-3 py-3">
      <div className="grid size-8 shrink-0 place-items-center rounded-xl bg-muted text-muted-foreground">
        <Icon className="size-4" aria-hidden="true" />
      </div>
      <div className="min-w-0 flex-1">
        <p className="text-xs text-muted-foreground">{label}</p>
        <p className="truncate text-sm font-medium">{value}</p>
      </div>
    </div>
  );
}

export function SystemStatus({
  appInfo,
  hasError,
  isChecking,
  onCheck,
}: SystemStatusProps) {
  const { t } = useTranslation();
  const bridgeLabel = hasError
    ? t("status.bridgeError")
    : appInfo?.runtime === "tauri"
      ? t("status.bridgeConnected")
      : t("status.bridgePreview");

  return (
    <Card className="h-fit">
      <CardHeader>
        <div className="flex items-start justify-between gap-3">
          <div>
            <CardTitle>{t("status.title")}</CardTitle>
            <CardDescription>{t("status.milestone")}</CardDescription>
          </div>
          <Badge variant={hasError ? "destructive" : "secondary"}>
            {hasError ? (
              <Cable aria-hidden="true" />
            ) : (
              <CheckCircle2 aria-hidden="true" />
            )}
            {bridgeLabel}
          </Badge>
        </div>
      </CardHeader>
      <CardContent>
        <StatusRow
          icon={Cable}
          label={t("status.bridge")}
          value={bridgeLabel}
        />
        <Separator />
        <StatusRow
          icon={ShieldCheck}
          label={t("status.protocol")}
          value={appInfo?.protocolVersion ?? "—"}
        />
        <Separator />
        <StatusRow
          icon={Fingerprint}
          label={t("status.identity")}
          value={appInfo?.deviceId ?? "—"}
        />
        <Separator />
        <StatusRow
          icon={Radio}
          label={t("status.secureService")}
          value={appInfo ? `TLS 1.3 · ${appInfo.servicePort}` : "—"}
        />
        <Separator />
        <StatusRow
          icon={Laptop}
          label={t("status.platform")}
          value={appInfo?.platform ?? "—"}
        />
        <Separator />
        <StatusRow
          icon={RefreshCw}
          label={t("status.version")}
          value={appInfo?.version ?? "—"}
        />
      </CardContent>
      <CardFooter>
        <Button
          className="w-full"
          disabled={isChecking}
          onClick={() => void onCheck()}
          variant="outline"
        >
          <RefreshCw
            className={cn(isChecking ? "animate-spin" : "")}
            aria-hidden="true"
          />
          {isChecking ? t("actions.checking") : t("actions.checkBridge")}
        </Button>
      </CardFooter>
    </Card>
  );
}
