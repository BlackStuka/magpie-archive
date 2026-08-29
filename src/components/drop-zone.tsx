import { File, UploadCloud, X } from "lucide-react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface DropZoneProps {
  droppedPaths: string[];
  isDragging: boolean;
  onClear: () => void;
}

const pathSeparatorPattern = /[\\/]/;

function fileNameFromPath(path: string): string {
  const segments = path.split(pathSeparatorPattern);
  return segments[segments.length - 1] || path;
}

export function DropZone({ droppedPaths, isDragging, onClear }: DropZoneProps) {
  const { t } = useTranslation();
  const hasFiles = droppedPaths.length > 0;

  return (
    <section aria-labelledby="drop-zone-title">
      <motion.div
        animate={{ scale: isDragging ? 1.01 : 1 }}
        className={cn(
          "relative flex min-h-64 flex-col items-center justify-center overflow-hidden rounded-3xl border border-dashed p-8 text-center transition-colors",
          isDragging
            ? "border-primary bg-primary/10"
            : "border-border bg-card hover:border-primary/40",
        )}
        transition={{ duration: 0.18 }}
      >
        <div className="mb-5 grid size-14 place-items-center rounded-2xl bg-primary/10 text-primary">
          <UploadCloud className="size-6" aria-hidden="true" />
        </div>
        <h2 id="drop-zone-title" className="text-lg font-semibold">
          {isDragging ? t("drop.activeTitle") : t("drop.title")}
        </h2>
        <p className="mt-2 max-w-md text-sm leading-6 text-muted-foreground">
          {t("drop.description")}
        </p>

        {hasFiles ? (
          <div
            className="mt-6 w-full max-w-xl rounded-2xl border border-border bg-background/70 p-3 text-left"
            aria-live="polite"
          >
            <div className="mb-2 flex items-center justify-between gap-3 px-1">
              <p className="text-xs font-medium text-muted-foreground">
                {t("drop.selected", { count: droppedPaths.length })}
              </p>
              <Button
                aria-label={t("actions.clear")}
                onClick={onClear}
                size="xs"
                variant="ghost"
              >
                <X aria-hidden="true" />
                {t("actions.clear")}
              </Button>
            </div>
            <ul className="grid gap-1">
              {droppedPaths.slice(0, 4).map((path) => (
                <li
                  className="flex min-w-0 items-center gap-2 rounded-xl px-2 py-1.5 text-sm"
                  key={path}
                >
                  <File
                    className="size-4 shrink-0 text-primary"
                    aria-hidden="true"
                  />
                  <span className="truncate">{fileNameFromPath(path)}</span>
                </li>
              ))}
            </ul>
          </div>
        ) : (
          <p className="mt-5 rounded-full bg-muted px-3 py-1 text-xs text-muted-foreground">
            {t("drop.desktopOnly")}
          </p>
        )}
      </motion.div>
    </section>
  );
}
