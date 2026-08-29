import type { ReactNode } from "react";
import {
  Bird,
  History,
  Languages,
  MonitorSmartphone,
  Moon,
  Settings,
  Sun,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { useSettingsStore } from "@/stores/settings";

interface AppShellProps {
  children: ReactNode;
}

const navigation = [
  { icon: MonitorSmartphone, key: "devices", active: true },
  { icon: History, key: "history", active: false },
  { icon: Settings, key: "settings", active: false },
] as const;

export function AppShell({ children }: AppShellProps) {
  const { i18n, t } = useTranslation();
  const theme = useSettingsStore((state) => state.theme);
  const toggleTheme = useSettingsStore((state) => state.toggleTheme);

  const toggleLanguage = () => {
    void i18n.changeLanguage(i18n.resolvedLanguage === "en" ? "zh" : "en");
  };

  return (
    <div className="flex min-h-screen bg-background text-foreground">
      <aside className="flex w-20 shrink-0 flex-col items-center border-r border-border/70 bg-card/70 py-5">
        <div className="mb-8 grid size-11 place-items-center rounded-2xl bg-primary text-primary-foreground shadow-sm">
          <Bird className="size-5" aria-hidden="true" />
          <span className="sr-only">Magpie</span>
        </div>

        <nav
          className="flex flex-1 flex-col gap-2"
          aria-label="Primary navigation"
        >
          {navigation.map(({ active, icon: Icon, key }) => (
            <Tooltip key={key}>
              <TooltipTrigger asChild>
                <Button
                  aria-label={t(`nav.${key}`)}
                  aria-current={active ? "page" : undefined}
                  className="size-10"
                  disabled={!active}
                  size="icon"
                  variant={active ? "secondary" : "ghost"}
                >
                  <Icon className="size-4" aria-hidden="true" />
                </Button>
              </TooltipTrigger>
              <TooltipContent side="right">{t(`nav.${key}`)}</TooltipContent>
            </Tooltip>
          ))}
        </nav>

        <div className="flex flex-col gap-2">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                aria-label={t("actions.switchLanguage")}
                onClick={toggleLanguage}
                size="icon"
                variant="ghost"
              >
                <Languages aria-hidden="true" />
              </Button>
            </TooltipTrigger>
            <TooltipContent side="right">
              {t("actions.switchLanguage")}
            </TooltipContent>
          </Tooltip>
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                aria-label={t("actions.switchTheme")}
                onClick={toggleTheme}
                size="icon"
                variant="ghost"
              >
                {theme === "dark" ? (
                  <Sun aria-hidden="true" />
                ) : (
                  <Moon aria-hidden="true" />
                )}
              </Button>
            </TooltipTrigger>
            <TooltipContent side="right">
              {t("actions.switchTheme")}
            </TooltipContent>
          </Tooltip>
        </div>
      </aside>

      <main className="flex min-w-0 flex-1 flex-col p-6 lg:p-8">
        <header className="mb-7 flex items-end justify-between gap-4">
          <div>
            <p className="mb-1 text-xs font-medium tracking-[0.22em] text-primary uppercase">
              Magpie
            </p>
            <h1 className="text-2xl font-semibold tracking-tight">
              {t("app.name")}
            </h1>
            <p className="mt-1 text-sm text-muted-foreground">
              {t("app.tagline")}
            </p>
          </div>
          <div className="rounded-full border border-primary/20 bg-primary/10 px-3 py-1 text-xs font-medium text-primary">
            M0
          </div>
        </header>
        {children}
      </main>
    </div>
  );
}
