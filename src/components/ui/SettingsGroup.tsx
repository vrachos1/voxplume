import React from "react";
import { InfoTooltip } from "./InfoTooltip";

interface SettingsGroupProps {
  title?: string;
  description?: string;
  children: React.ReactNode;
}

export const SettingsGroup: React.FC<SettingsGroupProps> = ({
  title,
  description,
  children,
}) => {
  return (
    <section>
      {title && (
        <div className="flex items-center gap-[6px] border-b border-line-strong pb-0.5">
          <h2 className="font-mono text-[11px] uppercase text-ink-2">
            {title}
          </h2>
          {description && <InfoTooltip text={description} />}
        </div>
      )}
      <div className="divide-y divide-line-strong border-b border-line-strong overflow-visible">
        {children}
      </div>
    </section>
  );
};
